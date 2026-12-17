//! Главная: быстрый доступ, артисты из подписок и плейлисты.

use std::collections::HashSet;

use iced::Fill;
use iced::widget::{column, container, mouse_area, row, text};

use super::playlist::Source;
use crate::app::{App, Message, Route};
use crate::ui::covers::{Key, Shape};
use crate::ui::theme::Tone;
use crate::ui::widgets::{
    PAGE_PADDING, cards, cover, entry_shape, hint, likes_cover, page, tile, title,
};
use crate::ui::{Element, theme as style};

/// Полные списки есть в панели слева, здесь только начало.
const MAX_PINS: usize = 8;
const MAX_ARTISTS: usize = 10;
const MAX_PLAYLISTS: usize = 20;

fn first<T>(items: &[T], count: usize) -> &[T] {
    &items[..items.len().min(count)]
}

pub fn view(app: &App) -> Element<'_> {
    let library = &app.library.data;
    let mut content = column![quick_access(app)].spacing(14);
    for (name, entries) in [
        ("Артисты", first(&library.artists, MAX_ARTISTS)),
        ("Плейлисты", first(&library.playlists, MAX_PLAYLISTS)),
    ] {
        if !entries.is_empty() {
            content = content.push(title(name)).push(cards(app.covers(), entries));
        }
    }
    if library.artists.is_empty() && library.playlists.is_empty() {
        content = content.push(hint(if app.library.is_loading() {
            "Загружаю библиотеку…"
        } else {
            "Здесь появятся твои артисты и плейлисты."
        }));
    } else {
        let tip = text("Правый клик по карточке закрепляет её слева и наверху")
            .size(12)
            .style(style::text(Tone::Muted));
        content = content.push(tip);
    }
    page(container(content.width(Fill)).padding(PAGE_PADDING))
}

/// Плитки сверху: лайки и закреплённое.
fn quick_access(app: &App) -> Element<'_> {
    let liked = tile(
        likes_cover(Shape::Row.size() as f32, Shape::Row.radius()),
        "Лайкнутые треки",
        Route::Tracks(Source::Liked),
    );
    let pins = first(&app.pins, MAX_PINS).iter().map(|entry| {
        let picture = cover(app.covers(), entry.cover.as_deref(), Shape::Row);
        let tile = tile(picture, &entry.name, Route::for_entry(entry));
        mouse_area(tile)
            .on_right_press(Message::TogglePin(entry.clone()))
            .into()
    });
    row(std::iter::once(liked.into()).chain(pins))
        .spacing(10)
        .wrap()
        .vertical_spacing(10)
        .into()
}

pub fn wanted_covers(app: &App, wanted: &mut HashSet<Key>) {
    let library = &app.library.data;
    let cards = first(&library.artists, MAX_ARTISTS)
        .iter()
        .chain(first(&library.playlists, MAX_PLAYLISTS))
        .map(|entry| (entry, entry_shape(entry)));
    let pins = first(&app.pins, MAX_PINS)
        .iter()
        .map(|entry| (entry, Shape::Row));
    wanted.extend(cards.chain(pins).filter_map(|(entry, shape)| {
        Some(Key {
            url: entry.cover.clone()?,
            shape,
        })
    }));
}
