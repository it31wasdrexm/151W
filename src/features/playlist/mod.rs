//! Страница со списком треков: плейлист, альбом или лайки.

mod view;

use std::collections::HashSet;

use iced::Task;

use super::likes;
use crate::app::{App, Message as AppMessage};
use crate::i18n::tr;
use crate::spotify::models::{Entry, Page, Track};
use crate::spotify::{Error, PlayRequest};
use crate::ui::covers::{Key, Shape};
use crate::ui::row_heights::RowHeights;
use crate::ui::track_row;
use crate::ui::virtual_list::{self, Viewport};

const LIST_ID: &str = "tracks";
/// Догружаем заранее, чтобы прокрутка не упиралась в конец.
const LOAD_AHEAD_ROWS: usize = 15;
/// У лайков и поиска нет своего контекста, поэтому треки отправляем списком.
const MAX_SENT_TRACKS: usize = 100;

#[derive(Clone, PartialEq)]
pub enum Source {
    Liked,
    Playlist(Entry),
    Album(Entry),
}

#[derive(Clone)]
pub enum Message {
    Scrolled(Viewport),
    Retry,
    Loaded(u64, Result<Page<Track>, Error>),
}

pub struct State {
    id: u64,
    source: Source,
    tracks: Vec<Track>,
    next: Option<u32>,
    is_loading: bool,
    has_failed: bool,
    viewport: Viewport,
}

pub fn open(app: &mut App, source: Source) -> Task<AppMessage> {
    app.tracks = Some(State {
        id: app.next_id(),
        source,
        tracks: Vec::new(),
        next: Some(0),
        is_loading: false,
        has_failed: false,
        viewport: Viewport::default(),
    });
    Task::batch([virtual_list::scroll_to_top(LIST_ID), load_more(app)])
}

pub fn update(app: &mut App, message: Message) -> Task<AppMessage> {
    match message {
        Message::Scrolled(viewport) => {
            if let Some(page) = &mut app.tracks {
                page.viewport = viewport;
            }
            load_if_needed(app)
        }
        Message::Retry => load_more(app),
        Message::Loaded(id, result) => loaded(app, id, result),
    }
}

fn loaded(app: &mut App, id: u64, result: Result<Page<Track>, Error>) -> Task<AppMessage> {
    let Some(page) = app.tracks.as_mut().filter(|page| page.id == id) else {
        return Task::none();
    };
    page.is_loading = false;
    let first_new = page.tracks.len();
    match result {
        Ok(loaded) => {
            page.next = loaded.next;
            page.tracks.extend(loaded.items);
        }
        Err(error) => {
            page.has_failed = true;
            return app.fail(&error);
        }
    }
    let Some(page) = &app.tracks else {
        return Task::none();
    };
    // Новые треки проверяем прямо в списке страницы, без копии.
    let new_tracks = &page.tracks[first_new..];
    if page.source == Source::Liked {
        app.likes.remember_liked(new_tracks);
    }
    let check = likes::check(app, new_tracks);
    Task::batch([check, load_if_needed(app)])
}

/// После ошибки сами не повторяем: для этого есть кнопка.
fn load_if_needed(app: &mut App) -> Task<AppMessage> {
    let is_needed = app.tracks.as_ref().is_some_and(|page| {
        let last_visible = page.visible_rows().end;
        !page.has_failed && last_visible + LOAD_AHEAD_ROWS >= page.tracks.len()
    });
    if is_needed {
        load_more(app)
    } else {
        Task::none()
    }
}

fn load_more(app: &mut App) -> Task<AppMessage> {
    let (Some(client), Some(page)) = (app.client.clone(), &mut app.tracks) else {
        return Task::none();
    };
    let Some(offset) = page.next.filter(|_| !page.is_loading) else {
        return Task::none();
    };
    page.is_loading = true;
    page.has_failed = false;
    let (id, source) = (page.id, page.source.clone());
    Task::future(async move {
        let result = match &source {
            Source::Liked => client.liked_tracks(offset).await,
            Source::Playlist(playlist) => client.playlist_tracks(&playlist.id, offset).await,
            Source::Album(album) => client.album_tracks(album, offset).await,
        };
        AppMessage::Tracks(Message::Loaded(id, result))
    })
}

