//! Маленький локальный сервер, который ждёт возврата из браузера после входа.

use std::time::Duration;

use reqwest::Url;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use super::Error;
use crate::i18n::tr;

/// Браузер может открыть соединение и молчать, поэтому долго не ждём.
const READ_TIMEOUT: Duration = Duration::from_secs(2);
const MAX_REQUEST: usize = 8 * 1024;

pub async fn wait_for_code(listener: &TcpListener, state: &str) -> Result<String, Error> {
    loop {
        let (mut stream, _) = listener
            .accept()
            .await
            .map_err(|error| Error::Auth(error.to_string()))?;
        let request = read_request(&mut stream).await;
        match parse_request(&request, state) {
            Some(result) => {
                let text = match &result {
                    Ok(_) => tr(
                        "Готово, вернись в 151W. Эту вкладку можно закрыть.",
                        "Done, go back to 151W. You can close this tab.",
                    ),
                    Err(_) => tr(
                        "Вход отменён. Вернись в 151W и попробуй ещё раз.",
                        "Login was cancelled. Go back to 151W and try again.",
                    ),
                };
                respond(&mut stream, "200 OK", text).await;
                return result;
            }
            None => {
                respond(
                    &mut stream,
                    "404 Not Found",
                    tr("Здесь ничего нет.", "Nothing here."),
                )
                .await
            }
        }
    }
}

async fn read_request(stream: &mut TcpStream) -> String {
    let mut data = Vec::new();
    let mut chunk = [0u8; 1024];
    let read = async {
        while data.len() < MAX_REQUEST && !data.windows(2).any(|pair| pair == b"\r\n") {
            match stream.read(&mut chunk).await {
                Ok(count) if count > 0 => data.extend_from_slice(&chunk[..count]),
                _ => break,
            }
        }
    };
    // По таймауту отдаём то, что успели прочитать: неполный запрос просто не разберётся.
    let _ = tokio::time::timeout(READ_TIMEOUT, read).await;
    String::from_utf8_lossy(&data).into_owned()
}

/// `None` — запрос не наш (например, favicon или чужой `state`), ждём дальше.
fn parse_request(request: &str, expected_state: &str) -> Option<Result<String, Error>> {
    let target = request.strip_prefix("GET ")?.split(' ').next()?;
    let url = Url::parse("http://127.0.0.1").ok()?.join(target).ok()?;
    if url.path() != "/callback" {
        return None;
    }
    let value = |name: &str| {
        url.query_pairs()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.into_owned())
    };
    if value("state")? != expected_state {
        return None;
    }
    if let Some(error) = value("error") {
        return Some(Err(Error::Auth(error)));
    }
    value("code").map(Ok)
}

async fn respond(stream: &mut TcpStream, status: &str, text: &str) {
    let body = format!("<!DOCTYPE html><meta charset=\"utf-8\"><title>151W</title><p>{text}</p>");
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    if let Err(error) = stream.write_all(response.as_bytes()).await {
        eprintln!("браузер не получил страницу ответа: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_code_only_with_our_state() {
        let good = parse_request("GET /callback?code=abc&state=s1 HTTP/1.1\r\n", "s1");
        assert!(matches!(good, Some(Ok(code)) if code == "abc"));
        assert!(parse_request("GET /callback?code=abc&state=other HTTP/1.1\r\n", "s1").is_none());
        assert!(parse_request("GET /callback?code=abc HTTP/1.1\r\n", "s1").is_none());
        assert!(parse_request("GET /favicon.ico HTTP/1.1\r\n", "s1").is_none());
        assert!(parse_request("", "s1").is_none());
    }

    #[test]
    fn reports_denied_access() {
        let denied = parse_request(
            "GET /callback?error=access_denied&state=s1 HTTP/1.1\r\n",
            "s1",
        );
        assert!(matches!(denied, Some(Err(Error::Auth(_)))));
    }
}
