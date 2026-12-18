//! Плеер Spotify Soloist: отдельный процесс, которым управляем через WebSocket.

pub mod install;
pub mod protocol;

mod connection;
mod process;

use std::path::PathBuf;

use iced::Subscription;
use tokio::sync::mpsc;

use crate::i18n::{format_tr, tr};

pub use protocol::{Command, ServerMessage};

pub const TERMS_URL: &str = "https://www.spotify.com/legal/end-user-agreement/";
pub const KEY_URL: &str = "https://developer.spotify.com/dashboard/soloist";

/// С чем запускать Soloist. Изменились данные — процесс перезапустится.
#[derive(Clone, Hash)]
pub struct Config {
    pub program: PathBuf,
    pub api_key: String,
    pub device_name: String,
    /// Растёт, когда пользователь просит перезапуск.
    pub launch: u64,
}

#[derive(Clone)]
pub enum Event {
    /// Процесс запускается, команды слать сюда.
    Started(Link),
    Connected,
    Message(ServerMessage),
    Stopped(StopReason),
}

#[derive(Clone)]
pub enum Request {
    Send(Command),
    /// Завершить Soloist перед закрытием приложения.
    Shutdown,
}

pub type Link = mpsc::Sender<Request>;

#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum StopReason {
    NotInstalled(install::Error),
    NotStarted(String),
    Expired,
    Crashed(String),
    NoConnection,
    Storage(String),
    Finished,
}

impl std::fmt::Display for StopReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = match self {
            StopReason::NotInstalled(error) => format_tr!(
                "Soloist не скачался: {error}",
                "Soloist was not downloaded: {error}"
            ),
            StopReason::NotStarted(error) => format_tr!(
                "Soloist не запускается: {error}",
                "Soloist does not start: {error}"
            ),
            StopReason::Expired => tr(
                "Эта версия Soloist устарела, а новой у Spotify пока нет",
                "This Soloist version has expired, and Spotify has no newer one yet",
            )
            .to_owned(),
            StopReason::Crashed(error) => {
                format_tr!("Soloist завершился: {error}", "Soloist stopped: {error}")
            }
            StopReason::NoConnection => tr(
                "Soloist запущен, но не отвечает",
                "Soloist is running but does not answer",
            )
            .to_owned(),
            StopReason::Storage(error) => error.clone(),
            StopReason::Finished => tr("Soloist остановлен", "Soloist is stopped").to_owned(),
        };
        f.write_str(&text)
    }
}

pub fn run(config: Config) -> Subscription<Event> {
    Subscription::run_with(config, process::worker)
}

/// Чтобы рядом с плеером не открывалось чёрное окно консоли Windows.
fn hide_console(command: &mut tokio::process::Command) {
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = command;
}

/// Имя устройства в Spotify. С именем компьютера: иначе два ПК не различить.
pub fn device_name() -> String {
    match host_name() {
        Some(host) => format!("151W ({host})"),
        None => "151W".to_owned(),
    }
}

fn host_name() -> Option<String> {
    #[cfg(windows)]
    let name = std::env::var("COMPUTERNAME").ok();
    #[cfg(not(windows))]
    let name = std::fs::read_to_string("/etc/hostname").ok();
    name.map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
}
