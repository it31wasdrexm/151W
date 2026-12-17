//! Чтение и запись маленьких JSON-файлов.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;

use super::Error;

/// Нет файла или он испорчен — берём значение по умолчанию, чтобы приложение открылось.
pub fn read_json<T: DeserializeOwned + Default>(path: &Path) -> T {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() != ErrorKind::NotFound {
                eprintln!("не читается {}: {error}", path.display());
            }
            return T::default();
        }
    };
    serde_json::from_str(&text).unwrap_or_else(|error| {
        eprintln!("испорчен {}: {error}", path.display());
        T::default()
    })
}

/// Пишет во временный файл и переименовывает: при сбое старый файл остаётся целым.
pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), Error> {
    let text = serde_json::to_string_pretty(value).map_err(|e| Error::Write(e.to_string()))?;
    let temporary = path.with_extension("tmp");
    let write = || {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(&temporary, text)?;
        fs::rename(&temporary, path)
    };
    write().map_err(|e| Error::Write(e.to_string()))
}
