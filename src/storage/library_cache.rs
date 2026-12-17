//! Копия библиотеки на диске: с ней приложение открывается сразу, до ответа сервера.

use std::io::ErrorKind;

use serde::{Deserialize, Serialize};

use super::{Error, files, paths};
use crate::spotify::models::{Entry, Track};

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Snapshot {
    pub user_id: String,
    pub artists: Vec<Entry>,
    pub playlists: Vec<Entry>,
    pub liked: Vec<Track>,
}

const FILE: &str = "library.json";

pub fn load() -> Snapshot {
    paths::cache_dir()
        .map(|dir| files::read_json(&dir.join(FILE)))
        .unwrap_or_default()
}

pub fn save(snapshot: &Snapshot) -> Result<(), Error> {
    files::write_json(&paths::cache_dir()?.join(FILE), snapshot)
}

/// После выхода из аккаунта чужая библиотека не должна остаться на диске.
pub fn clear() -> Result<(), Error> {
    match std::fs::remove_file(paths::cache_dir()?.join(FILE)) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(Error::Write(error.to_string())),
        _ => Ok(()),
    }
}
