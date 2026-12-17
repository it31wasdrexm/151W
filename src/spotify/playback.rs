//! Запуск музыки на нашем устройстве.

use std::time::Duration;

use reqwest::Method;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Client, Error};

/// Soloist появляется в списке устройств не сразу после запуска.
const DEVICE_ATTEMPTS: u32 = 4;
const DEVICE_RETRY: Duration = Duration::from_millis(800);

#[derive(Clone, PartialEq, Debug)]
pub enum PlayRequest {
    /// Плейлист, альбом или артист; `from` — с какого трека начать.
    Context { uri: String, from: Option<String> },
    /// Просто список треков: лайки и поиск не имеют своего контекста.
    Tracks(Vec<String>),
}

impl PlayRequest {
    fn body(&self) -> Value {
        match self {
            PlayRequest::Context { uri, from: None } => json!({ "context_uri": uri }),
            PlayRequest::Context {
                uri,
                from: Some(track),
            } => json!({ "context_uri": uri, "offset": { "uri": track } }),
            PlayRequest::Tracks(uris) => json!({ "uris": uris }),
        }
    }
}

#[derive(Deserialize)]
struct Devices {
    devices: Vec<Device>,
}

#[derive(Deserialize)]
struct Device {
    id: Option<String>,
    name: String,
}

impl Client {
    pub async fn play(&self, device_name: &str, request: &PlayRequest) -> Result<(), Error> {
        let query = [("device_id", self.find_device(device_name).await?)];
        self.send(
            Method::PUT,
            "/me/player/play",
            &query,
            Some(&request.body()),
        )
        .await?;
        Ok(())
    }

    async fn find_device(&self, name: &str) -> Result<String, Error> {
        for attempt in 0..DEVICE_ATTEMPTS {
            if attempt > 0 {
                tokio::time::sleep(DEVICE_RETRY).await;
            }
            let found = self.get::<Devices>("/me/player/devices", &[]).await?;
            let id = found
                .devices
                .into_iter()
                .find(|device| device.name == name)
                .and_then(|device| device.id);
            if let Some(id) = id {
                return Ok(id);
            }
        }
        Err(Error::DeviceNotFound(name.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn context_starts_from_chosen_track() {
        let request = PlayRequest::Context {
            uri: "spotify:album:1".to_owned(),
            from: Some("spotify:track:2".to_owned()),
        };
        assert_eq!(
            request.body(),
            json!({ "context_uri": "spotify:album:1", "offset": { "uri": "spotify:track:2" } })
        );
    }
}
