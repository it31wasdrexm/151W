//! Запросы к Web API: токен, повторы и лимиты.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use reqwest::header::{CONTENT_LENGTH, RETRY_AFTER};
use reqwest::{Method, Response, StatusCode};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::{Error, auth, endpoints};
use crate::storage::secrets::{self, Secret};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_ATTEMPTS: u32 = 4;
/// Обновляем токен чуть раньше срока, чтобы он не протух в пути.
const EXPIRY_MARGIN: Duration = Duration::from_secs(60);
/// Короткую паузу после `429` пережидаем сами, про длинную говорим пользователю.
const MAX_SILENT_WAIT: Duration = Duration::from_secs(30);
const DEFAULT_RETRY_AFTER: Duration = Duration::from_secs(5);

pub type Query<'a> = &'a [(&'a str, String)];

#[derive(Clone)]
pub struct Client(Arc<Inner>);

struct Inner {
    http: reqwest::Client,
    client_id: String,
    session: tokio::sync::Mutex<Session>,
    blocked_until: Mutex<Option<Instant>>,
}

struct Session {
    access: Option<Access>,
    refresh_token: String,
}

struct Access {
    token: String,
    expires_at: Instant,
}

impl Access {
    fn new(token: String, expires_in: u64) -> Self {
        Access {
            token,
            expires_at: Instant::now() + Duration::from_secs(expires_in),
        }
    }
}

impl Client {
    /// Вход через браузер. Токен сразу сохраняется в системное хранилище.
    pub async fn log_in(client_id: String) -> Result<(Self, Option<crate::storage::Error>), Error> {
        let http = http_client()?;
        let tokens = auth::log_in(&http, &client_id).await?;
        let refresh_token = tokens
            .refresh_token
            .ok_or_else(|| Error::Auth("Spotify не прислал refresh token".to_owned()))?;
        let save_error = secrets::save(Secret::RefreshToken, refresh_token.clone())
            .await
            .err();
        let access = Access::new(tokens.access_token, tokens.expires_in);
        let client = Self::new(http, client_id, Some(access), refresh_token);
        Ok((client, save_error))
    }

    /// Вход по сохранённому токену. Сеть понадобится только при первом запросе.
    pub fn restore(client_id: String, refresh_token: String) -> Result<Self, Error> {
        Ok(Self::new(http_client()?, client_id, None, refresh_token))
    }

    fn new(
        http: reqwest::Client,
        client_id: String,
        access: Option<Access>,
        refresh_token: String,
    ) -> Self {
        Client(Arc::new(Inner {
            http,
            client_id,
            session: tokio::sync::Mutex::new(Session {
                access,
                refresh_token,
            }),
            blocked_until: Mutex::new(None),
        }))
    }

    pub async fn get<T: DeserializeOwned>(&self, path: &str, query: Query<'_>) -> Result<T, Error> {
        let response = self.send(Method::GET, path, query, None).await?;
        Ok(response.json().await?)
    }

    pub async fn send(
        &self,
        method: Method,
        path: &str,
        query: Query<'_>,
        body: Option<&Value>,
    ) -> Result<Response, Error> {
        let url = format!("{}{path}", endpoints::api());
        let mut has_renewed_token = false;
        for _ in 0..MAX_ATTEMPTS {
            self.wait_for_rate_limit().await?;
            let token = self.access_token().await?;
            let request = self
                .0
                .http
                .request(method.clone(), &url)
                .query(query)
                .bearer_auth(&token);
            let request = match body {
                Some(body) => request.json(body),
                // Без этого заголовка сервер отклоняет пустые PUT и DELETE (411).
                None if method != Method::GET => request.header(CONTENT_LENGTH, 0),
                None => request,
            };
            let response = request.send().await?;
            match response.status() {
                status if status.is_success() => return Ok(response),
                StatusCode::UNAUTHORIZED if !has_renewed_token => {
                    has_renewed_token = true;
                    self.forget_access_token(&token).await;
                }
                StatusCode::UNAUTHORIZED => return Err(Error::SessionExpired),
                StatusCode::TOO_MANY_REQUESTS => self.block_for(retry_after(&response)),
                _ => return Err(api_error(response).await),
            }
        }
        let seconds = self.blocked_for().map_or(0, |wait| wait.as_secs() + 1);
        Err(Error::RateLimited(seconds))
    }

    /// Замок держим на время обновления: одновременно токен меняет только один запрос.
    async fn access_token(&self) -> Result<String, Error> {
        let mut session = self.0.session.lock().await;
        if let Some(access) = &session.access
            && Instant::now() + EXPIRY_MARGIN < access.expires_at
        {
            return Ok(access.token.clone());
        }
        let tokens = auth::refresh(&self.0.http, &self.0.client_id, &session.refresh_token).await?;
        session.access = Some(Access::new(tokens.access_token.clone(), tokens.expires_in));
        if let Some(new_token) = tokens.refresh_token
            && new_token != session.refresh_token
        {
            session.refresh_token = new_token.clone();
            if let Err(error) = secrets::save(Secret::RefreshToken, new_token).await {
                eprintln!("новый токен не сохранён, после перезапуска нужен вход: {error}");
            }
        }
        Ok(tokens.access_token)
    }

    async fn forget_access_token(&self, rejected: &str) {
        let mut session = self.0.session.lock().await;
        let is_same = session
            .access
            .as_ref()
            .is_some_and(|access| access.token == rejected);
        if is_same {
            session.access = None;
        }
    }

    async fn wait_for_rate_limit(&self) -> Result<(), Error> {
        while let Some(wait) = self.blocked_for() {
            if wait > MAX_SILENT_WAIT {
                return Err(Error::RateLimited(wait.as_secs() + 1));
            }
            tokio::time::sleep(wait).await;
        }
        Ok(())
    }

    fn blocked_for(&self) -> Option<Duration> {
        let until = *self
            .0
            .blocked_until
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        until?
            .checked_duration_since(Instant::now())
            .filter(|wait| !wait.is_zero())
    }

    fn block_for(&self, wait: Duration) {
        let mut until = self
            .0
            .blocked_until
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        *until = Instant::now().checked_add(wait).max(*until);
    }
}

fn http_client() -> Result<reqwest::Client, Error> {
    Ok(reqwest::Client::builder()
        .timeout(REQUEST_TIMEOUT)
        .build()?)
}

fn retry_after(response: &Response) -> Duration {
    response
        .headers()
        .get(RETRY_AFTER)
        .and_then(|value| value.to_str().ok()?.parse().ok())
        .map_or(DEFAULT_RETRY_AFTER, Duration::from_secs)
}

async fn api_error(response: Response) -> Error {
    #[derive(Deserialize)]
    struct Body {
        error: Details,
    }
    #[derive(Deserialize)]
    struct Details {
        message: String,
    }

    let status = response.status();
    let message = match response.json::<Body>().await {
        Ok(body) => body.error.message,
        Err(_) => status.canonical_reason().unwrap_or_default().to_owned(),
    };
    Error::Api {
        status: status.as_u16(),
        message,
    }
}
