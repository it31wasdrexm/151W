//! Страница артиста: треки, альбомы и синглы.

use std::collections::HashSet;

use iced::widget::{column, container, row};
use iced::{Center, Fill, Task};

use super::{likes, player, playlist};
use crate::app::{App, Message as AppMessage};
use crate::spotify::models::{Entry, Page, Track};
use crate::spotify::{Error, PlayRequest};
use crate::ui::Element;
use crate::ui::covers::{Key, Shape};
use crate::ui::theme::Tone;
use crate::ui::track_row::track_row;
use crate::ui::widgets::{
    PAGE_PADDING, accent_button, cards, cover, flat_button, hint, line, page, title,
};

#[derive(Clone)]
pub enum Message {
    MoreTracks,
    MoreAlbums,
    TracksLoaded(u64, Result<Page<Track>, Error>),
    AlbumsLoaded(u64, Result<Page<Entry>, Error>),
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
            Some(hint("Загружаю…"))
        } else if self.next.is_some() {
            Some(flat_button("Ещё", Some(AppMessage::Artist(more))))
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

pub fn open(app: &mut App, artist: Entry) -> Task<AppMessage> {
    app.artist = Some(State {
        id: app.next_id(),
        artist,
        tracks: List::new(),
        albums: List::new(),
    });
    Task::batch([load_tracks(app), load_albums(app)])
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
                    let new_tracks = without_repeats(&page.tracks.items, loaded.items);
                    page.tracks.items.extend(new_tracks.iter().cloned());
                    likes::check(app, &new_tracks)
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
    }
}

/// Один и тот же трек часто выходит и синглом, и в альбоме: показываем его один раз.
fn without_repeats(shown: &[Track], found: Vec<Track>) -> Vec<Track> {
    let key = |track: &Track| (track.name.to_lowercase(), track.artists.clone());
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
        let content = column![
            self.header(app),
            title("Треки"),
            column(rows),
            self.tracks.footer("Треков не нашлось", Message::MoreTracks),
            title("Альбомы и синглы"),
            cards(app.covers(), &self.albums.items),
            self.albums
                .footer("Альбомов и синглов нет", Message::MoreAlbums),
        ]
        .spacing(14)
        .width(Fill);
        page(container(content).padding(PAGE_PADDING))
    }

    fn header<'a>(&'a self, app: &'a App) -> Element<'a> {
        let play = AppMessage::Player(player::Message::Play(PlayRequest::Context {
            uri: self.artist.uri.clone(),
            from: None,
        }));
        let open_url = self.artist.url.clone().map(AppMessage::OpenUrl);
        row![
            cover(app.covers(), self.artist.cover.as_deref(), Shape::Avatar),
            column![
                line("Артист", 13, Tone::Muted),
                line(self.artist.name.as_str(), 34, Tone::Text),
                row![
                    accent_button("Слушать", Some(play)),
                    flat_button("Открыть в Spotify", open_url),
                ]
                .spacing(8),
            ]
            .spacing(10),
        ]
        .spacing(22)
        .align_y(Center)
        .into()
    }

    pub fn wanted_covers(&self, wanted: &mut HashSet<Key>) {
        let header = [(self.artist.cover.as_ref(), Shape::Avatar)];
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
            artists: "A".to_owned(),
            cover: None,
            url: None,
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
