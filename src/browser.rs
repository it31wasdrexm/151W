//! Открывает ссылки в обычном браузере.

use std::process::Stdio;

use tokio::process::Command;

#[derive(Debug, Clone, thiserror::Error)]
pub enum Error {
    #[error("это не ссылка на сайт")]
    NotWebLink,
    #[error("не получилось открыть браузер: {0}")]
    Launch(String),
}

pub async fn open(url: &str) -> Result<(), Error> {
    let is_web_link = url.starts_with("https://") || url.starts_with("http://");
    if !is_web_link {
        return Err(Error::NotWebLink);
    }
    launcher()
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
        .map_err(|error| Error::Launch(error.to_string()))
}

#[cfg(windows)]
fn launcher() -> Command {
    let mut command = Command::new("rundll32");
    command.arg("url.dll,FileProtocolHandler");
    command
}

#[cfg(not(windows))]
fn launcher() -> Command {
    Command::new("xdg-open")
}
