//! Библиотека пользователя: подписки, плейлисты и последние лайки.

use iced::Task;

use crate::app::{App, Message as AppMessage};
use crate::spotify::Error;
use crate::spotify::models::{Entry, Page, Track};
use crate::storage::library_cache::{self, Snapshot};

#[derive(Clone)]
pub enum Part {
    User(String),
    Artists(Vec<Entry>),
    Playlists(Vec<Entry>),
    Liked(Page<Track>),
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

    let (user, artists, playlists, liked) =
        (client.clone(), client.clone(), client.clone(), client);
    let parts = [
        Task::future(async move { user.user_id().await.map(Part::User) }),
        Task::future(async move { artists.followed_artists().await.map(Part::Artists) }),
        Task::future(async move { playlists.playlists().await.map(Part::Playlists) }),
        Task::future(async move { liked.liked_tracks(0).await.map(Part::Liked) }),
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
        Part::User(id) => data.user_id = id,
        Part::Artists(artists) => data.artists = artists,
        Part::Playlists(playlists) => data.playlists = playlists,
        Part::Liked(page) => {
            app.likes.remember_liked(&page.items);
            data.liked = page.items;
        }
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

pub fn like_changed(app: &mut App, track: &Track, is_liked: bool) {
    let liked = &mut app.library.data.liked;
    liked.retain(|other| other.uri != track.uri);
    if is_liked {
        liked.insert(0, track.clone());
    }
}
