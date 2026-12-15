use serde::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("неизвестный сервис: {0}")]
    UnknownService(String),

    #[error("неверный адрес сервиса: {0}")]
    InvalidUrl(&'static str),

    #[error(transparent)]
    Tauri(#[from] tauri::Error),
}

/// Команды отдают ошибку в панель обычной строкой.
impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}
