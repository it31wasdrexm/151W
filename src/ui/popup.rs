//! Всплывающее меню поверх окна.

use iced::widget::{button, column, container, mouse_area, opaque, pin, row, space, text};
use iced::{Center, Fill, Point, Size};

use super::backdrop::Backdrop;
use super::glass::glass;
use super::icons::{Icon, toned};
use super::theme::{self, Tone};
use super::{Element, widgets};
use crate::app::Message;

pub const ITEM_HEIGHT: f32 = 38.0;
const PADDING: f32 = 8.0;
const RADIUS: f32 = 24.0;
const WINDOW_MARGIN: f32 = 8.0;
const DIVIDER_HEIGHT: f32 = 9.0;

/// Пункты меню вместе с высотой: она нужна, чтобы меню не вышло за край окна.
#[derive(Default)]
pub struct Items<'a> {
    items: Vec<Element<'a>>,
    height: f32,
}

impl<'a> Items<'a> {
    pub fn add(self, icon: Icon, label: &'a str, message: Message) -> Self {
        let content = row![toned(icon, 17, Tone::Text), text(label).size(14)];
        self.add_button(content.spacing(12), message)
    }

    /// Пункт, который открывает следующую страницу меню.
    pub fn add_submenu(self, icon: Icon, label: &'a str, message: Message) -> Self {
        let content = row![
            toned(icon, 17, Tone::Text),
            text(label).size(14),
            space::horizontal(),
            toned(Icon::Forward, 13, Tone::Muted),
        ];
        self.add_button(content.spacing(12), message)
    }

    fn add_button(self, content: iced::widget::Row<'a, Message>, message: Message) -> Self {
        let item = button(content.align_y(Center).height(Fill))
            .width(Fill)
            .height(ITEM_HEIGHT)
            .padding([0, 12])
            .style(theme::item(false))
            .on_press(message);
        self.add_element(item, ITEM_HEIGHT)
    }

    pub fn add_divider(self) -> Self {
        let line = container(space()).width(Fill).height(1);
        let divider = container(line.style(theme::divider)).padding([4, 12]);
        self.add_element(divider, DIVIDER_HEIGHT)
    }

    pub fn add_hint(self, hint: &'a str) -> Self {
        let hint = container(widgets::hint(hint)).padding([10, 12]);
        self.add_element(hint, ITEM_HEIGHT)
    }

    pub fn add_element(mut self, element: impl Into<Element<'a>>, height: f32) -> Self {
        self.items.push(element.into());
        self.height += height;
        self
    }
}

/// Меню у точки `anchor`. Нажатие мимо меню закрывает его.
pub fn view<'a>(
    items: Items<'a>,
    anchor: Point,
    width: f32,
    window: Size,
    backdrop: Option<&'a Backdrop>,
    on_close: Message,
) -> Element<'a> {
    let height = items.height + PADDING * 2.0;
    let place = |wanted: f32, length: f32, available: f32| {
        wanted
            .min(available - length - WINDOW_MARGIN)
            .max(WINDOW_MARGIN)
    };
    let menu = container(column(items.items)).padding(PADDING).width(width);
    let menu = glass(menu, RADIUS).over(backdrop);
    let placed = pin(opaque(menu))
        .x(place(anchor.x, width, window.width))
        .y(place(anchor.y, height, window.height));
    let backdrop = mouse_area(container(placed).width(Fill).height(Fill))
        .on_press(on_close.clone())
        .on_right_press(on_close);
    opaque(backdrop)
}
