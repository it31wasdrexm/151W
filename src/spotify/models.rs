//! Данные, с которыми работает интерфейс.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Artist,
    Album,
    Playlist,
}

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

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Track {
    pub uri: String,
    pub name: String,
    pub artists: String,
    pub cover: Option<String>,
    pub url: Option<String>,
    pub duration_ms: u64,
}

impl Track {
    /// Локальные файлы и подкасты нельзя лайкнуть или добавить как трек.
    pub fn is_catalog_track(&self) -> bool {
        self.uri.starts_with("spotify:track:")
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
