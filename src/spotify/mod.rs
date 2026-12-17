//! Тонкий клиент Spotify Web API.

pub mod auth;
pub mod client;
pub mod models;

mod callback;
mod dto;
mod endpoints;
mod library;
mod playback;
mod search;

pub use client::Client;
pub use playback::PlayRequest;
pub use search::SearchPage;

#[derive(Debug, Clone, thiserror::Error)]
pub enum Error {
    #[error("нет связи со Spotify: {0}")]
    Network(String),
    #[error("вход устарел, войди ещё раз")]
    SessionExpired,
    #[error("Spotify просит подождать {0} с")]
    RateLimited(u64),
    #[error("вход не удался: {0}")]
    Auth(String),
    #[error("Spotify ответил ошибкой {status}: {message}")]
    Api { status: u16, message: String },
    #[error("не получилось разобрать ответ Spotify: {0}")]
    Decode(String),
    #[error("устройство «{0}» не видно в Spotify, попробуй ещё раз через пару секунд")]
    DeviceNotFound(String),
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        let is_decode = error.is_decode();
        let text = error.without_url().to_string();
        if is_decode {
            Error::Decode(text)
        } else {
            Error::Network(text)
        }
    }
}
