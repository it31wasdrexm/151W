//! Установка обновления в Windows: установщик в тихом режиме (`/S`).
//!
//! Он сам просит приложение выключиться (`--quit`), ставит новую версию в ту же папку
//! и запускает её. Прав администратора не нужно: установка только для этого пользователя.

use std::path::Path;
use std::process::Stdio;

use super::Error;

pub fn package_name(version: &str) -> Option<String> {
    Some(format!("151W-{version}-windows-x64-setup.exe"))
}

pub fn checksums_name(version: &str) -> Option<String> {
    Some(format!("151W-{version}-windows-x64-setup.exe.sha256"))
}

/// Запускает установщик и не ждёт его: он закроет это приложение.
pub async fn apply(package: &Path, _dir: &Path, _program: &Path) -> Result<(), Error> {
    std::process::Command::new(package)
        .arg("/S")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
        .map_err(|error| Error::Install(error.to_string()))
}
