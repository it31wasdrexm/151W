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

use std::fmt;

use crate::i18n::{format_tr, tr};

pub use client::Client;
pub use playback::PlayRequest;
pub use search::SearchPage;

#[derive(Debug, Clone, thiserror::Error)]
pub enum Error {
    Network(String),
    SessionExpired,
    RateLimited(u64),
    Auth(String),
    Api { status: u16, message: String },
    Decode(String),
    DeviceNotFound(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Error::Network(error) => {
                format_tr!(
                    "нет связи со Spotify: {error}",
                    "no connection to Spotify: {error}"
                )
            }
            Error::SessionExpired => tr(
                "вход устарел, войди ещё раз",
                "the login has expired, log in again",
            )
            .to_owned(),
            Error::RateLimited(seconds) => format_tr!(
                "Spotify просит подождать {seconds} с",
                "Spotify asks to wait {seconds} s"
            ),
            Error::Auth(error) => format_tr!("вход не удался: {error}", "login failed: {error}"),
            Error::Api { status, message } => format_tr!(
                "Spotify ответил ошибкой {status}: {message}",
                "Spotify answered with error {status}: {message}"
            ),
            Error::Decode(error) => format_tr!(
                "не получилось разобрать ответ Spotify: {error}",
                "could not read the Spotify answer: {error}"
            ),
            Error::DeviceNotFound(device) => format_tr!(
                "устройство «{device}» не видно в Spotify, попробуй ещё раз через пару секунд",
                "Spotify does not see the device \"{device}\", try again in a few seconds"
            ),
        };
        f.write_str(&text)
    }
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
