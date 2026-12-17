//! Левая панель: закреплённое, лайки, плейлисты и артисты.

use iced::widget::{button, column, container, mouse_area, row, text};
use iced::{Center, Fill, Task};

use super::playlist::Source;
use crate::app::{App, Message as AppMessage, Route};
use crate::spotify::models::Entry;
use crate::ui::icons::{Icon, toned};
use crate::ui::theme::Tone;
use crate::ui::virtual_list::{self, Viewport};
use crate::ui::widgets::line;
use crate::ui::{Element, theme};

const WIDTH: f32 = 200.0;
const ROW_HEIGHT: f32 = 34.0;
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

pub fn view(app: &App) -> Element<'_> {
    let rows = rows(app);
    let list = virtual_list::view(
        LIST_ID,
        app.sidebar.viewport,
        ROW_HEIGHT,
        rows.len(),
        |viewport| AppMessage::Sidebar(Message::Scrolled(viewport)),
        |index| row_view(&rows[index], &app.route),
    );
    let top = column![
        link(Some(Icon::Home), "Главная", Route::Home, &app.route),
        link(
            Some(Icon::Heart),
            "Лайки",
            Route::Tracks(Source::Liked),
            &app.route
        ),
    ];
    container(column![top, list].spacing(6))
        .padding(10)
        .width(WIDTH)
        .height(Fill)
        .into()
}

fn rows(app: &App) -> Vec<Row<'_>> {
    let library = &app.library.data;
    let mut rows = Vec::new();
    if !app.pins.is_empty() {
        rows.push(Row::Header("Закреплённое"));
        rows.extend(app.pins.iter().map(Row::Entry));
    }
    for (name, entries) in [
        ("Плейлисты", &library.playlists),
        ("Артисты", &library.artists),
    ] {
        if !entries.is_empty() {
            rows.push(Row::Header(name));
            rows.extend(entries.iter().map(Row::Entry));
        }
    }
    rows
}

fn row_view<'a>(row: &Row<'a>, current: &Route) -> Element<'a> {
    match row {
        Row::Header(name) => container(text(*name).size(12).style(theme::text(Tone::Muted)))
            .padding([11, 8])
            .height(ROW_HEIGHT)
            .into(),
        Row::Entry(entry) => {
            let route = Route::for_entry(entry);
            mouse_area(link(None, &entry.name, route, current))
                .on_right_press(AppMessage::TogglePin((*entry).clone()))
                .into()
        }
    }
}

fn link<'a>(icon: Option<Icon>, name: &'a str, route: Route, current: &Route) -> Element<'a> {
    let is_current = *current == route;
    let tone = if is_current { Tone::Text } else { Tone::Muted };
    let icon = icon.map(|icon| toned(icon, 18, tone));
    button(row![icon, line(name, 14, tone)].spacing(12).align_y(Center))
        .width(Fill)
        .height(ROW_HEIGHT)
        .padding([7, 8])
        .style(theme::flat(is_current))
        .on_press(AppMessage::Open(route))
        .into()
}
