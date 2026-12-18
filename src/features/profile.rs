//! Аватар справа сверху и его меню.

use iced::widget::{button, container, text};
use iced::{Center, Point, Size};

use crate::app::{App, Menu, Message, Route};
use crate::i18n::tr;
use crate::ui::covers::{Key, Shape};
use crate::ui::icons::{Icon, icon};
use crate::ui::popup::{self, Items};
use crate::ui::{Element, theme, widgets};

const AVATAR_PX: f32 = 32.0;
const MENU_WIDTH: f32 = 200.0;
const MENU_TOP: f32 = 54.0;

pub fn avatar(app: &App) -> Element<'_> {
    let user = &app.library.data.user;
    let picture: Element<'_> = match (&user.avatar, user.name.chars().next()) {
        (Some(url), _) => widgets::cover(app.covers(), Some(url), Shape::Profile),
        (None, Some(letter)) => text(letter.to_uppercase().to_string()).size(15).into(),
        (None, None) => icon(Icon::Person, 18).into(),
    };
    button(container(picture).center(AVATAR_PX))
        .padding(3)
        .style(theme::avatar)
        .on_press(Message::OpenMenu(Menu::Profile))
        .into()
}

pub fn wanted_cover(app: &App) -> Option<Key> {
    Some(Key {
        url: app.library.data.user.avatar.clone()?,
        shape: Shape::Profile,
    })
}

pub fn menu<'a>(window: Size) -> Element<'a> {
    let settings = Message::Open(Route::Settings);
    let items = Items::default()
        .add(Icon::Settings, tr("Настройки", "Settings"), settings)
        .add(
            Icon::Power,
            tr("Выключить 151W", "Quit 151W"),
            Message::Quit,
        );
    let corner = Point::new(window.width, MENU_TOP);
    popup::view(items, corner, MENU_WIDTH, window, Message::CloseMenu)
}

/// Чтобы поиск стоял ровно по центру, слева нужно столько же места, сколько занимает аватар.
pub const SIZE: f32 = AVATAR_PX + 6.0;

pub fn slot<'a>(content: Element<'a>) -> Element<'a> {
    container(content).width(SIZE).align_y(Center).into()
}
