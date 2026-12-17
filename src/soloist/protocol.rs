//! Сообщения WebSocket API Soloist.
//! Описание: https://developer.spotify.com/documentation/soloist/reference/websocket-api

use serde::Deserialize;
use serde_json::json;

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    Play,
    Pause,
    Next,
    Previous,
    Seek { position_ms: u64 },
    SetVolume(u8),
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

    pub fn creators(&self) -> String {
        self.decorations
            .creators
            .iter()
            .flatten()
            .filter_map(|creator| creator.entity.as_ref()?.name())
            .collect::<Vec<_>>()
            .join(", ")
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
        assert_eq!(item.creators(), "Me");
        assert_eq!(item.small_cover(), Some("https://small"));
        assert_eq!(item.duration_ms(), 210_000);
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
