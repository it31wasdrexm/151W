//! Свежий релиз на GitHub и его файлы для этой системы.

use std::time::Duration;

use reqwest::header::{ACCEPT, USER_AGENT};
use serde::Deserialize;

use super::{Error, platform};
use crate::http;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

const LATEST_URL: &str = "https://api.github.com/repos/it31wasdrexm/151W/releases/latest";
/// Файлы берём только из релизов этого репозитория.
const DOWNLOAD_PREFIX: &str = "https://github.com/it31wasdrexm/151W/releases/download/";
/// Без своего User-Agent GitHub отвечает ошибкой.
const CLIENT_NAME: &str = "151W";
const CHECK_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: String,
    /// Установщик, пакет или архив.
    pub package: Asset,
    /// Текстовый файл с SHA-256, как его пишет `sha256sum`.
    pub checksums: Asset,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Asset {
    pub name: String,
    #[serde(rename = "browser_download_url")]
    pub url: String,
}

#[derive(Deserialize)]
struct Answer {
    tag_name: String,
    assets: Vec<Asset>,
}

/// Релиз новее этой версии. `None` — стоит последняя.
pub async fn newer() -> Result<Option<Release>, Error> {
    let request = http::client()
        .map_err(network)?
        .get(LATEST_URL)
        .header(USER_AGENT, CLIENT_NAME)
        .header(ACCEPT, "application/vnd.github+json")
        .timeout(CHECK_TIMEOUT);
    let response = request
        .send()
        .await
        .and_then(|response| response.error_for_status())
        .map_err(network)?;
    let answer: Answer = response.json().await.map_err(|_| Error::BadAnswer)?;
    pick(answer, CURRENT_VERSION)
}

fn pick(answer: Answer, current: &str) -> Result<Option<Release>, Error> {
    let version = answer.tag_name.trim_start_matches('v');
    let latest = parse_version(version).ok_or(Error::BadAnswer)?;
    let current = parse_version(current).ok_or(Error::BadAnswer)?;
    if latest <= current {
        return Ok(None);
    }
    let find = |name: Option<String>| {
        let name = name?;
        answer
            .assets
            .iter()
            .find(|asset| asset.name == name && asset.url.starts_with(DOWNLOAD_PREFIX))
            .cloned()
    };
    let package = find(platform::package_name(version)).ok_or(Error::NoBuild)?;
    let checksums = find(platform::checksums_name(version)).ok_or(Error::NoBuild)?;
    Ok(Some(Release {
        version: version.to_owned(),
        package,
        checksums,
    }))
}

/// `0.4.0` → `(0, 4, 0)`. Другие версии (`1.0-beta` и т. п.) мы не выпускаем.
fn parse_version(text: &str) -> Option<(u32, u32, u32)> {
    let mut parts = text.split('.').map(|part| part.parse::<u32>().ok());
    let version = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(version)
}

fn network(error: reqwest::Error) -> Error {
    Error::Network(error.without_url().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(name: &str) -> Asset {
        Asset {
            name: name.to_owned(),
            url: format!("{DOWNLOAD_PREFIX}v9.0.0/{name}"),
        }
    }

    fn answer(tag: &str, version: &str) -> Answer {
        let names = [
            platform::package_name(version),
            platform::checksums_name(version),
        ];
        Answer {
            tag_name: tag.to_owned(),
            assets: names
                .into_iter()
                .flatten()
                .map(|name| asset(&name))
                .collect(),
        }
    }

    #[test]
    fn versions_compare_as_numbers() {
        assert_eq!(parse_version("0.10.2"), Some((0, 10, 2)));
        assert!(parse_version("0.10.0") > parse_version("0.9.9"));
        assert_eq!(parse_version("1.0"), None);
        assert_eq!(parse_version("1.0.0-beta"), None);
        assert_eq!(parse_version("1.0.0.1"), None);
    }

    #[test]
    fn same_or_older_release_is_not_an_update() {
        assert_eq!(pick(answer("v0.4.0", "0.4.0"), "0.4.0"), Ok(None));
        assert_eq!(pick(answer("v0.3.0", "0.3.0"), "0.4.0"), Ok(None));
    }

    #[test]
    fn newer_release_has_files_for_this_system() {
        let release = pick(answer("v0.5.0", "0.5.0"), "0.4.0");
        let Ok(Some(release)) = release else {
            panic!("no update found: {release:?}");
        };
        assert_eq!(release.version, "0.5.0");
        assert!(release.package.name.contains("0.5.0"));
    }

    #[test]
    fn files_from_other_sites_are_ignored() {
        let mut answer = answer("v0.5.0", "0.5.0");
        for asset in &mut answer.assets {
            asset.url = format!("https://example.com/{}", asset.name);
        }
        assert_eq!(pick(answer, "0.4.0"), Err(Error::NoBuild));
    }

    #[test]
    fn release_without_checksums_is_refused() {
        let mut answer = answer("v0.5.0", "0.5.0");
        answer.assets.pop();
        assert_eq!(pick(answer, "0.4.0"), Err(Error::NoBuild));
    }
}
