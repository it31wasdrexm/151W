//! Главная: артисты из подписок, последние лайки и плейлисты.

use std::collections::HashSet;

use iced::Fill;
use iced::widget::{column, scrollable};

use super::{player, playlist};
use crate::app::{App, Message, Route};
use crate::ui::covers::{Key, Shape};
use crate::ui::widgets::{cards, entry_shape, flat_button, hint, title, track_row};
use crate::ui::{Element, theme};

/// Полные списки есть в панели слева, здесь только начало.
const MAX_ARTISTS: usize = 10;
const MAX_LIKED: usize = 5;
const MAX_PLAYLISTS: usize = 20;

fn first<T>(items: &[T], count: usize) -> &[T] {
    &items[..items.len().min(count)]
}

pub fn view(app: &App) -> Element<'_> {
    let library = &app.library.data;
    let is_empty =
        library.artists.is_empty() && library.liked.is_empty() && library.playlists.is_empty();
    if is_empty {
        let message = if app.library.is_loading() {
            "Загружаю библиотеку…"
        } else {
            "Здесь появятся твои артисты, лайки и плейлисты."
        };
        return iced::widget::center(hint(message)).into();
    }

    let liked = first(&library.liked, MAX_LIKED)
        .iter()
        .enumerate()
        .map(|(index, track)| {
            track_row(app.track_context(), track, move || {
                let request = playlist::play_tracks(&library.liked, index);
                Message::Player(player::Message::Play(request))
            })
        });
    let open_liked = Message::Open(Route::Tracks(playlist::Source::Liked));
    let content = column![
        title("Артисты"),
        cards(app.covers(), first(&library.artists, MAX_ARTISTS)),
        title("Лайкнутые треки"),
        column(liked),
        flat_button("Все лайки", Some(open_liked)),
        title("Плейлисты"),
        cards(app.covers(), first(&library.playlists, MAX_PLAYLISTS)),
        iced::widget::text("Правый клик по карточке закрепляет её слева")
            .size(12)
            .color(theme::MUTED),
    ]
    .spacing(12)
    .padding(20)
    .width(Fill);
    scrollable(content).width(Fill).height(Fill).into()
}

pub fn wanted_covers(app: &App, wanted: &mut HashSet<Key>) {
    let library = &app.library.data;
    let entries = first(&library.artists, MAX_ARTISTS)
        .iter()
        .chain(first(&library.playlists, MAX_PLAYLISTS));
    wanted.extend(entries.filter_map(|entry| {
        Some(Key {
            url: entry.cover.clone()?,
            shape: entry_shape(entry),
        })
    }));
    let liked = first(&library.liked, MAX_LIKED).iter();
    wanted.extend(liked.filter_map(|track| {
        Some(Key {
            url: track.cover.clone()?,
            shape: Shape::Row,
        })
    }));
}
