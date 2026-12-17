//! Страница артиста: альбомы и синглы.

use std::collections::HashSet;

use iced::widget::{column, row, scrollable};
use iced::{Center, Fill, Task};

use super::player;
use crate::app::{App, Message as AppMessage};
use crate::spotify::models::{Entry, Page};
use crate::spotify::{Error, PlayRequest};
use crate::ui::Element;
use crate::ui::covers::{Key, Shape};
use crate::ui::widgets::{accent_button, cards, cover, flat_button, hint, title};

#[derive(Clone)]
pub enum Message {
    More,
    Loaded(u64, Result<Page<Entry>, Error>),
}

pub struct State {
    id: u64,
    artist: Entry,
    albums: Vec<Entry>,
    next: Option<u32>,
    is_loading: bool,
}

pub fn open(app: &mut App, artist: Entry) -> Task<AppMessage> {
    app.artist = Some(State {
        id: app.next_id(),
        artist,
        albums: Vec::new(),
        next: Some(0),
        is_loading: false,
    });
    load_more(app)
}

fn load_more(app: &mut App) -> Task<AppMessage> {
    let (Some(client), Some(page)) = (app.client.clone(), &mut app.artist) else {
        return Task::none();
    };
    let Some(offset) = page.next.filter(|_| !page.is_loading) else {
        return Task::none();
    };
    page.is_loading = true;
    let (id, artist_id) = (page.id, page.artist.id.clone());
    Task::future(async move {
        let result = client.artist_albums(&artist_id, offset).await;
        AppMessage::Artist(Message::Loaded(id, result))
    })
}

pub fn update(app: &mut App, message: Message) -> Task<AppMessage> {
    match message {
        Message::More => load_more(app),
        Message::Loaded(id, result) => {
            let Some(page) = app.artist.as_mut().filter(|page| page.id == id) else {
                return Task::none();
            };
            page.is_loading = false;
            match result {
                Ok(loaded) => {
                    page.albums.extend(loaded.items);
                    page.next = loaded.next;
                    Task::none()
                }
                Err(error) => app.fail(&error),
            }
        }
    }
}

impl State {
    pub fn view<'a>(&'a self, app: &'a App) -> Element<'a> {
        let play = AppMessage::Player(player::Message::Play(PlayRequest::Context {
            uri: self.artist.uri.clone(),
            from: None,
        }));
        let open_url = self.artist.url.clone().map(AppMessage::OpenUrl);
        let header = row![
            cover(app.covers(), self.artist.cover.as_deref(), Shape::Avatar),
            column![
                title(self.artist.name.as_str()),
                row![
                    accent_button("Слушать", Some(play)),
                    flat_button("Открыть в Spotify", open_url),
                ]
                .spacing(8),
            ]
            .spacing(12),
        ]
        .spacing(20)
        .align_y(Center);

        let more = AppMessage::Artist(Message::More);
        let footer = if self.is_loading {
            hint("Загружаю…")
        } else if self.next.is_some() {
            flat_button("Ещё", Some(more))
        } else if self.albums.is_empty() {
            hint("Альбомов и синглов нет")
        } else {
            hint("")
        };
        let content = column![
            header,
            title("Альбомы и синглы"),
            cards(app.covers(), &self.albums),
            footer
        ]
        .spacing(16)
        .padding(20)
        .width(Fill);
        scrollable(content).width(Fill).height(Fill).into()
    }

    pub fn wanted_covers(&self, wanted: &mut HashSet<Key>) {
        wanted.extend(self.artist.cover.clone().map(|url| Key {
            url,
            shape: Shape::Avatar,
        }));
        let albums = self.albums.iter().filter_map(|album| album.cover.clone());
        wanted.extend(albums.map(|url| Key {
            url,
            shape: Shape::Card,
        }));
    }
}
