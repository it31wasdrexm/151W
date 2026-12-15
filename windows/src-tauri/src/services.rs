//! Список музыкальных сервисов. Новый сервис = одна запись в `ALL`.

use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Service {
    /// Метка webview и идентификатор для панели.
    pub id: &'static str,
    /// Название на кнопке вкладки.
    pub name: &'static str,
    /// Панели адрес не нужен, поэтому ей он не отдаётся.
    #[serde(skip)]
    pub url: &'static str,
}

pub const ALL: &[Service] = &[
    Service {
        id: "spotify",
        name: "Spotify",
        url: "https://open.spotify.com",
    },
    Service {
        id: "soundcloud",
        name: "SoundCloud",
        url: "https://soundcloud.com",
    },
];

pub fn find(id: &str) -> Option<&'static Service> {
    ALL.iter().find(|service| service.id == id)
}
