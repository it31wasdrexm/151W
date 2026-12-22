//! Меню трека: в очередь, в плейлист, убрать из плейлиста, лайк, открыть в Spotify.

use iced::widget::{button, column, scrollable};
use iced::{Fill, Point, Size, Task};

use super::{player, playlist};
use crate::app::{App, Menu, Message as AppMessage};
use crate::i18n::{format_tr, tr};
use crate::soloist::Command;
use crate::spotify::Error;
use crate::spotify::models::{Entry, Track};
use crate::ui::Element;
use crate::ui::icons::Icon;
use crate::ui::popup::{self, ITEM_HEIGHT, Items};
use crate::ui::theme::{self, Tone};
use crate::ui::widgets::line;

const WIDTH: f32 = 250.0;
const MAX_PLAYLISTS_HEIGHT: f32 = 300.0;

#[derive(Clone)]
pub enum Message {
    Open(Track, Point),
    ShowPage(Page),
    AddToQueue(Track),
    AddToPlaylist(Entry, Track),
    RemoveFromPlaylist(Entry, Track),
    Added(Entry, Track, Result<(), Error>),
    Removed(Entry, Track, Result<(), Error>),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Actions,
    Playlists,
}

#[derive(Clone)]
pub struct State {
    track: Track,
    anchor: Point,
    page: Page,
}

pub fn update(app: &mut App, message: Message) -> Task<AppMessage> {
    match message {
        Message::Open(track, anchor) => {
            let page = Page::Actions;
            app.open_menu(Menu::Track(State {
                track,
                anchor,
                page,
            }))
        }
        Message::ShowPage(page) => {
            if let Some(Menu::Track(menu)) = &mut app.menu {
                menu.page = page;
            }
            Task::none()
        }
        Message::AddToQueue(track) => {
            app.menu = None;
            let command = Command::AddToQueue { uri: track.uri };
            match player::send(app, command) {
                Ok(()) => app.notify(format_tr!("В очереди: {}", "Queued: {}", track.name)),
                Err(problem) => app.notify(problem),
            }
        }
        Message::AddToPlaylist(playlist, track) => {
            app.menu = None;
            let Some(client) = app.client.clone() else {
                return Task::none();
            };
            Task::future(async move {
                let result = client.add_to_playlist(&playlist.id, &track.uri).await;
                AppMessage::Menu(Message::Added(playlist, track, result))
            })
        }
        Message::RemoveFromPlaylist(playlist, track) => {
            app.menu = None;
            let Some(client) = app.client.clone() else {
                return Task::none();
            };
            Task::future(async move {
                let result = client.remove_from_playlist(&playlist.id, &track.uri).await;
                AppMessage::Menu(Message::Removed(playlist, track, result))
            })
        }
        Message::Added(playlist, track, Ok(())) => {
            let text = format_tr!(
                "«{}» добавлен в «{}»",
                "\"{}\" was added to \"{}\"",
                track.name,
                playlist.name
            );
            playlist::track_added(app, &playlist, track);
            app.notify(text)
        }
        Message::Removed(playlist, track, Ok(())) => {
            playlist::track_removed(app, &playlist, &track);
            app.notify(format_tr!(
                "«{}» убран из «{}»",
                "\"{}\" was removed from \"{}\"",
                track.name,
                playlist.name
            ))
        }
        Message::Added(_, _, Err(error)) | Message::Removed(_, _, Err(error)) => app.fail(&error),
    }
}

pub fn view<'a>(app: &'a App, menu: &'a State, window: Size) -> Element<'a> {
    let items = match menu.page {
        Page::Actions => actions(app, &menu.track),
        Page::Playlists => playlists(app, &menu.track),
    };
    popup::view(
        items,
        menu.anchor,
        WIDTH,
        window,
        app.backdrop(),
        AppMessage::CloseMenu,
    )
}

fn actions<'a>(app: &'a App, track: &'a Track) -> Items<'a> {
    let mut items = Items::default();
    if track.is_catalog_track() {
        let is_liked = app.likes.is_liked(&track.uri);
        let (icon, label) = if is_liked {
            (
                Icon::Heart,
                tr("Убрать из любимых треков", "Remove from Liked Songs"),
            )
        } else {
            (
                Icon::HeartOutline,
                tr("Добавить в любимые треки", "Add to Liked Songs"),
            )
        };
        items = items
            .add(
                Icon::Queue,
                tr("Добавить в очередь", "Add to queue"),
                AppMessage::Menu(Message::AddToQueue(track.clone())),
            )
            .add_submenu(
                Icon::Plus,
                tr("Добавить в плейлист", "Add to playlist"),
                AppMessage::Menu(Message::ShowPage(Page::Playlists)),
            )
            .add(icon, label, AppMessage::SetLiked(track.clone(), !is_liked));
    }
    if let Some(playlist) = playlist::open_editable(app) {
        let remove = Message::RemoveFromPlaylist(playlist.clone(), track.clone());
        items = items.add(
            Icon::Remove,
            tr("Убрать из плейлиста", "Remove from playlist"),
            AppMessage::Menu(remove),
        );
    }
    match track.url() {
        Some(url) => items.add_divider().add(
            Icon::Open,
            tr("Открыть в Spotify", "Open in Spotify"),
            AppMessage::OpenUrl(url),
        ),
        None => items,
    }
}

fn playlists<'a>(app: &'a App, track: &'a Track) -> Items<'a> {
    let library = &app.library.data;
    let editable: Vec<Element<'a>> = library
        .playlists
        .iter()
        .filter(|playlist| playlist.is_editable_by(&library.user.id))
        .map(|playlist| playlist_item(playlist, track))
        .collect();
    let back = AppMessage::Menu(Message::ShowPage(Page::Actions));
    let items = Items::default()
        .add(Icon::Back, tr("Назад", "Back"), back)
        .add_divider();
    if editable.is_empty() {
        return items.add_hint(tr(
            "Своих плейлистов нет",
            "You have no playlists of your own",
        ));
    }
    let height = (editable.len() as f32 * ITEM_HEIGHT).min(MAX_PLAYLISTS_HEIGHT);
    let list = scrollable(column(editable))
        .direction(theme::scrollbar(None))
        .style(theme::scroll)
        .width(Fill)
        .height(height);
    items.add_element(list, height)
}

fn playlist_item<'a>(playlist: &'a Entry, track: &'a Track) -> Element<'a> {
    button(line(playlist.name.as_str(), 14, Tone::Text))
        .width(Fill)
        .height(popup::ITEM_HEIGHT)
        .padding([9, 12])
        .style(theme::item(false))
        .on_press_with(move || {
            AppMessage::Menu(Message::AddToPlaylist(playlist.clone(), track.clone()))
        })
        .into()
}
