//! Меню трека: в очередь, в плейлист, убрать из плейлиста, открыть в Spotify.

use iced::widget::{button, center, column, container, mouse_area, opaque, row, scrollable};
use iced::{Fill, Task};

use super::{player, playlist};
use crate::app::{App, Message as AppMessage};
use crate::soloist::Command;
use crate::spotify::Error;
use crate::spotify::models::{Entry, Track};
use crate::ui::widgets::{flat_button, hint, line};
use crate::ui::{Element, theme};

const WIDTH: f32 = 380.0;
const MAX_HEIGHT: f32 = 460.0;

#[derive(Clone)]
pub enum Message {
    Open(Track),
    Close,
    AddToQueue(Track),
    AddToPlaylist(Entry, Track),
    RemoveFromPlaylist(Entry, Track),
    Added(Entry, Track, Result<(), Error>),
    Removed(Entry, Track, Result<(), Error>),
}

pub fn update(app: &mut App, message: Message) -> Task<AppMessage> {
    match message {
        Message::Open(track) => {
            app.menu = Some(track);
            Task::none()
        }
        Message::Close => {
            app.menu = None;
            Task::none()
        }
        Message::AddToQueue(track) => {
            app.menu = None;
            let command = Command::AddToQueue { uri: track.uri };
            match player::send(app, command) {
                Ok(()) => app.notify(format!("В очереди: {}", track.name)),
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
            let text = format!("«{}» добавлен в «{}»", track.name, playlist.name);
            playlist::track_added(app, &playlist, track);
            app.notify(text)
        }
        Message::Removed(playlist, track, Ok(())) => {
            playlist::track_removed(app, &playlist, &track);
            app.notify(format!("«{}» убран из «{}»", track.name, playlist.name))
        }
        Message::Added(_, _, Err(error)) | Message::Removed(_, _, Err(error)) => app.fail(&error),
    }
}

pub fn view<'a>(app: &'a App, track: &'a Track) -> Element<'a> {
    let menu = |message| AppMessage::Menu(message);
    let mut actions = column![].spacing(6);
    if track.is_catalog_track() {
        let queue = menu(Message::AddToQueue(track.clone()));
        actions = actions.push(flat_button("Добавить в очередь", Some(queue)));
    }
    if let Some(playlist) = playlist::open_editable(app) {
        let remove = menu(Message::RemoveFromPlaylist(playlist.clone(), track.clone()));
        actions = actions.push(flat_button("Убрать из этого плейлиста", Some(remove)));
    }
    if let Some(url) = &track.url {
        let open = AppMessage::OpenUrl(url.clone());
        actions = actions.push(flat_button("Открыть в Spotify", Some(open)));
    }

    let content = column![
        row![
            column![
                line(track.name.as_str(), 16, theme::TEXT),
                line(track.artists.as_str(), 12, theme::MUTED),
            ],
            flat_button("×", Some(menu(Message::Close))),
        ],
        actions,
        playlists(app, track),
    ]
    .spacing(14);
    let dialog = container(content)
        .padding(18)
        .width(WIDTH)
        .max_height(MAX_HEIGHT)
        .style(theme::dialog);
    let backdrop = container(center(opaque(dialog)))
        .width(Fill)
        .height(Fill)
        .style(theme::backdrop);
    opaque(mouse_area(backdrop).on_press(menu(Message::Close)))
}

fn playlists<'a>(app: &'a App, track: &'a Track) -> Element<'a> {
    if !track.is_catalog_track() {
        return hint("Этот файл нельзя добавить в плейлист");
    }
    let library = &app.library.data;
    let editable = library
        .playlists
        .iter()
        .filter(|playlist| playlist.is_editable_by(&library.user_id))
        .map(|playlist| {
            button(line(playlist.name.as_str(), 14, theme::TEXT))
                .width(Fill)
                .padding([6, 8])
                .style(theme::flat(false))
                .on_press_with(move || {
                    AppMessage::Menu(Message::AddToPlaylist(playlist.clone(), track.clone()))
                })
                .into()
        });
    column![hint("Добавить в плейлист:"), scrollable(column(editable))]
        .spacing(6)
        .into()
}
