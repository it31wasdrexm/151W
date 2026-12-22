//! Настройки без секретов: `settings.json`.

use serde::{Deserialize, Serialize};

use super::{Error, files, paths};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    #[default]
    Russian,
    English,
}

/// Стекло: блики, тени и размытие под меню.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GlassMode {
    #[default]
    Regular,
    Off,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub client_id: String,
    pub theme: ThemeMode,
    pub glass: GlassMode,
    pub language: Language,
}

pub fn load() -> Settings {
    paths::config_dir()
        .map(|dir| files::read_json(&dir.join("settings.json")))
        .unwrap_or_default()
}

pub fn save(settings: &Settings) -> Result<(), Error> {
    files::write_json(&paths::config_dir()?.join("settings.json"), settings)
}
