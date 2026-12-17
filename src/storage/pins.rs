//! Закреплённое: `pins.json`. В Spotify не синхронизируется.

use super::{Error, files, paths};
use crate::spotify::models::Entry;

pub fn load() -> Vec<Entry> {
    paths::config_dir()
        .map(|dir| files::read_json(&dir.join("pins.json")))
        .unwrap_or_default()
}

pub fn save(pins: &[Entry]) -> Result<(), Error> {
    files::write_json(&paths::config_dir()?.join("pins.json"), &pins)
}
