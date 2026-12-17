//! Библиотека пользователя: профиль, подписки и плейлисты.

use iced::Task;

use crate::app::{App, Message as AppMessage};
use crate::spotify::Error;
use crate::spotify::models::{Entry, Profile};
use crate::storage::library_cache::{self, Snapshot};

#[derive(Clone)]
pub enum Part {
    User(Profile),
    Artists(Vec<Entry>),
    Playlists(Vec<Entry>),
}

#[derive(Clone)]
pub enum Message {
    /// Номер загрузки и её часть.
    Loaded(u64, Result<Part, Error>),
}

#[derive(Default)]
pub struct State {
    pub data: Snapshot,
    load_id: u64,
    parts_left: u8,
}

impl State {
    pub fn from_cache() -> Self {
        State {
            data: library_cache::load(),
            ..State::default()
        }
    }

    pub fn is_loading(&self) -> bool {
        self.parts_left > 0
    }
}

pub fn load(app: &mut App) -> Task<AppMessage> {
    let Some(client) = app.client.clone() else {
        return Task::none();
    };
    let id = app.next_id();
    app.library.load_id = id;

    let (user, artists, playlists) = (client.clone(), client.clone(), client);
    let parts = [
        Task::future(async move { user.profile().await.map(Part::User) }),
        Task::future(async move { artists.followed_artists().await.map(Part::Artists) }),
        Task::future(async move { playlists.playlists().await.map(Part::Playlists) }),
    ];
    app.library.parts_left = parts.len() as u8;
    Task::batch(parts).map(move |part| AppMessage::Library(Message::Loaded(id, part)))
}

pub fn update(app: &mut App, message: Message) -> Task<AppMessage> {
    let Message::Loaded(id, result) = message;
    if id != app.library.load_id {
        return Task::none();
    }
    app.library.parts_left = app.library.parts_left.saturating_sub(1);
    let failure = match result {
        Ok(part) => {
            apply(app, part);
            Task::none()
        }
        Err(error) => app.fail(&error),
    };
    let save = if app.library.is_loading() || app.client.is_none() {
        Task::none()
    } else {
        save(app.library.data.clone())
    };
    Task::batch([failure, save])
}

fn apply(app: &mut App, part: Part) {
    let data = &mut app.library.data;
    match part {
        Part::User(user) => data.user = user,
        Part::Artists(artists) => data.artists = artists,
        Part::Playlists(playlists) => data.playlists = playlists,
    }
}

fn save(snapshot: Snapshot) -> Task<AppMessage> {
    Task::future(async move {
        let saved = tokio::task::spawn_blocking(move || library_cache::save(&snapshot)).await;
        match saved {
            Ok(Ok(())) => {}
            Ok(Err(error)) => eprintln!("библиотека не сохранилась: {error}"),
            Err(error) => eprintln!("библиотека не сохранилась: {error}"),
        }
    })
    .discard()
}

/// Забывает библиотеку при выходе из аккаунта.
pub fn clear(app: &mut App) {
    app.library = State::default();
    if let Err(error) = library_cache::clear() {
        eprintln!("копия библиотеки не удалена: {error}");
    }
}
