//! Обновление приложения из релизов на GitHub без ручной установки.
//!
//! Ищет свежий релиз, скачивает файл для этой системы, сверяет его SHA-256 с файлом
//! `.sha256` из того же релиза и ставит. Windows: установщик в тихом режиме, он сам
//! закрывает приложение и запускает новое. Linux: пакет `.deb` через `pkexec`
//! или замена программы на месте, если её распаковали из `.tar.gz`.

mod download;
mod release;

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod platform;
#[cfg(windows)]
#[path = "windows.rs"]
mod platform;

use iced::futures::channel::mpsc::Sender;
use iced::futures::{SinkExt, Stream};
use iced::stream;
use tokio::fs;

use crate::i18n::{format_tr, tr};
use crate::storage::paths;

pub use release::{CURRENT_VERSION, Release, newer};

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum Error {
    Network(String),
    BadAnswer,
    NoBuild,
    TooBig,
    WrongChecksum,
    Disk(String),
    Install(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = match self {
            Error::Network(error) => {
                format_tr!(
                    "нет связи с GitHub: {error}",
                    "no connection to GitHub: {error}"
                )
            }
            Error::BadAnswer => {
                tr("GitHub ответил непонятно", "GitHub sent an unclear answer").to_owned()
            }
            Error::NoBuild => tr(
                "в новом релизе нет сборки для этой системы",
                "the new release has no build for this system",
            )
            .to_owned(),
            Error::TooBig => tr(
                "сервер прислал слишком большой файл",
                "the server sent a file that is too big",
            )
            .to_owned(),
            Error::WrongChecksum => tr(
                "скачанный файл повреждён, контрольная сумма не совпала",
                "the downloaded file is damaged, the checksum does not match",
            )
            .to_owned(),
            Error::Disk(error) => format_tr!(
                "не получилось записать на диск: {error}",
                "could not write to disk: {error}"
            ),
            Error::Install(error) => {
                format_tr!(
                    "обновление не установилось: {error}",
                    "the update failed: {error}"
                )
            }
        };
        f.write_str(&text)
    }
}

#[derive(Clone)]
pub enum Progress {
    Percent(u8),
    /// Файл скачан и проверен, идёт установка.
    Installing,
    /// Новая версия поставлена и запускается, эта скоро закроется.
    Done(Result<(), Error>),
}

/// Скачивает и ставит релиз.
pub fn install(release: Release) -> impl Stream<Item = Progress> + Send {
    stream::channel(4, async move |mut output: Sender<Progress>| {
        let result = run(&release, &mut output).await;
        // Ошибка отправки значит, что приложение уже закрыто.
        let _ = output.send(Progress::Done(result)).await;
    })
}

async fn run(release: &Release, output: &mut Sender<Progress>) -> Result<(), Error> {
    // Путь берём до установки: потом на его месте будет уже новый файл.
    let program = std::env::current_exe().map_err(disk)?;
    let dir = paths::cache_dir()
        .map_err(|error| Error::Disk(error.to_string()))?
        .join("update");
    // Мог остаться от прошлого обновления.
    match fs::remove_dir_all(&dir).await {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(disk(error)),
        _ => {}
    }
    fs::create_dir_all(&dir).await.map_err(disk)?;

    let expected = download::checksum(&release.checksums, &release.package.name).await?;
    let package = dir.join(&release.package.name);
    let actual = download::file(&release.package, &package, output).await?;
    if !actual.eq_ignore_ascii_case(&expected) {
        return Err(Error::WrongChecksum);
    }
    let _ = output.send(Progress::Installing).await;
    platform::apply(&package, &dir, &program).await
}

fn disk(error: std::io::Error) -> Error {
    Error::Disk(error.to_string())
}
