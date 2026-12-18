//! Скачивает Soloist с официального сервера Spotify и обновляет его.
//!
//! Класть Soloist в свои релизы Spotify запрещает, поэтому каждый компьютер получает
//! его напрямую от Spotify. Описание:
//! https://developer.spotify.com/documentation/soloist/reference/downloads-and-updates

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use iced::futures::channel::mpsc::Sender;
use iced::futures::{SinkExt, Stream};
use iced::stream;
use tokio::fs;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

use super::hide_console;
use crate::http;
use crate::i18n::{format_tr, tr};
use crate::storage::paths;

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const ARCHIVE: &str = "soloist_release_x86_64.tar.gz";
#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
const ARCHIVE: &str = "soloist_release_arm64.tar.gz";
#[cfg(all(target_os = "linux", target_arch = "arm"))]
const ARCHIVE: &str = "soloist_release_arm32.tar.gz";
#[cfg(windows)]
const ARCHIVE: &str = "soloist_release_windows_x86_64.zip";

const SERVER: &str = "https://soloist-builds.spotifycdn.com";
const PROGRAM: &str = if cfg!(windows) {
    "soloist.exe"
} else {
    "soloist"
};
/// Архив весит около 15 МБ. Больше этого — значит, нам прислали что-то не то.
const MAX_ARCHIVE_BYTES: u64 = 100 * 1024 * 1024;
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(15 * 60);
const CHECK_TIMEOUT: Duration = Duration::from_secs(20);
/// Антивирус в Windows может недолго держать новый файл.
const MOVE_ATTEMPTS: u32 = 10;
const MOVE_RETRY: Duration = Duration::from_millis(300);

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum Error {
    Network(String),
    TooBig,
    Unpack(String),
    Broken(String),
    Disk(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = match self {
            Error::Network(error) => format_tr!(
                "нет связи с сервером Spotify: {error}",
                "no connection to the Spotify server: {error}"
            ),
            Error::TooBig => tr(
                "сервер прислал слишком большой файл",
                "the server sent a file that is too big",
            )
            .to_owned(),
            Error::Unpack(error) => format_tr!(
                "архив не распаковался: {error}",
                "the archive did not unpack: {error}"
            ),
            Error::Broken(error) => format_tr!(
                "скачанная программа не запускается: {error}",
                "the downloaded program does not start: {error}"
            ),
            Error::Disk(error) => format_tr!(
                "не получилось записать на диск: {error}",
                "could not write to disk: {error}"
            ),
        };
        f.write_str(&text)
    }
}

#[derive(Clone)]
pub enum Progress {
    Percent(u8),
    Done(Result<(), Error>),
}

/// Где лежит наша копия. `None` — ещё не скачана.
pub fn installed() -> Option<PathBuf> {
    let program = paths::soloist_program_dir().ok()?.join(PROGRAM);
    program.is_file().then_some(program)
}

/// Скачивает свежую версию и ставит вместо старой. Soloist в это время не должен работать.
pub fn install() -> impl Stream<Item = Progress> + Send {
    stream::channel(4, async |mut output: Sender<Progress>| {
        let result = run(&mut output).await;
        // Ошибка отправки значит, что приложение уже закрыто.
        let _ = output.send(Progress::Done(result)).await;
    })
}

async fn run(output: &mut Sender<Progress>) -> Result<(), Error> {
    let target = paths::soloist_program_dir().map_err(|error| Error::Disk(error.to_string()))?;
    let temporary = target.with_extension("new");
    // Могла остаться, если приложение закрыли посреди загрузки.
    remove_dir(&temporary).await?;
    fs::create_dir_all(&temporary).await.map_err(disk)?;

    let prepared = prepare(&temporary, output).await;
    if prepared.is_err() {
        remove_dir(&temporary).await?;
        return prepared;
    }
    // Старую версию убираем, только когда новая проверена.
    remove_dir(&target).await?;
    rename(&temporary, &target).await
}

/// Скачивает, распаковывает и проверяет новую версию в папке `temporary`.
async fn prepare(temporary: &Path, output: &mut Sender<Progress>) -> Result<(), Error> {
    let archive = temporary.join(ARCHIVE);
    download(&archive, output).await?;
    unpack(&archive, temporary).await?;
    fs::remove_file(&archive).await.map_err(disk)?;
    check(&temporary.join(PROGRAM)).await
}

