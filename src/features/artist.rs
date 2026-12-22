//! Страница артиста: треки, альбомы и синглы.

use std::collections::HashSet;

use iced::widget::{column, container, row};
use iced::{Center, Fill, Task};

use super::{likes, player, playlist};
use crate::app::{App, Message as AppMessage, Route};
use crate::i18n::tr;
use crate::spotify::models::{ArtistLink, Entry, Page, Track};
use crate::spotify::{Error, PlayRequest};
use crate::ui::Element;
use crate::ui::covers::{Key, Shape};
use crate::ui::theme::Tone;
use crate::ui::track_row::track_row;
use crate::ui::widgets::{
    PAGE_PADDING, cards, cover, flat_button, header_button, heading, hint, line, list_panel, page,
    title,
};

#[derive(Clone)]
pub enum Message {
    MoreTracks,
    MoreAlbums,
    TracksLoaded(u64, Result<Page<Track>, Error>),
    AlbumsLoaded(u64, Result<Page<Entry>, Error>),
    DetailsLoaded(u64, Result<Option<Entry>, Error>),
}

/// Список, который подгружается кнопкой «Ещё».
struct List<T> {
    items: Vec<T>,
    next: Option<u32>,
    is_loading: bool,
}

impl<T> List<T> {
    fn new() -> Self {
        List {
            items: Vec::new(),
            next: Some(0),
            is_loading: false,
        }
    }

    /// Откуда грузить дальше. `None` — уже грузим или всё загружено.
    fn start_loading(&mut self) -> Option<u32> {
        let offset = self.next.filter(|_| !self.is_loading)?;
        self.is_loading = true;
        Some(offset)
    }

    fn footer<'a>(&self, empty: &'a str, more: Message) -> Option<Element<'a>> {
        if self.is_loading {
            Some(hint(tr("Загружаю…", "Loading…")))
        } else if self.next.is_some() {
            Some(flat_button(
                tr("Ещё", "More"),
                Some(AppMessage::Artist(more)),
            ))
        } else {
            self.items.is_empty().then(|| hint(empty))
        }
    }
}

pub struct State {
    id: u64,
    artist: Entry,
    tracks: List<Track>,
    albums: List<Entry>,
}

/// Открывает артиста по имени в строке трека. Из подписок берём его целиком, с фото.
pub fn open_link(app: &mut App, link: ArtistLink) -> Task<AppMessage> {
    let Some(id) = link.id else {
        return Task::none();
    };
    let followed = app
        .library
        .data
        .artists
        .iter()
        .find(|artist| artist.id == id);
    let artist = followed
        .cloned()
        .unwrap_or_else(|| Entry::artist(&id, &link.name));
    app.open(Route::Artist(artist))
}

pub fn open(app: &mut App, artist: Entry) -> Task<AppMessage> {
    let has_photo = artist.cover.is_some();
    app.artist = Some(State {
        id: app.next_id(),
        artist,
        tracks: List::new(),
        albums: List::new(),
    });
    let details = if has_photo {
        Task::none()
    } else {
        load_details(app)
    };
    Task::batch([load_tracks(app), load_albums(app), details])
}

fn load_details(app: &App) -> Task<AppMessage> {
    let (Some(client), Some(page)) = (app.client.clone(), &app.artist) else {
        return Task::none();
    };
    let (id, artist_id) = (page.id, page.artist.id.clone());
    Task::future(async move {
        let result = client.artist(&artist_id).await;
        AppMessage::Artist(Message::DetailsLoaded(id, result))
    })
}

fn load_tracks(app: &mut App) -> Task<AppMessage> {
    let (Some(client), Some(page)) = (app.client.clone(), &mut app.artist) else {
        return Task::none();
    };
    let Some(offset) = page.tracks.start_loading() else {
        return Task::none();
    };
    let (id, artist) = (page.id, page.artist.clone());
    Task::future(async move {
        let result = client.artist_tracks(&artist, offset).await;
        AppMessage::Artist(Message::TracksLoaded(id, result))
    })
}

fn load_albums(app: &mut App) -> Task<AppMessage> {
    let (Some(client), Some(page)) = (app.client.clone(), &mut app.artist) else {
        return Task::none();
    };
    let Some(offset) = page.albums.start_loading() else {
        return Task::none();
    };
    let (id, artist_id) = (page.id, page.artist.id.clone());
    Task::future(async move {
        let result = client.artist_albums(&artist_id, offset).await;
        AppMessage::Artist(Message::AlbumsLoaded(id, result))
    })
}

