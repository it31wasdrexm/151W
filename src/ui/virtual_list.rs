//! Длинный список, в котором существуют только видимые строки.

use std::ops::Range;

use iced::widget::{column, scrollable, space};
use iced::{Fill, Task};

use super::Element;
use crate::app::Message;

/// Запас строк сверху и снизу, чтобы при прокрутке не мелькали пустые места.
const OVERSCAN: usize = 4;
/// Высота до первого события прокрутки: оно приходит сразу после показа списка.
const INITIAL_HEIGHT: f32 = 900.0;
/// Отступ до полосы прокрутки: без него она закрывает кнопки справа.
const SCROLLBAR_GAP: f32 = 6.0;

/// Какая часть списка сейчас на экране.
#[derive(Clone, Copy)]
pub struct Viewport {
    offset: f32,
    height: f32,
}

impl Default for Viewport {
    fn default() -> Self {
        Viewport {
            offset: 0.0,
            height: INITIAL_HEIGHT,
        }
    }
}

impl From<scrollable::Viewport> for Viewport {
    fn from(viewport: scrollable::Viewport) -> Self {
        Viewport {
            offset: viewport.absolute_offset().y,
            height: viewport.bounds().height,
        }
    }
}

impl Viewport {
    pub fn visible_rows(&self, row_height: f32, count: usize) -> Range<usize> {
        let first = (self.offset / row_height).floor() as usize;
        let last = ((self.offset + self.height) / row_height).ceil() as usize;
        let end = (last + OVERSCAN).min(count);
        first.saturating_sub(OVERSCAN).min(end)..end
    }
}

pub fn view<'a>(
    id: &'static str,
    viewport: Viewport,
    row_height: f32,
    count: usize,
    on_scroll: fn(Viewport) -> Message,
    row: impl Fn(usize) -> Element<'a>,
) -> Element<'a> {
    let visible = viewport.visible_rows(row_height, count);
    let above = visible.start as f32 * row_height;
    let below = (count - visible.end) as f32 * row_height;
    let rows = column(visible.map(row));
    scrollable(column![space().height(above), rows, space().height(below)])
        .id(id)
        .spacing(SCROLLBAR_GAP)
        .on_scroll(move |viewport| on_scroll(viewport.into()))
        .width(Fill)
        .height(Fill)
        .into()
}

/// Новая страница должна открываться с начала, а не с прокрутки прошлой.
pub fn scroll_to_top(id: &'static str) -> Task<Message> {
    iced::widget::operation::scroll_to(id, scrollable::AbsoluteOffset { x: 0.0, y: 0.0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_only_rows_on_screen() {
        let viewport = Viewport {
            offset: 1000.0,
            height: 500.0,
        };
        assert_eq!(viewport.visible_rows(50.0, 1000), 16..34);
        assert_eq!(viewport.visible_rows(50.0, 25), 16..25);
        assert_eq!(viewport.visible_rows(50.0, 3), 3..3);
        assert_eq!(viewport.visible_rows(50.0, 0), 0..0);
    }
}
