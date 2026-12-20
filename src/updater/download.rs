//! Скачивание файлов релиза и их контрольных сумм.

use std::path::Path;
use std::time::Duration;

use iced::futures::SinkExt;
use iced::futures::channel::mpsc::Sender;
use sha2::{Digest, Sha256};
use tokio::fs;
use tokio::io::AsyncWriteExt;

use super::release::Asset;
use super::{Error, Progress, disk};
use crate::http;

/// Установщик и пакет весят несколько мегабайт. Больше — значит, прислали что-то не то.
const MAX_PACKAGE_BYTES: u64 = 100 * 1024 * 1024;
const MAX_CHECKSUMS_BYTES: usize = 64 * 1024;
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(15 * 60);

/// Сумма SHA-256 файла `name` из списка сумм.
pub async fn checksum(list: &Asset, name: &str) -> Result<String, Error> {
    let response = http::client()
        .map_err(network)?
        .get(&list.url)
        .send()
        .await
        .and_then(|response| response.error_for_status())
        .map_err(network)?;
    let bytes = response.bytes().await.map_err(network)?;
    if bytes.len() > MAX_CHECKSUMS_BYTES {
        return Err(Error::TooBig);
    }
    find_checksum(&String::from_utf8_lossy(&bytes), name).ok_or(Error::NoBuild)
}

/// Строки вида `<сумма>  <файл>`, как их пишет `sha256sum`.
fn find_checksum(list: &str, name: &str) -> Option<String> {
    list.lines().find_map(|line| {
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let file = parts.next()?.trim_start_matches('*');
        let is_hash = hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit());
        (file == name && is_hash).then(|| hash.to_owned())
    })
}

/// Скачивает файл кусками и возвращает его сумму SHA-256.
pub async fn file(
    asset: &Asset,
    target: &Path,
    output: &mut Sender<Progress>,
) -> Result<String, Error> {
    let request = http::client().map_err(network)?.get(&asset.url);
    let mut response = request
        .timeout(DOWNLOAD_TIMEOUT)
        .send()
        .await
        .and_then(|response| response.error_for_status())
        .map_err(network)?;
    let total = response.content_length().unwrap_or(0);
    let mut file = fs::File::create(target).await.map_err(disk)?;
    let mut hasher = Sha256::new();
    let mut received = 0;
    let mut shown = 0;
    while let Some(chunk) = response.chunk().await.map_err(network)? {
        received += chunk.len() as u64;
        if received > MAX_PACKAGE_BYTES {
            return Err(Error::TooBig);
        }
        hasher.update(&chunk);
        file.write_all(&chunk).await.map_err(disk)?;
        let percent = percent(received, total);
        if percent > shown {
            shown = percent;
            let _ = output.send(Progress::Percent(percent)).await;
        }
    }
    file.flush().await.map_err(disk)?;
    let hash = hasher.finalize();
    Ok(hash.iter().map(|byte| format!("{byte:02x}")).collect())
}

fn percent(received: u64, total: u64) -> u8 {
    match total {
        0 => 0,
        _ => (received * 100 / total).min(100) as u8,
    }
}

fn network(error: reqwest::Error) -> Error {
    Error::Network(error.without_url().to_string())
}

#[cfg(test)]
mod tests {
    use super::find_checksum;

    const DEB: &str = "cd26eee1fb50f5ce55abfbb44efc6d05b2e5ad3ec540162e8450a055b5367e7c";
    const TAR: &str = "e1d2ce39357e9260a4ed90ecdd2fd92c76c9b715c407b5f4284f9271cc9594ae";

    #[test]
    fn finds_the_right_line() {
        let list =
            format!("{DEB}  151W-0.4.0-linux-amd64.deb\n{TAR} *151W-0.4.0-linux-amd64.tar.gz\n");
        let find = |name| find_checksum(&list, name);
        assert_eq!(find("151W-0.4.0-linux-amd64.deb").as_deref(), Some(DEB));
        assert_eq!(find("151W-0.4.0-linux-amd64.tar.gz").as_deref(), Some(TAR));
        assert_eq!(find("151W-0.4.0-linux-amd64"), None);
    }

    #[test]
    fn ignores_broken_lines() {
        assert_eq!(
            find_checksum("nothing here\nabc  file.deb\n", "file.deb"),
            None
        );
    }
}
