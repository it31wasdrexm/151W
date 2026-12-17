//! Адреса Spotify. В отладочной сборке их можно подменить тестовым сервером.

pub fn api() -> String {
    address("W151_API_URL", "https://api.spotify.com/v1")
}

pub fn accounts() -> String {
    address("W151_ACCOUNTS_URL", "https://accounts.spotify.com")
}

#[cfg(debug_assertions)]
fn address(variable: &str, default: &str) -> String {
    std::env::var(variable).unwrap_or_else(|_| default.to_owned())
}

// В релизе подмены нет: иначе токен можно было бы увести на чужой сервер.
#[cfg(not(debug_assertions))]
fn address(_variable: &str, default: &str) -> String {
    default.to_owned()
}