async fn download(file: &Path, output: &mut Sender<Progress>) -> Result<(), Error> {
    let request = http::client().map_err(network)?.get(address());
    let response = request.timeout(DOWNLOAD_TIMEOUT).send().await;
    let mut response = response
        .and_then(|response| response.error_for_status())
        .map_err(network)?;
    let total = response.content_length().unwrap_or(0);
    let mut file = fs::File::create(file).await.map_err(disk)?;
    let mut received = 0;
    let mut shown = 0;
    // Пишем кусками: целиком архив в памяти не нужен.
    while let Some(chunk) = response.chunk().await.map_err(network)? {
        received += chunk.len() as u64;
        if received > MAX_ARCHIVE_BYTES {
            return Err(Error::TooBig);
        }
        file.write_all(&chunk).await.map_err(disk)?;
        let percent = percent(received, total);
        if percent > shown {
            shown = percent;
            let _ = output.send(Progress::Percent(percent)).await;
        }
    }
    file.flush().await.map_err(disk)
}

fn percent(received: u64, total: u64) -> u8 {
    match total {
        0 => 0,
        _ => (received * 100 / total).min(100) as u8,
    }
}

/// Системный `tar` есть и в Linux, и в Windows 10/11, где он понимает и zip.
async fn unpack(archive: &Path, dir: &Path) -> Result<(), Error> {
    let mut command = Command::new(tar());
    command.arg("-xf").arg(archive).arg("-C").arg(dir);
    let output = run_quietly(command).await.map_err(Error::Unpack)?;
    if output.status.success() {
        Ok(())
    } else {
        let reason = String::from_utf8_lossy(&output.stderr);
        let first_line = reason
            .lines()
            .find(|line| !line.trim().is_empty())
            .unwrap_or_default();
        Err(Error::Unpack(first_line.trim().to_owned()))
    }
}

#[cfg(windows)]
fn tar() -> PathBuf {
    // Полный путь: в PATH может стоять чужой tar, который не умеет zip.
    let windows = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    PathBuf::from(windows).join("System32").join("tar.exe")
}

#[cfg(not(windows))]
fn tar() -> PathBuf {
    PathBuf::from("tar")
}

/// Программа должна быть в архиве и запускаться на этом компьютере.
async fn check(program: &Path) -> Result<(), Error> {
    let is_file = fs::symlink_metadata(program)
        .await
        .is_ok_and(|data| data.is_file());
    if !is_file {
        return Err(Error::Broken(format_tr!(
            "в архиве нет {PROGRAM}",
            "{PROGRAM} is not in the archive"
        )));
    }
    let mut command = Command::new(program);
    command.arg("--version");
    let output = run_quietly(command).await.map_err(Error::Broken)?;
    if output.status.success() {
        Ok(())
    } else {
        Err(Error::Broken(output.status.to_string()))
    }
}

async fn run_quietly(mut command: Command) -> Result<std::process::Output, String> {
    hide_console(&mut command);
    command.stdin(Stdio::null()).kill_on_drop(true);
    tokio::time::timeout(CHECK_TIMEOUT, command.output())
        .await
        .map_err(|_| tr("слишком долго", "it took too long").to_owned())?
        .map_err(|error| error.to_string())
}

async fn remove_dir(dir: &Path) -> Result<(), Error> {
    match fs::remove_dir_all(dir).await {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(disk(error)),
        _ => Ok(()),
    }
}

async fn rename(from: &Path, to: &Path) -> Result<(), Error> {
    let mut attempt = 1;
    loop {
        match fs::rename(from, to).await {
            Ok(()) => return Ok(()),
            Err(error) if attempt == MOVE_ATTEMPTS => return Err(disk(error)),
            Err(_) => tokio::time::sleep(MOVE_RETRY).await,
        }
        attempt += 1;
    }
}

fn network(error: reqwest::Error) -> Error {
    Error::Network(error.without_url().to_string())
}

fn disk(error: std::io::Error) -> Error {
    Error::Disk(error.to_string())
}

#[cfg(debug_assertions)]
fn address() -> String {
    let server = std::env::var("W151_SOLOIST_URL");
    format!("{}/{ARCHIVE}", server.as_deref().unwrap_or(SERVER))
}

// В релизе подмены нет: иначе можно было бы подсунуть чужую программу.
#[cfg(not(debug_assertions))]
fn address() -> String {
    format!("{SERVER}/{ARCHIVE}")
}

#[cfg(test)]
mod tests {
    use super::percent;

    #[test]
    fn percent_survives_unknown_and_wrong_size() {
        assert_eq!(percent(50, 200), 25);
        assert_eq!(percent(50, 0), 0);
        assert_eq!(percent(300, 200), 100);
    }
}
