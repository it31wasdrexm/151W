//! Папки приложения в Windows и Linux.

use std::path::PathBuf;

use super::Error;

const APP_DIR: &str = "w151";

/// Настройки и закреплённое.
pub fn config_dir() -> Result<PathBuf, Error> {
    #[cfg(windows)]
    return from_env("APPDATA").ok_or(Error::NoHome);
    #[cfg(not(windows))]
    xdg_dir("XDG_CONFIG_HOME", ".config")
}

/// Обложки и копия библиотеки: можно удалить без потерь.
pub fn cache_dir() -> Result<PathBuf, Error> {
    #[cfg(windows)]
    return local_dir("cache");
    #[cfg(not(windows))]
    xdg_dir("XDG_CACHE_HOME", ".cache")
}

/// Сессия Soloist: после удаления устройство придётся выбирать заново.
pub fn soloist_dir() -> Result<PathBuf, Error> {
    #[cfg(windows)]
    return local_dir("soloist");
    #[cfg(not(windows))]
    xdg_dir("XDG_DATA_HOME", ".local/share").map(|dir| dir.join("soloist"))
}

/// Сама программа Soloist, скачанная с сервера Spotify.
pub fn soloist_program_dir() -> Result<PathBuf, Error> {
    #[cfg(windows)]
    return local_dir("soloist-app");
    #[cfg(not(windows))]
    xdg_dir("XDG_DATA_HOME", ".local/share").map(|dir| dir.join("soloist-app"))
}

#[cfg(windows)]
fn local_dir(name: &str) -> Result<PathBuf, Error> {
    from_env("LOCALAPPDATA")
        .map(|dir| dir.join(name))
        .ok_or(Error::NoHome)
}

#[cfg(not(windows))]
fn xdg_dir(variable: &str, fallback: &str) -> Result<PathBuf, Error> {
    if let Some(dir) = from_env(variable) {
        return Ok(dir);
    }
    std::env::home_dir()
        .map(|home| home.join(fallback).join(APP_DIR))
        .ok_or(Error::NoHome)
}

fn from_env(variable: &str) -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os(variable)?);
    dir.is_absolute().then(|| dir.join(APP_DIR))
}
