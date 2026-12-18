//! Вход через браузер: OAuth PKCE, без client secret.

use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use reqwest::Url;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio::net::TcpListener;

use super::{Error, callback, endpoints};
use crate::browser;
use crate::i18n::{format_tr, tr};

pub const REDIRECT_URI: &str = "http://127.0.0.1:8888/callback";
const CALLBACK_ADDRESS: &str = "127.0.0.1:8888";
const LOGIN_TIMEOUT: Duration = Duration::from_secs(5 * 60);

const SCOPES: &str = "user-follow-read user-library-read user-library-modify \
    playlist-read-private playlist-read-collaborative \
    playlist-modify-public playlist-modify-private \
    user-read-playback-state user-modify-playback-state";

#[derive(Deserialize)]
pub struct Tokens {
    pub access_token: String,
    /// При обновлении приходит не всегда: тогда остаётся старый.
    pub refresh_token: Option<String>,
    pub expires_in: u64,
}

pub async fn log_in(http: &reqwest::Client, client_id: &str) -> Result<Tokens, Error> {
    let listener = TcpListener::bind(CALLBACK_ADDRESS).await.map_err(|error| {
        Error::Auth(format_tr!(
            "порт 8888 занят ({error})",
            "port 8888 is busy ({error})"
        ))
    })?;
    let verifier = random_string()?;
    let state = random_string()?;

    let url = authorize_url(client_id, &verifier, &state)?;
    browser::open(url.as_str())
        .await
        .map_err(|error| Error::Auth(error.to_string()))?;

    let code = tokio::time::timeout(LOGIN_TIMEOUT, callback::wait_for_code(&listener, &state))
        .await
        .map_err(|_| Error::Auth(tr("время ожидания вышло", "the wait timed out").to_owned()))??;

    request_tokens(
        http,
        &[
            ("grant_type", "authorization_code"),
            ("code", &code),
            ("redirect_uri", REDIRECT_URI),
            ("client_id", client_id),
            ("code_verifier", &verifier),
        ],
    )
    .await
}

pub async fn refresh(
    http: &reqwest::Client,
    client_id: &str,
    refresh_token: &str,
) -> Result<Tokens, Error> {
    request_tokens(
        http,
        &[
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
            ("client_id", client_id),
        ],
    )
    .await
}

async fn request_tokens(http: &reqwest::Client, form: &[(&str, &str)]) -> Result<Tokens, Error> {
    #[derive(Deserialize)]
    struct Failure {
        error: String,
        error_description: Option<String>,
    }

    let url = format!("{}/api/token", endpoints::accounts());
    let response = http.post(url).form(form).send().await?;
    let status = response.status();
    if status.is_success() {
        return Ok(response.json().await?);
    }
    // Сбой сервера — не повод выбрасывать сохранённый вход.
    if status.is_server_error() || status.as_u16() == 429 {
        return Err(Error::Network(format_tr!(
            "сервер входа ответил {status}",
            "the login server answered {status}"
        )));
    }
    match response.json::<Failure>().await {
        Ok(failure) if failure.error == "invalid_grant" => Err(Error::SessionExpired),
        Ok(failure) => Err(Error::Auth(
            failure.error_description.unwrap_or(failure.error),
        )),
        Err(_) => Err(Error::Auth(format_tr!(
            "сервер входа ответил {status}",
            "the login server answered {status}"
        ))),
    }
}

fn authorize_url(client_id: &str, verifier: &str, state: &str) -> Result<Url, Error> {
    Url::parse_with_params(
        &format!("{}/authorize", endpoints::accounts()),
        [
            ("client_id", client_id),
            ("response_type", "code"),
            ("redirect_uri", REDIRECT_URI),
            ("state", state),
            ("scope", SCOPES),
            ("code_challenge_method", "S256"),
            ("code_challenge", &code_challenge(verifier)),
        ],
    )
    .map_err(|error| Error::Auth(error.to_string()))
}

fn code_challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier))
}

/// 64 символа: PKCE требует от 43 до 128.
fn random_string() -> Result<String, Error> {
    let mut bytes = [0u8; 48];
    getrandom::fill(&mut bytes).map_err(|error| Error::Auth(error.to_string()))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn challenge_matches_rfc_7636_example() {
        assert_eq!(
            code_challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn scopes_are_separated_by_single_spaces() {
        assert!(!SCOPES.contains("  "));
        assert_eq!(SCOPES.split(' ').count(), 9);
    }
}
