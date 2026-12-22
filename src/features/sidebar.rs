//! Левая панель: главная, любимые треки, закреплённое, плейлисты и артисты.

use std::collections::HashSet;

use iced::widget::{button, column, container, row};
use iced::{Bottom, Center, Fill, Task};

use super::entry_menu;
use super::playlist::{self, Source};
use crate::app::{App, Message as AppMessage, Route};
use crate::i18n::tr;
use crate::spotify::models::{Entry, Kind};
use crate::ui::covers::{Covers, Key, Shape};
use crate::ui::glass::glass;
use crate::ui::icons::{Icon, toned};
use crate::ui::row_heights::RowHeights;
use crate::ui::theme::Tone;
use crate::ui::virtual_list::{self, Viewport};
use crate::ui::widgets::{cover, line, subtitle};
use crate::ui::{Element, theme};

pub const WIDTH: f32 = 220.0;
const PADDING: f32 = 12.0;
const RADIUS: f32 = 28.0;
const GAP: f32 = 3.0;
const NAV_HEIGHT: f32 = 30.0;
const LINK_HEIGHT: f32 = 46.0;
const HEADER_HEIGHT: f32 = 30.0;
const LIST_ID: &str = "sidebar";

#[derive(Clone)]
pub enum Message {
    Scrolled(Viewport),
}

#[derive(Default)]
pub struct State {
    viewport: Viewport,
}

enum Row<'a> {
    Header(&'static str),
    Entry(&'a Entry),
}

pub fn update(app: &mut App, message: Message) -> Task<AppMessage> {
    let Message::Scrolled(viewport) = message;
    app.sidebar.viewport = viewport;
    Task::none()
}

/// Записи без закреплённых: те показываются только в своём разделе.
pub fn unpinned<'a>(app: &'a App, entries: &'a [Entry]) -> impl Iterator<Item = &'a Entry> + 'a {
    entries
        .iter()
        .filter(|entry| !entry_menu::is_pinned(app, entry))
}

pub fn view(app: &App) -> Element<'_> {
    let rows = rows(app);
    let current = current_uri(&app.route);
    let list = virtual_list::view(
        LIST_ID,
        app.sidebar.viewport,
        heights(&rows),
        |viewport| AppMessage::Sidebar(Message::Scrolled(viewport)),
        |index| row_view(app.covers(), &rows[index], current),
    );
    let nav = column![
        nav_link(Icon::Home, tr("Главная", "Home"), Route::Home, &app.route),
        nav_link(
            Icon::HeartOutline,
            playlist::liked_name(),
            Route::Tracks(Source::Liked),
            &app.route
        ),
    ]
    .spacing(GAP);
    let panel = container(column![nav, list].spacing(GAP))
        .padding(PADDING)
        .width(WIDTH)
        .height(Fill);
    glass(panel, RADIUS).into()
}

pub fn wanted_covers(app: &App, wanted: &mut HashSet<Key>) {
    let rows = rows(app);
    let visible = app.sidebar.viewport.visible_rows(&heights(&rows));
    wanted.extend(rows[visible].iter().filter_map(|row| match row {
        Row::Entry(entry) => Some(Key {
            url: entry.cover.clone()?,
            shape: shape(entry),
        }),
        Row::Header(_) => None,
    }));
}

fn rows(app: &App) -> Vec<Row<'_>> {
    let library = &app.library.data;
    let mut rows = Vec::new();
    if !app.pins.is_empty() {
        rows.push(Row::Header(tr("Закреплённое", "Pinned")));
        rows.extend(app.pins.iter().map(Row::Entry));
    }
    for (name, entries) in [
        (tr("Плейлисты", "Playlists"), &library.playlists),
        (tr("Артисты", "Artists"), &library.artists),
    ] {
        let mut entries = unpinned(app, entries).peekable();
        if entries.peek().is_some() {
            rows.push(Row::Header(name));
            rows.extend(entries.map(Row::Entry));
        }
    }
    rows
}

fn heights(rows: &[Row<'_>]) -> RowHeights {
    let headers = rows.iter().enumerate();
    let headers = headers.filter_map(|(index, row)| match row {
        Row::Header(_) => Some(index),
        Row::Entry(_) => None,
    });
    RowHeights::with_headers(
        rows.len(),
        LINK_HEIGHT + GAP,
        HEADER_HEIGHT,
        headers.collect(),
    )
}

/// Что открыто сейчас: так строку не нужно сравнивать с маршрутом целиком.
fn current_uri(route: &Route) -> Option<&str> {
    match route {
        Route::Tracks(Source::Playlist(entry) | Source::Album(entry)) | Route::Artist(entry) => {
            Some(&entry.uri)
        }
        _ => None,
    }
}

fn shape(entry: &Entry) -> Shape {
    match entry.kind {
        Kind::Artist => Shape::SideAvatar,
        Kind::Album | Kind::Playlist => Shape::Side,
    }
}

fn row_view<'a>(covers: &Covers, row: &Row<'a>, current: Option<&str>) -> Element<'a> {
    match row {
        Row::Header(name) => container(line(*name, 12, Tone::Muted))
            .padding([5, 10])
            .height(HEADER_HEIGHT)
            .align_y(Bottom)
            .into(),
        Row::Entry(entry) => {
            let entry: &'a Entry = entry;
            let is_current = current == Some(entry.uri.as_str());
            let names = column![
                line(entry.name.as_str(), 14, Tone::Text),
                line(subtitle(entry), 12, Tone::Muted),
            ]
            .spacing(1);
            let content = row![cover(covers, entry.cover.as_deref(), shape(entry)), names]
                .spacing(12)
                .align_y(Center);
            let link = button(content)
                .width(Fill)
                .height(LINK_HEIGHT)
                .padding([6, 10])
                .style(theme::item(is_current))
                .on_press_with(|| AppMessage::Open(Route::for_entry(entry)));
            entry_menu::on_right_click(link, entry)
        }
    }
}

fn nav_link<'a>(icon: Icon, name: &'a str, route: Route, current: &Route) -> Element<'a> {
    let is_current = *current == route;
    let content = row![toned(icon, 18, Tone::Text), line(name, 14, Tone::Text)]
        .spacing(12)
        .height(Fill)
        .align_y(Center);
    button(content)
        .width(Fill)
        .height(NAV_HEIGHT)
        .padding([0, 10])
        .style(theme::item(is_current))
        .on_press(AppMessage::Open(route))
        .into()
}
