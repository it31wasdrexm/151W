//! Плеер Spotify Soloist: отдельный процесс, которым управляем через WebSocket.

pub mod protocol;

mod connection;
mod process;

use iced::Subscription;
use tokio::sync::mpsc;

pub use protocol::{Command, ServerMessage};

pub const DOWNLOAD_URL: &str =
    "https://developer.spotify.com/documentation/soloist/reference/downloads-and-updates";
pub const KEY_URL: &str = "https://developer.spotify.com/dashboard/soloist";

/// С чем запускать Soloist. Изменились данные — процесс перезапустится.
#[derive(Clone, Hash)]
pub struct Config {
    pub program: String,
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
    #[error("программа Soloist не найдена: {0}")]
    NotFound(String),
    #[error("эта версия Soloist устарела (живёт 90 дней), скачай новую")]
    Expired,
    #[error("Soloist завершился: {0}")]
    Crashed(String),
    #[error("Soloist запущен, но не отвечает")]
    NoConnection,
    #[error("{0}")]
    Storage(String),
    #[error("Soloist остановлен")]
    Finished,
}

pub fn run(config: Config) -> Subscription<Event> {
    Subscription::run_with(config, process::worker)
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
