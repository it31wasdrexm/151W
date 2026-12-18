//! Поиск треков, артистов, альбомов и плейлистов.

mod view;

use std::collections::HashSet;

use iced::Task;

use super::likes;
use crate::app::{App, Message as AppMessage, Route};
use crate::i18n::tr;
use crate::spotify::models::{Entry, Page, Track};
use crate::spotify::{Error, SearchPage};
use crate::ui::covers::{Key, Shape};
use crate::ui::widgets::entry_shape;

pub use view::{input, view};

const ALL_TYPES: &str = "track,artist,album,playlist";

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Tracks,
    Artists,
    Albums,
    Playlists,
}

impl Tab {
    const ALL: [Tab; 4] = [Tab::Tracks, Tab::Artists, Tab::Albums, Tab::Playlists];

    fn label(self) -> &'static str {
        match self {
            Tab::Tracks => tr("Треки", "Tracks"),
            Tab::Artists => tr("Артисты", "Artists"),
            Tab::Albums => tr("Альбомы", "Albums"),
            Tab::Playlists => tr("Плейлисты", "Playlists"),
        }
    }

    fn api_type(self) -> &'static str {
        match self {
            Tab::Tracks => "track",
            Tab::Artists => "artist",
            Tab::Albums => "album",
            Tab::Playlists => "playlist",
        }
    }
}

#[derive(Clone)]
pub enum Message {
    TextChanged(String),
    Submit,
    TabChosen(Tab),
    More,
    Loaded(u64, Result<SearchPage, Error>),
}

#[derive(Default)]
pub struct State {
    text: String,
    /// Что искали на самом деле: поле ввода могли уже поменять.
    submitted: String,
    tab: Tab,
    tracks: Page<Track>,
    artists: Page<Entry>,
    albums: Page<Entry>,
    playlists: Page<Entry>,
    request_id: u64,
    is_loading: bool,
}

pub fn update(app: &mut App, message: Message) -> Task<AppMessage> {
    match message {
        Message::TextChanged(text) => {
            app.search.text = text;
            Task::none()
        }
        Message::Submit => submit(app),
        Message::TabChosen(tab) => {
            app.search.tab = tab;
            Task::none()
        }
        Message::More => match app.search.next() {
            Some(offset) if !app.search.is_loading => {
                request(app, app.search.tab.api_type(), offset)
            }
            _ => Task::none(),
        },
        Message::Loaded(id, result) => loaded(app, id, result),
    }
}

fn submit(app: &mut App) -> Task<AppMessage> {
    let text = app.search.text.trim().to_owned();
    if text.is_empty() {
        return Task::none();
    }
    app.search = State {
        text: std::mem::take(&mut app.search.text),
        submitted: text,
        tab: app.search.tab,
        ..State::default()
    };
    Task::batch([
        Task::done(AppMessage::Open(Route::Search)),
        request(app, ALL_TYPES, 0),
    ])
}

fn request(app: &mut App, types: &'static str, offset: u32) -> Task<AppMessage> {
    let Some(client) = app.client.clone() else {
        return Task::none();
    };
    let id = app.next_id();
    app.search.request_id = id;
    app.search.is_loading = true;
    let text = app.search.submitted.clone();
    Task::future(async move {
        let result = client.search(&text, types, offset).await;
        AppMessage::Search(Message::Loaded(id, result))
    })
}

fn loaded(app: &mut App, id: u64, result: Result<SearchPage, Error>) -> Task<AppMessage> {
    if id != app.search.request_id {
        return Task::none();
    }
    app.search.is_loading = false;
    let found = match result {
        Ok(found) => found,
        Err(error) => return app.fail(&error),
    };
    let state = &mut app.search;
    append(&mut state.artists, found.artists);
    append(&mut state.albums, found.albums);
    append(&mut state.playlists, found.playlists);
    let first_new = state.tracks.items.len();
    append(&mut state.tracks, found.tracks);
    likes::check(app, &app.search.tracks.items[first_new..])
}

fn append<T>(list: &mut Page<T>, more: Option<Page<T>>) {
    if let Some(more) = more {
        list.items.extend(more.items);
        list.next = more.next;
    }
}

impl State {
    fn entries(&self) -> &Page<Entry> {
        match self.tab {
            Tab::Playlists => &self.playlists,
            Tab::Albums => &self.albums,
            Tab::Artists | Tab::Tracks => &self.artists,
        }
    }

    fn next(&self) -> Option<u32> {
        match self.tab {
            Tab::Tracks => self.tracks.next,
            _ => self.entries().next,
        }
    }

    fn is_empty(&self) -> bool {
        match self.tab {
            Tab::Tracks => self.tracks.items.is_empty(),
            _ => self.entries().items.is_empty(),
        }
    }

    pub fn wanted_covers(&self, wanted: &mut HashSet<Key>) {
        if self.tab == Tab::Tracks {
            let covers = self.tracks.items.iter().filter_map(|t| t.cover.clone());
            wanted.extend(covers.map(|url| Key {
                url,
                shape: Shape::Row,
            }));
            return;
        }
        wanted.extend(self.entries().items.iter().filter_map(|entry| {
            Some(Key {
                url: entry.cover.clone()?,
                shape: entry_shape(entry),
            })
        }));
    }
}
