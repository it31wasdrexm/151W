//! Главная: быстрый доступ, артисты из подписок и плейлисты.

use std::collections::HashSet;

use iced::Fill;
use iced::widget::{column, container, row, text};

use super::playlist::{self, Source};
use super::{entry_menu, sidebar};
use crate::app::{App, Route};
use crate::i18n::tr;
use crate::spotify::models::{Entry, Kind};
use crate::ui::covers::{Key, Shape};
use crate::ui::theme::Tone;
use crate::ui::widgets::{
    PAGE_PADDING, cards, cover, entry_shape, hint, likes_picture, page, tile, title,
};
use crate::ui::{Element, theme as style};

/// Полные списки есть в панели слева, здесь только начало.
const MAX_PINS: usize = 8;
const MAX_ARTISTS: usize = 10;
const MAX_PLAYLISTS: usize = 20;

fn pins(app: &App) -> &[Entry] {
    &app.pins[..app.pins.len().min(MAX_PINS)]
}

/// Закреплённое уже есть в плитках сверху, в разделах ниже его не повторяем.
fn sections(app: &App) -> [(&'static str, Vec<&Entry>); 2] {
    let library = &app.library.data;
    [
        (
            tr("Артисты", "Artists"),
            sidebar::unpinned(app, &library.artists)
                .take(MAX_ARTISTS)
                .collect(),
        ),
        (
            tr("Плейлисты", "Playlists"),
            sidebar::unpinned(app, &library.playlists)
                .take(MAX_PLAYLISTS)
                .collect(),
        ),
    ]
}

pub fn view(app: &App) -> Element<'_> {
    let library = &app.library.data;
    let mut content = column![quick_access(app)].spacing(16);
    for (name, entries) in sections(app) {
        if !entries.is_empty() {
            content = content.push(title(name)).push(cards(app.covers(), entries));
        }
    }
    if library.artists.is_empty() && library.playlists.is_empty() {
        content = content.push(hint(if app.library.is_loading() {
            tr("Загружаю библиотеку…", "Loading your library…")
        } else {
            tr(
                "Здесь появятся твои артисты и плейлисты.",
                "Your artists and playlists will appear here.",
            )
        }));
    } else {
        let tip = text(tr(
            "Правый клик по карточке открывает меню: там можно закрепить её наверху",
            "Right-click a card to open its menu: there you can pin it to the top",
        ))
        .size(12)
        .style(style::text(Tone::Muted));
        content = content.push(tip);
    }
    page(container(content.width(Fill)).padding(PAGE_PADDING))
}

fn tile_shape(entry: &Entry) -> Shape {
    match entry.kind {
        Kind::Artist => Shape::TileAvatar,
        Kind::Album | Kind::Playlist => Shape::Tile,
    }
}

/// Плитки сверху: любимые треки и закреплённое.
fn quick_access(app: &App) -> Element<'_> {
    let liked = tile(
        likes_picture(Shape::Tile),
        playlist::liked_name(),
        Route::Tracks(Source::Liked),
    );
    let pins = pins(app).iter().map(|entry| {
        let picture = cover(app.covers(), entry.cover.as_deref(), tile_shape(entry));
        let tile = tile(picture, &entry.name, Route::for_entry(entry));
        entry_menu::on_right_click(tile, entry)
    });
    row(std::iter::once(liked).chain(pins))
        .spacing(12)
        .wrap()
        .vertical_spacing(12)
        .into()
}

pub fn wanted_covers(app: &App, wanted: &mut HashSet<Key>) {
    let [(_, artists), (_, playlists)] = sections(app);
    let cards = artists
        .into_iter()
        .chain(playlists)
        .map(|entry| (entry, entry_shape(entry)));
    let pins = pins(app).iter().map(|entry| (entry, tile_shape(entry)));
    wanted.extend(cards.chain(pins).filter_map(|(entry, shape)| {
        Some(Key {
            url: entry.cover.clone()?,
            shape,
        })
    }));
}
