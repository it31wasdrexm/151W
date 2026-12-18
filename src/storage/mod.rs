//! Всё, что приложение хранит на этом компьютере.

pub mod library_cache;
pub mod paths;
pub mod pins;
pub mod secrets;
pub mod settings;

mod files;

use crate::i18n::{format_tr, tr};

#[derive(Debug, Clone, thiserror::Error)]
pub enum Error {
    NoHome,
    Write(String),
    Keyring(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = match self {
            Error::NoHome => {
                tr("не нашлась домашняя папка", "the home folder was not found").to_owned()
            }
            Error::Write(error) => format_tr!(
                "не получилось записать файл: {error}",
                "could not write the file: {error}"
            ),
            Error::Keyring(error) => format_tr!(
                "хранилище паролей недоступно: {error}",
                "the password store is not available: {error}"
            ),
        };
        f.write_str(&text)
    }
}
