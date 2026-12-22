//! Данные, с которыми работает интерфейс.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

const TRACK_URI: &str = "spotify:track:";
const ARTIST_URI: &str = "spotify:artist:";
const WEB_URL: &str = "https://open.spotify.com/";

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Artist,
    Album,
    Playlist,
    /// Любимые треки: такая запись одна, `LIKED`.
    Liked,
}

/// Любимые треки как обычная запись: их можно закрепить рядом с плейлистами.
/// Имени нет: оно зависит от языка, его даёт `widgets::name`.
pub static LIKED: LazyLock<Entry> = LazyLock::new(|| Entry {
    kind: Kind::Liked,
    id: String::new(),
    uri: "spotify:collection:tracks".to_owned(),
    name: String::new(),
    subtitle: String::new(),
    cover: None,
    url: Some(format!("{WEB_URL}collection/tracks")),
    owner_id: None,
    is_collaborative: false,
});

/// Артист, альбом или плейлист.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub kind: Kind,
    pub id: String,
    pub uri: String,
    pub name: String,
    pub subtitle: String,
    pub cover: Option<String>,
    pub url: Option<String>,
    pub owner_id: Option<String>,
    pub is_collaborative: bool,
}

impl Entry {
    /// Менять можно только свои и совместные плейлисты.
    pub fn is_editable_by(&self, user_id: &str) -> bool {
        let is_owner = !user_id.is_empty() && self.owner_id.as_deref() == Some(user_id);
        self.kind == Kind::Playlist && (is_owner || self.is_collaborative)
    }
}

/// Хозяин аккаунта.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub avatar: Option<String>,
}

impl Entry {
    /// Артист, о котором известны только id и имя. Обложку страница артиста догрузит сама.
    pub fn artist(id: &str, name: &str) -> Self {
        Entry {
            kind: Kind::Artist,
            id: id.to_owned(),
            uri: format!("{ARTIST_URI}{id}"),
            name: name.to_owned(),
            subtitle: String::new(),
            cover: None,
            url: Some(format!("{WEB_URL}artist/{id}")),
            owner_id: None,
            is_collaborative: false,
        }
    }
}

/// Артист в строке трека: по имени открывается его страница.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtistLink {
    /// Нет у артистов локальных файлов: на них не перейти.
    pub id: Option<String>,
    pub name: String,
}

impl ArtistLink {
    /// Из адреса вида `spotify:artist:ID`.
    pub fn from_uri(uri: &str, name: &str) -> Self {
        ArtistLink {
            id: uri.strip_prefix(ARTIST_URI).map(str::to_owned),
            name: name.to_owned(),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Track {
    pub uri: String,
    pub name: String,
    pub artists: Vec<ArtistLink>,
    pub cover: Option<String>,
    pub duration_ms: u64,
}

impl Track {
    /// Локальные файлы и подкасты нельзя лайкнуть или добавить как трек.
    pub fn is_catalog_track(&self) -> bool {
        self.uri.starts_with(TRACK_URI)
    }

    /// Ссылку не храним: она строится из адреса, а треков в памяти бывают тысячи.
    pub fn url(&self) -> Option<String> {
        let id = self.uri.strip_prefix(TRACK_URI)?;
        Some(format!("{WEB_URL}track/{id}"))
    }

    pub fn artist_names(&self) -> String {
        let names: Vec<&str> = self.artists.iter().map(|a| a.name.as_str()).collect();
        names.join(", ")
    }
}

/// Часть длинного списка. `next` — с какого места просить продолжение.
#[derive(Clone)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub next: Option<u32>,
}

impl<T> Default for Page<T> {
    fn default() -> Self {
        Page {
            items: Vec::new(),
            next: None,
        }
    }
}