/// Так называются лайкнутые треки во всём приложении.
pub fn liked_name() -> &'static str {
    tr("Любимые треки", "Liked Songs")
}

/// Открытый сейчас плейлист, если его можно менять.
pub fn open_editable(app: &App) -> Option<&Entry> {
    match &app.tracks.as_ref()?.source {
        Source::Playlist(playlist) if playlist.is_editable_by(&app.library.data.user.id) => {
            Some(playlist)
        }
        _ => None,
    }
}

fn open_playlist<'a>(app: &'a mut App, playlist: &Entry) -> Option<&'a mut State> {
    app.tracks
        .as_mut()
        .filter(|page| matches!(&page.source, Source::Playlist(open) if open.id == playlist.id))
}

/// Новый трек попадает в конец. Если конец ещё не загружен, он придёт сам.
pub fn track_added(app: &mut App, playlist: &Entry, track: Track) {
    if let Some(page) = open_playlist(app, playlist)
        && page.next.is_none()
    {
        page.tracks.push(track);
    }
}

pub fn track_removed(app: &mut App, playlist: &Entry, track: &Track) {
    if let Some(page) = open_playlist(app, playlist) {
        let before = page.tracks.len();
        page.tracks.retain(|other| other.uri != track.uri);
        let removed = (before - page.tracks.len()) as u32;
        page.next = page.next.map(|next| next.saturating_sub(removed));
    }
}

/// Список лайков на сервере сдвинулся, значит сдвигается и место продолжения.
pub fn like_changed(app: &mut App, is_liked: bool) {
    if let Some(page) = app.tracks.as_mut().filter(|p| p.source == Source::Liked) {
        page.next = page.next.map(|next| {
            if is_liked {
                next + 1
            } else {
                next.saturating_sub(1)
            }
        });
    }
}

/// Запуск списка без контекста, начиная с выбранного трека. После конца списка идёт
/// его начало: иначе повтор и перемешка не знали бы про треки выше выбранного.
pub fn play_tracks(tracks: &[Track], first: usize) -> PlayRequest {
    let (before, after) = tracks.split_at(first.min(tracks.len()));
    let uris = after
        .iter()
        .chain(before)
        .filter(|track| track.is_catalog_track())
        .take(MAX_SENT_TRACKS)
        .map(|track| track.uri.clone());
    PlayRequest::Tracks(uris.collect())
}

impl State {
    fn heights(&self) -> RowHeights {
        RowHeights::uniform(self.tracks.len(), track_row::HEIGHT)
    }

    fn visible_rows(&self) -> std::ops::Range<usize> {
        self.viewport.visible_rows(&self.heights())
    }

    fn play_from(&self, index: usize) -> PlayRequest {
        match &self.source {
            Source::Liked => play_tracks(&self.tracks, index),
            Source::Playlist(entry) | Source::Album(entry) => PlayRequest::Context {
                uri: entry.uri.clone(),
                from: self.tracks.get(index).map(|track| track.uri.clone()),
            },
        }
    }

    pub fn wanted_covers(&self, wanted: &mut HashSet<Key>) {
        if let Source::Playlist(entry) | Source::Album(entry) = &self.source {
            wanted.extend(entry.cover.clone().map(|url| Key {
                url,
                shape: Shape::Header,
            }));
        }
        let visible = &self.tracks[self.visible_rows()];
        wanted.extend(visible.iter().filter_map(|track| {
            Some(Key {
                url: track.cover.clone()?,
                shape: Shape::Row,
            })
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(uri: &str) -> Track {
        Track {
            uri: uri.to_owned(),
            name: String::new(),
            artists: Vec::new(),
            cover: None,
            duration_ms: 0,
        }
    }

    #[test]
    fn list_starts_from_chosen_track_and_wraps() {
        let tracks = [
            track("spotify:track:1"),
            track("spotify:local:x"),
            track("spotify:track:2"),
            track("spotify:track:3"),
        ];
        let expected = ["spotify:track:2", "spotify:track:3", "spotify:track:1"];
        assert_eq!(
            play_tracks(&tracks, 2),
            PlayRequest::Tracks(expected.map(str::to_owned).to_vec())
        );
    }
}
