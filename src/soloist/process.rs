//! Запуск процесса Soloist и присмотр за ним.

use std::process::{ExitStatus, Stdio};
use std::sync::{Arc, Mutex, PoisonError};

use iced::futures::channel::mpsc::Sender;
use iced::futures::{SinkExt, Stream};
use iced::stream;
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::net::TcpListener;
use tokio::process::{Child, Command};
use tokio::sync::mpsc;

use super::connection::{self, End};
use super::{Config, Event, StopReason};
use crate::storage::paths;

const EXIT_EXPIRED: i32 = 10;
/// Без ограничения Soloist может занять весь диск.
const CACHE_SIZE_MB: &str = "512";
#[cfg(unix)]
const SHUTDOWN_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(3);

/// Последняя строка вывода Soloist: по ней видно причину сбоя.
type LastLine = Arc<Mutex<String>>;

pub fn worker(config: &Config) -> impl Stream<Item = Event> + use<> {
    let config = config.clone();
    stream::channel(32, async move |mut events: Sender<Event>| {
        let reason = supervise(&config, &mut events).await;
        // Окно уже закрыто — сообщать некому.
        let _ = events.send(Event::Stopped(reason)).await;
    })
}

async fn supervise(config: &Config, events: &mut Sender<Event>) -> StopReason {
    let (link, mut requests) = mpsc::channel(16);
    if events.send(Event::Started(link)).await.is_err() {
        return StopReason::Finished;
    }
    let address = match free_address().await {
        Ok(address) => address,
        Err(error) => return StopReason::Crashed(error.to_string()),
    };
    let (mut child, last_line) = match start(config, &address) {
        Ok(started) => started,
        Err(reason) => return reason,
    };

    let end = tokio::select! {
        status = child.wait() => return exit_reason(status, &last_line, &config.api_key),
        end = connection::serve(&address, events, &mut requests) => end,
    };
    stop(&mut child).await;
    match end {
        End::Shutdown => StopReason::Finished,
        End::NoConnection => StopReason::NoConnection,
    }
}

/// Свободный порт выбираем сами: постоянный может быть занят другой программой.
async fn free_address() -> std::io::Result<String> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    Ok(listener.local_addr()?.to_string())
}

fn start(config: &Config, address: &str) -> Result<(Child, LastLine), StopReason> {
    let storage_error = |error: crate::storage::Error| StopReason::Storage(error.to_string());
    let data_dir = paths::soloist_dir().map_err(storage_error)?;
    let cache_dir = paths::cache_dir().map_err(storage_error)?.join("soloist");
    for dir in [&data_dir, &cache_dir] {
        std::fs::create_dir_all(dir).map_err(|error| StopReason::Storage(error.to_string()))?;
    }

    let mut command = Command::new(&config.program);
    command
        .args(["--device-name", &config.device_name])
        .args(["--api-key", &config.api_key])
        .args(["--ws", address])
        .args(["--cache-size", CACHE_SIZE_MB])
        .arg("--data-dir")
        .arg(data_dir)
        .arg("--cache-dir")
        .arg(cache_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(windows)]
    {
        // Чтобы рядом с плеером не открывалось чёрное окно консоли.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = command
        .spawn()
        .map_err(|error| StopReason::NotFound(format!("{} ({error})", config.program)))?;
    let last_line = LastLine::default();
    if let Some(output) = child.stdout.take() {
        tokio::spawn(keep_last_line(output, last_line.clone()));
    }
    if let Some(output) = child.stderr.take() {
        tokio::spawn(keep_last_line(output, last_line.clone()));
    }
    Ok((child, last_line))
}

/// Вывод нужно читать всегда: иначе канал заполнится и Soloist зависнет.
async fn keep_last_line(output: impl AsyncRead + Unpin, last_line: LastLine) {
    let mut reader = BufReader::new(output);
    let mut line = Vec::new();
    while matches!(reader.read_until(b'\n', &mut line).await, Ok(count) if count > 0) {
        let text = String::from_utf8_lossy(&line).trim().to_owned();
        if !text.is_empty() {
            *last_line.lock().unwrap_or_else(PoisonError::into_inner) = text;
        }
        line.clear();
    }
}

fn exit_reason(
    status: std::io::Result<ExitStatus>,
    last_line: &LastLine,
    api_key: &str,
) -> StopReason {
    let code = match status {
        Ok(status) => status.code(),
        Err(error) => return StopReason::Crashed(error.to_string()),
    };
    if code == Some(EXIT_EXPIRED) {
        return StopReason::Expired;
    }
    let line = last_line.lock().unwrap_or_else(PoisonError::into_inner);
    let code = code.map_or("сигнал".to_owned(), |code| format!("код {code}"));
    // Ключ не должен попасть на экран, даже если Soloist его напечатал.
    let line = line.replace(api_key, "***");
    StopReason::Crashed(format!("{code}. {line}").trim_end().to_owned())
}

/// Сначала просим завершиться, чтобы Soloist сохранил сессию, и только потом убиваем.
async fn stop(child: &mut Child) {
    #[cfg(unix)]
    if let Some(pid) = child.id() {
        let asked = Command::new("kill").arg(pid.to_string()).status().await;
        let is_asked = asked.is_ok_and(|status| status.success());
        if is_asked
            && tokio::time::timeout(SHUTDOWN_TIMEOUT, child.wait())
                .await
                .is_ok()
        {
            return;
        }
    }
    if let Err(error) = child.kill().await {
        eprintln!("Soloist не завершился: {error}");
    }
}
