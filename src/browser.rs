//! Открывает ссылки в обычном браузере.

use std::process::Stdio;

use tokio::process::Command;

use crate::i18n::{format_tr, tr};

#[derive(Debug, Clone, thiserror::Error)]
pub enum Error {
    NotWebLink,
    Launch(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = match self {
            Error::NotWebLink => tr("это не ссылка на сайт", "this is not a web link").to_owned(),
            Error::Launch(error) => format_tr!(
                "не получилось открыть браузер: {error}",
                "could not open the browser: {error}"
            ),
        };
        f.write_str(&text)
    }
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
