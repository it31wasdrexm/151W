//! Аватар справа сверху и его меню.

use iced::widget::{button, container, text};
use iced::{Center, Point, Size};

use super::settings::Tab;
use crate::app::{App, Menu, Message};
use crate::i18n::tr;
use crate::ui::backdrop::Backdrop;
use crate::ui::covers::{Key, Shape};
use crate::ui::icons::{Icon, icon};
use crate::ui::popup::{self, Items};
use crate::ui::widgets::PAGE_PADDING;
use crate::ui::{Element, theme, widgets};

const AVATAR_PX: f32 = 42.0;
const RING: f32 = 2.0;
const MENU_WIDTH: f32 = 206.0;
const MENU_TOP: f32 = 62.0;

pub fn avatar(app: &App) -> Element<'_> {
    let user = &app.library.data.user;
    let picture: Element<'_> = match (&user.avatar, user.name.chars().next()) {
        (Some(url), _) => widgets::cover(app.covers(), Some(url), Shape::Profile),
        (None, Some(letter)) => text(letter.to_uppercase().to_string()).size(15).into(),
        (None, None) => icon(Icon::Person, 18).into(),
    };
    let ring = container(container(picture).center(AVATAR_PX))
        .padding(RING)
        .style(theme::avatar_ring);
    button(ring)
        .padding(0)
        .style(theme::flat(false, SIZE / 2.0))
        .on_press(Message::OpenMenu(Menu::Profile))
        .into()
}

pub fn wanted_cover(app: &App) -> Option<Key> {
    Some(Key {
        url: app.library.data.user.avatar.clone()?,
        shape: Shape::Profile,
    })
}

pub fn menu<'a>(window: Size, backdrop: Option<&'a Backdrop>) -> Element<'a> {
    let settings = Message::OpenSettings(Tab::General);
    let items = Items::default()
        .add(Icon::Settings, tr("Настройки", "Settings"), settings)
        .add(
            Icon::Power,
            tr("Выключить 151W", "Quit 151W"),
            Message::Quit,
        );
    let corner = Point::new(window.width - PAGE_PADDING.right - MENU_WIDTH, MENU_TOP);
    popup::view(
        items,
        corner,
        MENU_WIDTH,
        window,
        backdrop,
        Message::CloseMenu,
    )
}

/// Чтобы поиск стоял ровно по центру, слева нужно столько же места, сколько занимает аватар.
pub const SIZE: f32 = AVATAR_PX + RING * 2.0;

pub fn slot<'a>(content: Element<'a>) -> Element<'a> {
    container(content).width(SIZE).align_y(Center).into()
}