pub fn update(app: &mut App, message: Message) -> Task<AppMessage> {
    match message {
        Message::MoreTracks => load_tracks(app),
        Message::MoreAlbums => load_albums(app),
        Message::TracksLoaded(id, result) => {
            let Some(page) = app.artist.as_mut().filter(|page| page.id == id) else {
                return Task::none();
            };
            page.tracks.is_loading = false;
            match result {
                Ok(loaded) => {
                    page.tracks.next = loaded.next;
                    let first_new = page.tracks.items.len();
                    let new_tracks = without_repeats(&page.tracks.items, loaded.items);
                    page.tracks.items.extend(new_tracks);
                    let tracks = app.artist.as_ref().map(|page| &page.tracks.items);
                    tracks.map_or_else(Task::none, |tracks| likes::check(app, &tracks[first_new..]))
                }
                Err(error) => app.fail(&error),
            }
        }
        Message::AlbumsLoaded(id, result) => {
            let Some(page) = app.artist.as_mut().filter(|page| page.id == id) else {
                return Task::none();
            };
            page.albums.is_loading = false;
            match result {
                Ok(loaded) => {
                    page.albums.next = loaded.next;
                    page.albums.items.extend(loaded.items);
                    Task::none()
                }
                Err(error) => app.fail(&error),
            }
        }
        Message::DetailsLoaded(id, result) => {
            let Some(page) = app.artist.as_mut().filter(|page| page.id == id) else {
                return Task::none();
            };
            match result {
                Ok(Some(details)) => {
                    page.artist.cover = details.cover;
                    Task::none()
                }
                // Без фото страница всё равно работает, поэтому молчим.
                Ok(None) | Err(_) => Task::none(),
            }
        }
    }
}

/// Один и тот же трек часто выходит и синглом, и в альбоме: показываем его один раз.
fn without_repeats(shown: &[Track], found: Vec<Track>) -> Vec<Track> {
    let key = |track: &Track| (track.name.to_lowercase(), track.artist_names());
    let mut seen: HashSet<_> = shown.iter().map(key).collect();
    found
        .into_iter()
        .filter(|track| seen.insert(key(track)))
        .collect()
}

impl State {
    pub fn view<'a>(&'a self, app: &'a App) -> Element<'a> {
        let tracks = &self.tracks.items;
        let rows = tracks.iter().enumerate().map(|(index, track)| {
            track_row(app.track_context(), index + 1, track, move || {
                let request = playlist::play_tracks(tracks, index);
                AppMessage::Player(player::Message::Play(request))
            })
        });
        let tracks_panel = (!tracks.is_empty()).then(|| list_panel(column(rows)));
        let content = column![
            self.header(app),
            title(tr("Треки", "Tracks")),
            tracks_panel,
            self.tracks.footer(
                tr("Треков не нашлось", "No tracks found"),
                Message::MoreTracks
            ),
            title(tr("Альбомы и синглы", "Albums and singles")),
            cards(app.covers(), &self.albums.items),
            self.albums.footer(
                tr("Альбомов и синглов нет", "No albums or singles"),
                Message::MoreAlbums
            ),
        ]
        .spacing(14)
        .width(Fill);
        page(container(content).padding(PAGE_PADDING))
    }

    fn header<'a>(&'a self, app: &'a App) -> Element<'a> {
        let play = player::page_button(app, &self.tracks.items, || PlayRequest::Context {
            uri: self.artist.uri.clone(),
            from: None,
        });
        let open_url = self.artist.url.clone().map(AppMessage::OpenUrl);
        row![
            cover(
                app.covers(),
                self.artist.cover.as_deref(),
                Shape::HeaderAvatar
            ),
            column![
                heading(self.artist.name.as_str(), 42),
                line(tr("Артист", "Artist"), 14, Tone::Muted),
                row![
                    play,
                    header_button(tr("Открыть в Spotify", "Open in Spotify"), open_url),
                ]
                .spacing(10)
                .align_y(Center),
            ]
            .spacing(8),
        ]
        .spacing(24)
        .align_y(Center)
        .into()
    }

    pub fn wanted_covers(&self, wanted: &mut HashSet<Key>) {
        let header = [(self.artist.cover.as_ref(), Shape::HeaderAvatar)];
        let tracks = self.tracks.items.iter();
        let albums = self.albums.items.iter();
        let covers = header
            .into_iter()
            .chain(tracks.map(|track| (track.cover.as_ref(), Shape::Row)))
            .chain(albums.map(|album| (album.cover.as_ref(), Shape::Card)));
        wanted.extend(covers.filter_map(|(url, shape)| {
            Some(Key {
                url: url?.clone(),
                shape,
            })
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(uri: &str, name: &str) -> Track {
        Track {
            uri: uri.to_owned(),
            name: name.to_owned(),
            artists: vec![ArtistLink {
                id: None,
                name: "A".to_owned(),
            }],
            cover: None,
            duration_ms: 0,
        }
    }

    #[test]
    fn same_song_from_single_and_album_is_shown_once() {
        let shown = [track("1", "Blood")];
        let found = vec![
            track("2", "blood"),
            track("3", "Other"),
            track("4", "Other"),
        ];
        let uris: Vec<String> = without_repeats(&shown, found)
            .into_iter()
            .map(|track| track.uri)
            .collect();
        assert_eq!(uris, ["3"]);
    }
}
