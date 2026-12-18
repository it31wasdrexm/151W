//! Сообщения WebSocket API Soloist.
//! Описание: https://developer.spotify.com/documentation/soloist/reference/websocket-api

use serde::Deserialize;
use serde_json::json;

use crate::spotify::models::ArtistLink;

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    Play,
    Pause,
    Next,
    Previous,
    Seek { position_ms: u64 },
    SetVolume(u8),
    SetShuffle(bool),
    SetRepeatContext(bool),
    SetRepeatTrack(bool),
    AddToQueue { uri: String },
    Activate,
}

impl Command {
    pub fn to_json(&self) -> String {
        let mut message = match self {
            Command::Play => json!({ "command": "play" }),
            Command::Pause => json!({ "command": "pause" }),
            Command::Next => json!({ "command": "skip_next" }),
            Command::Previous => json!({ "command": "skip_prev" }),
            Command::Seek { position_ms } => {
                json!({ "command": "seek", "position_ms": position_ms })
            }
            Command::SetVolume(volume) => json!({ "command": "set_volume", "volume": volume }),
            Command::SetShuffle(enabled) => {
                json!({ "command": "set_shuffle", "enabled": enabled })
            }
            Command::SetRepeatContext(enabled) => {
                json!({ "command": "set_repeat_context", "enabled": enabled })
            }
            Command::SetRepeatTrack(enabled) => {
                json!({ "command": "set_repeat_track", "enabled": enabled })
            }
            Command::AddToQueue { uri } => json!({ "command": "add_to_queue", "uri": uri }),
            Command::Activate => json!({ "command": "activate" }),
        };
        message["type"] = json!("command");
        message.to_string()
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    AuthState {
        logged_in: bool,
    },
    PlaybackState {
        status: Option<Status>,
        item: Option<Entity>,
        position: Option<Position>,
        volume: Option<u8>,
        options: Option<Options>,
    },
    OptionsChanged {
        options: Options,
    },
    TrackChanged {
        item: Option<Entity>,
    },
    PlaybackChanged {
        status: Status,
    },
    VolumeChanged {
        volume: u8,
    },
    PositionSync {
        position: Position,
    },
    Error {
        message: String,
    },
    /// Остальное нам не нужно.
    #[serde(other)]
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Playing,
    Paused,
    Buffering,
    #[serde(other)]
    Idle,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Repeat {
    /// Весь плейлист, альбом или список.
    Context,
    /// Один трек.
    Track,
    #[default]
    #[serde(other)]
    Off,
}

impl Repeat {
    /// Что будет после нажатия кнопки повтора.
    pub fn next(self) -> Self {
        match self {
            Repeat::Off => Repeat::Context,
            Repeat::Context => Repeat::Track,
            Repeat::Track => Repeat::Off,
        }
    }

    /// Режим задаётся двумя командами: сначала выключаем лишнее, потом включаем нужное.
    pub fn commands(self) -> [Command; 2] {
        match self {
            Repeat::Off => [
                Command::SetRepeatTrack(false),
                Command::SetRepeatContext(false),
            ],
            Repeat::Context => [
                Command::SetRepeatTrack(false),
                Command::SetRepeatContext(true),
            ],
            Repeat::Track => [
                Command::SetRepeatContext(false),
                Command::SetRepeatTrack(true),
            ],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Options {
    pub shuffle: bool,
    pub repeat: Repeat,
}

/// Отметка времени: где был трек в момент `timestamp_ms` и с какой скоростью шёл.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Position {
    pub position_ms: i64,
    pub timestamp_ms: i64,
    pub speed: f64,
}

/// Трек, артист или альбом. Любая часть описания может отсутствовать.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Entity {
    pub uri: String,
    decorations: Decorations,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
struct Decorations {
    identity: Option<Identity>,
    visual_identity: Option<VisualIdentity>,
    creators: Option<Vec<Creator>>,
    playback: Option<Playback>,
}

#[derive(Clone, Debug, Deserialize)]
struct Identity {
    name: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct VisualIdentity {
    cover: Option<Vec<Cover>>,
}

#[derive(Clone, Debug, Deserialize)]
struct Cover {
    url: Option<String>,
    /// `small`, `default`, `large` или `xlarge`.
    size: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct Creator {
    entity: Option<Entity>,
}

#[derive(Clone, Debug, Deserialize)]
struct Playback {
    duration_ms: Option<u64>,
}

impl Entity {
    pub fn name(&self) -> Option<&str> {
        self.decorations.identity.as_ref()?.name.as_deref()
    }

    pub fn creators(&self) -> Vec<ArtistLink> {
        let creators = self.decorations.creators.iter().flatten();
        creators
            .filter_map(|creator| {
                let entity = creator.entity.as_ref()?;
                Some(ArtistLink::from_uri(&entity.uri, entity.name()?))
            })
            .collect()
    }

    pub fn duration_ms(&self) -> u64 {
        let playback = self.decorations.playback.as_ref();
        playback.and_then(|p| p.duration_ms).unwrap_or(0)
    }

    /// Для нижней панели хватает самой маленькой обложки.
    pub fn small_cover(&self) -> Option<&str> {
        let covers = self.decorations.visual_identity.as_ref()?.cover.as_ref()?;
        covers
            .iter()
            .find(|cover| cover.size.as_deref() == Some("small"))
            .or(covers.first())?
            .url
            .as_deref()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;

    #[test]
    fn commands_match_documented_format() {
        let sent: Value = serde_json::from_str(&Command::Seek { position_ms: 30000 }.to_json())
            .unwrap_or_default();
        assert_eq!(
            sent,
            json!({ "type": "command", "command": "seek", "position_ms": 30000 })
        );
    }

    #[test]
    fn reads_playback_state() -> Result<(), serde_json::Error> {
        let json = r#"{"type":"playback_state","status":"playing","volume":65,"is_active":true,
            "item":{"uri":"spotify:track:1","entity_type":"track","decorations":{
                "identity":{"name":"My Song"},
                "visual_identity":{"cover":[{"url":"https://big","size":"large"},{"url":"https://small","size":"small"}]},
                "creators":[{"entity":{"uri":"spotify:artist:1","decorations":{"identity":{"name":"Me"}}}}],
                "playback":{"duration_ms":210000,"content_ratings":[]}}},
            "position":{"position_ms":45000,"timestamp_ms":1747654321000,"speed":1.0}}"#;
        let ServerMessage::PlaybackState {
            item: Some(item), ..
        } = serde_json::from_str(json)?
        else {
            panic!("не тот вид сообщения");
        };
        assert_eq!(item.name(), Some("My Song"));
        let creators = item.creators();
        assert_eq!(creators[0].name, "Me");
        assert_eq!(creators[0].id.as_deref(), Some("1"));
        assert_eq!(item.small_cover(), Some("https://small"));
        assert_eq!(item.duration_ms(), 210_000);
        Ok(())
    }

    #[test]
    fn reads_shuffle_and_repeat() -> Result<(), serde_json::Error> {
        let json = r#"{"type":"options_changed",
            "options":{"shuffle":true,"repeat":"context","playback_speed":1.0,"modes":{}}}"#;
        let ServerMessage::OptionsChanged { options } = serde_json::from_str(json)? else {
            panic!("не тот вид сообщения");
        };
        assert!(options.shuffle);
        assert_eq!(options.repeat, Repeat::Context);
        Ok(())
    }

    #[test]
    fn tolerates_unknown_and_empty_messages() -> Result<(), serde_json::Error> {
        for json in [
            r#"{"type":"command_result","command":"pause"}"#,
            r#"{"type":"queue_changed","previous":[],"upcoming":[]}"#,
        ] {
            assert!(matches!(serde_json::from_str(json)?, ServerMessage::Other));
        }
        let idle =
            r#"{"type":"playback_state","status":"idle","item":{"uri":"","decorations":{}}}"#;
        assert!(matches!(
            serde_json::from_str(idle)?,
            ServerMessage::PlaybackState { .. }
        ));
        Ok(())
    }
}
