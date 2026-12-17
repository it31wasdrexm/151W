//! Ключи, вход и выход из аккаунта.

mod view;

use iced::{Task, task};

use super::{library, player};
use crate::app::{App, Message as AppMessage};
use crate::spotify::{Client, Error};
use crate::storage::secrets::{self, Secret};
use crate::storage::settings::{self, Settings};
use crate::storage::{self};

pub use view::view;

#[derive(Clone)]
pub struct Saved {
    refresh_token: Option<String>,
    soloist_key: Option<String>,
}

#[derive(Clone)]
pub enum Message {
    Restored(Result<Saved, storage::Error>),
    ClientIdChanged(String),
    SoloistPathChanged(String),
    SoloistKeyChanged(String),
    Save,
    SecretStored(Result<(), storage::Error>),
    LogIn,
    CancelLogIn,
    LoggedIn(Result<(Client, Option<storage::Error>), Error>),
    LogOut,
}

pub struct State {
    client_id: String,
    soloist_path: String,
    /// Новый ключ из поля ввода. Сохранённый ключ в поле не показываем.
    new_soloist_key: String,
    pub soloist_key: Option<String>,
    is_restoring: bool,
    login: Option<task::Handle>,
}

impl State {
    pub fn new(settings: &Settings) -> Self {
        State {
            client_id: settings.client_id.clone(),
            soloist_path: settings.soloist_path.clone(),
            new_soloist_key: String::new(),
            soloist_key: None,
            is_restoring: true,
            login: None,
        }
    }

    pub fn is_logging_in(&self) -> bool {
        self.login.is_some()
    }
}

/// Достаёт секреты при запуске.
pub fn restore() -> Task<AppMessage> {
    let load = async {
        Ok(Saved {
            refresh_token: secrets::load(Secret::RefreshToken).await?,
            soloist_key: secrets::load(Secret::SoloistKey).await?,
        })
    };
    Task::perform(load, |saved| AppMessage::Auth(Message::Restored(saved)))
}

pub fn update(app: &mut App, message: Message) -> Task<AppMessage> {
    match message {
        Message::Restored(result) => restored(app, result),
        Message::ClientIdChanged(value) => {
            app.auth.client_id = value;
            Task::none()
        }
        Message::SoloistPathChanged(value) => {
            app.auth.soloist_path = value;
            Task::none()
        }
        Message::SoloistKeyChanged(value) => {
            app.auth.new_soloist_key = value;
            Task::none()
        }
        Message::Save => save(app),
        Message::SecretStored(Ok(())) => Task::none(),
        Message::SecretStored(Err(error)) => app.notify(error.to_string()),
        Message::LogIn => log_in(app),
        Message::CancelLogIn => {
            if let Some(login) = app.auth.login.take() {
                login.abort();
            }
            Task::none()
        }
        Message::LoggedIn(result) => {
            app.auth.login = None;
            match result {
                Ok((client, save_error)) => {
                    let start = enter(app, client);
                    let notice = match save_error {
                        Some(error) => app.notify(format!("Вход не сохранится: {error}")),
                        None => Task::none(),
                    };
                    Task::batch([start, notice])
                }
                Err(error) => app.fail(&error),
            }
        }
        Message::LogOut => log_out(app),
    }
}

fn restored(app: &mut App, result: Result<Saved, storage::Error>) -> Task<AppMessage> {
    app.auth.is_restoring = false;
    let saved = match result {
        Ok(saved) => saved,
        Err(error) => return app.notify(error.to_string()),
    };
    app.auth.soloist_key = saved.soloist_key;
    let Some(token) = saved.refresh_token else {
        return Task::none();
    };
    if app.settings.client_id.is_empty() {
        return Task::none();
    }
    match Client::restore(app.settings.client_id.clone(), token) {
        Ok(client) => enter(app, client),
        Err(error) => app.fail(&error),
    }
}

fn enter(app: &mut App, client: Client) -> Task<AppMessage> {
    app.client = Some(client);
    app.reset_pages();
    player::start(app);
    library::load(app)
}

/// Сохраняет форму. Если вход был с другим Client ID, он больше не действует.
fn save(app: &mut App) -> Task<AppMessage> {
    let new = Settings {
        client_id: app.auth.client_id.trim().to_owned(),
        soloist_path: app.auth.soloist_path.trim().to_owned(),
        theme: app.settings.theme,
    };
    if let Err(error) = settings::save(&new) {
        return app.notify(error.to_string());
    }
    let has_new_client = new.client_id != app.settings.client_id;
    let has_new_path = new.soloist_path != app.settings.soloist_path;
    app.settings = new;

    let key = std::mem::take(&mut app.auth.new_soloist_key)
        .trim()
        .to_owned();
    let has_new_key = !key.is_empty();
    let store_key = if has_new_key {
        app.auth.soloist_key = Some(key.clone());
        Task::perform(secrets::save(Secret::SoloistKey, key), |result| {
            AppMessage::Auth(Message::SecretStored(result))
        })
    } else {
        Task::none()
    };

    let session = if app.client.is_none() {
        Task::none()
    } else if has_new_client {
        log_out(app)
    } else {
        if has_new_path || has_new_key {
            player::start(app);
        }
        app.notify("Сохранено")
    };
    Task::batch([store_key, session])
}

fn log_in(app: &mut App) -> Task<AppMessage> {
    let saved = save(app);
    let client_id = app.settings.client_id.clone();
    if client_id.is_empty() {
        return Task::batch([saved, app.notify("Сначала впиши Client ID")]);
    }
    let (login, handle) = Task::perform(Client::log_in(client_id), |result| {
        AppMessage::Auth(Message::LoggedIn(result))
    })
    .abortable();
    app.auth.login = Some(handle.abort_on_drop());
    Task::batch([saved, login])
}

pub fn log_out(app: &mut App) -> Task<AppMessage> {
    app.client = None;
    app.reset_pages();
    app.player.stop();
    library::clear(app);
    Task::perform(secrets::delete(Secret::RefreshToken), |result| {
        AppMessage::Auth(Message::SecretStored(result))
    })
}
