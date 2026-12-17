//! Секреты в системном хранилище паролей. В файлы и логи они не попадают.

use keyring::Entry;

use super::Error;

const SERVICE: &str = "151W";

#[derive(Clone, Copy)]
pub enum Secret {
    RefreshToken,
    SoloistKey,
}

impl Secret {
    fn name(self) -> &'static str {
        match self {
            Secret::RefreshToken => "refresh_token",
            Secret::SoloistKey => "soloist_key",
        }
    }
}

pub async fn load(secret: Secret) -> Result<Option<String>, Error> {
    blocking(move || match entry(secret)?.get_password() {
        Ok(value) => Ok(Some(value)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(error) => Err(error),
    })
    .await
}

pub async fn save(secret: Secret, value: String) -> Result<(), Error> {
    blocking(move || entry(secret)?.set_password(&value)).await
}

pub async fn delete(secret: Secret) -> Result<(), Error> {
    blocking(move || match entry(secret)?.delete_credential() {
        Err(keyring::Error::NoEntry) => Ok(()),
        result => result,
    })
    .await
}

fn entry(secret: Secret) -> keyring::Result<Entry> {
    Entry::new(SERVICE, secret.name())
}

/// Хранилище может ждать пароль пользователя, поэтому работаем с ним вне окна.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> keyring::Result<T> + Send + 'static,
) -> Result<T, Error> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| Error::Keyring(error.to_string()))?
        .map_err(|error| Error::Keyring(error.to_string()))
}
