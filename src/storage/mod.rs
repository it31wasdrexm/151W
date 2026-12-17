//! Всё, что приложение хранит на этом компьютере.

pub mod library_cache;
pub mod paths;
pub mod pins;
pub mod secrets;
pub mod settings;

mod files;

#[derive(Debug, Clone, thiserror::Error)]
pub enum Error {
    #[error("не нашлась домашняя папка")]
    NoHome,
    #[error("не получилось записать файл: {0}")]
    Write(String),
    #[error("хранилище паролей недоступно: {0}")]
    Keyring(String),
}
