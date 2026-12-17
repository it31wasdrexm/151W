//! Длинный список, в котором существуют только видимые строки.

use std::ops::Range;

use iced::widget::scrollable;
use iced::{Fill, Task};

use super::rows::Rows;
use super::{Element, theme};
use crate::app::Message;

/// Запас строк сверху и снизу. Больше не нужно: список обновляется раньше, чем рисуется.
const OVERSCAN: usize = 1;
/// Высота до первого события прокрутки: оно приходит сразу после показа списка.
const INITIAL_HEIGHT: f32 = 900.0;
/// Отступ до полосы прокрутки: без него она закрывает кнопки справа.
const SCROLLBAR_GAP: f32 = 4.0;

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

    /// Больше строк одновременно не бывает. Зависит только от высоты окна.
    fn capacity(&self, row_height: f32) -> usize {
        (self.height / row_height).ceil() as usize + 1 + OVERSCAN * 2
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
    let rows = Rows {
        first: visible.start,
        capacity: viewport.capacity(row_height),
        rows: visible.map(row).collect(),
        count,
        row_height,
    };
    scrollable(rows)
        .id(id)
        .direction(theme::scrollbar(Some(SCROLLBAR_GAP)))
        .style(theme::scroll)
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
        assert_eq!(viewport.visible_rows(50.0, 1000), 19..31);
        assert_eq!(viewport.visible_rows(50.0, 25), 19..25);
        assert_eq!(viewport.visible_rows(50.0, 3), 3..3);
        assert_eq!(viewport.visible_rows(50.0, 0), 0..0);
    }

    #[test]
    fn visible_rows_always_fit_into_capacity() {
        for step in 0..500 {
            let viewport = Viewport {
                offset: step as f32 * 7.3,
                height: 433.0,
            };
            let rows = viewport.visible_rows(54.0, 10_000);
            assert!(rows.len() <= viewport.capacity(54.0));
        }
    }
}
