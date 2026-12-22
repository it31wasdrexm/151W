//! Меню плейлиста, альбома или артиста по правому клику: закрепить, открыть в Spotify.

use iced::widget::{column, container};
use iced::{Point, Size};

use crate::app::{App, Menu, Message, Route};
use crate::i18n::tr;
use crate::spotify::models::Entry;
use crate::ui::Element;
use crate::ui::icons::Icon;
use crate::ui::menu_area::menu_area;
use crate::ui::popup::{self, Items};
use crate::ui::theme::Tone;
use crate::ui::widgets::{line, subtitle};

const WIDTH: f32 = 240.0;
const TITLE_HEIGHT: f32 = 46.0;

#[derive(Clone)]
pub struct State {
    entry: Entry,
    anchor: Point,
}

/// Правый клик по `content` открывает меню этой записи.
pub fn on_right_click<'a>(content: impl Into<Element<'a>>, entry: &'a Entry) -> Element<'a> {
    menu_area(content, iced::mouse::Button::Right, move |anchor| {
        Message::OpenMenu(Menu::Entry(State {
            entry: entry.clone(),
            anchor,
        }))
    })
}

pub fn is_pinned(app: &App, entry: &Entry) -> bool {
    app.pins.iter().any(|pin| pin.uri == entry.uri)
}

pub fn view<'a>(app: &'a App, menu: &'a State, window: Size) -> Element<'a> {
    let entry = &menu.entry;
    let (pin_label, pin_icon) = if is_pinned(app, entry) {
        (tr("Открепить", "Unpin"), Icon::Remove)
    } else {
        (tr("Закрепить", "Pin"), Icon::Pin)
    };
    let heading = column![
        line(entry.name.as_str(), 14, Tone::Text),
        line(subtitle(entry), 12, Tone::Muted),
    ]
    .spacing(2);
    let mut items = Items::default()
        .add_element(container(heading).padding([5, 12]), TITLE_HEIGHT)
        .add_divider()
        .add(
            Icon::Forward,
            tr("Открыть", "Open"),
            Message::Open(Route::for_entry(entry)),
        )
        .add(pin_icon, pin_label, Message::TogglePin(entry.clone()));
    if let Some(url) = &entry.url {
        items = items.add_divider().add(
            Icon::Open,
            tr("Открыть в Spotify", "Open in Spotify"),
            Message::OpenUrl(url.clone()),
        );
    }
    popup::view(
        items,
        menu.anchor,
        WIDTH,
        window,
        app.backdrop(),
        Message::CloseMenu,
    )
}
