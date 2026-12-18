//! Левая панель: главная, любимые треки, закреплённое, плейлисты и артисты.

use std::collections::HashSet;

use iced::widget::{button, column, container, row, space};
use iced::{Bottom, Center, Fill, Task};

use super::entry_menu;
use super::playlist::{self, Source};
use crate::app::{App, Message as AppMessage, Route};
use crate::i18n::tr;
use crate::spotify::models::{Entry, Kind};
use crate::ui::covers::{Covers, Key, Shape};
use crate::ui::icons::{Icon, toned};
use crate::ui::theme::Tone;
use crate::ui::virtual_list::{self, Viewport};
use crate::ui::widgets::{cover, line, subtitle};
use crate::ui::{Element, theme};

const WIDTH: f32 = 260.0;
const NAV_HEIGHT: f32 = 42.0;
/// Строка с обложкой. Заголовки той же высоты: так над ними остаётся место.
const ROW_HEIGHT: f32 = 54.0;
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
        ROW_HEIGHT,
        rows.len(),
        |viewport| AppMessage::Sidebar(Message::Scrolled(viewport)),
        |index| row_view(app.covers(), &rows[index], current),
    );
    let nav = column![
        nav_link(Icon::Home, tr("Главная", "Home"), Route::Home, &app.route),
        nav_link(
            Icon::Heart,
            playlist::liked_name(),
            Route::Tracks(Source::Liked),
            &app.route
        ),
    ]
    .spacing(2);
    let panel = container(column![nav, divider(), list].spacing(8))
        .padding([12, 10])
        .width(WIDTH)
        .height(Fill);
    row![panel, vertical_divider()].into()
}

pub fn wanted_covers(app: &App, wanted: &mut HashSet<Key>) {
    let rows = rows(app);
    let visible = app.sidebar.viewport.visible_rows(ROW_HEIGHT, rows.len());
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
        Kind::Artist => Shape::RowAvatar,
        Kind::Album | Kind::Playlist => Shape::Row,
    }
}

fn row_view<'a>(covers: &Covers, row: &Row<'a>, current: Option<&str>) -> Element<'a> {
    match row {
        Row::Header(name) => container(line(*name, 13, Tone::Muted))
            .padding([8, 10])
            .height(ROW_HEIGHT)
            .align_y(Bottom)
            .into(),
        Row::Entry(entry) => {
            let entry: &'a Entry = entry;
            let is_current = current == Some(entry.uri.as_str());
            let tone = if is_current { Tone::Accent } else { Tone::Text };
            let names = column![
                line(entry.name.as_str(), 14, tone),
                line(subtitle(entry), 12, Tone::Muted),
            ]
            .spacing(2);
            let content = row![cover(covers, entry.cover.as_deref(), shape(entry)), names]
                .spacing(12)
                .align_y(Center);
            let link = button(content)
                .width(Fill)
                .height(ROW_HEIGHT)
                .padding([7, 8])
                .style(theme::flat(is_current))
                .on_press_with(|| AppMessage::Open(Route::for_entry(entry)));
            entry_menu::on_right_click(link, entry)
        }
    }
}

fn nav_link<'a>(icon: Icon, name: &'a str, route: Route, current: &Route) -> Element<'a> {
    let is_current = *current == route;
    let tone = if is_current { Tone::Text } else { Tone::Muted };
    let content = row![toned(icon, 20, tone), line(name, 15, tone)]
        .spacing(14)
        .align_y(Center);
    button(content)
        .width(Fill)
        .height(NAV_HEIGHT)
        .padding([0, 12])
        .style(theme::flat(is_current))
        .on_press(AppMessage::Open(route))
        .into()
}

fn divider<'a>() -> Element<'a> {
    container(space())
        .width(Fill)
        .height(1)
        .style(theme::divider)
        .into()
}

fn vertical_divider<'a>() -> Element<'a> {
    container(space())
        .width(1)
        .height(Fill)
        .style(theme::divider)
        .into()
}
