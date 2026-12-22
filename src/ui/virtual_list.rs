//! Длинный список, в котором существуют только видимые строки.

use std::ops::Range;

use iced::widget::{container, scrollable};
use iced::{Fill, Padding, Task};

use super::row_heights::RowHeights;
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
    pub fn visible_rows(&self, heights: &RowHeights) -> Range<usize> {
        let visible = heights.visible(self.offset, self.height);
        let count = heights.count();
        visible.start.saturating_sub(OVERSCAN)..(visible.end + OVERSCAN).min(count)
    }

    /// Больше строк одновременно не бывает. Зависит только от высоты окна.
    fn capacity(&self, heights: &RowHeights) -> usize {
        heights.capacity(self.height) + OVERSCAN * 2
    }
}

/// `bottom` — пустое место после последней строки.
pub fn view<'a>(
    id: &'static str,
    viewport: Viewport,
    heights: RowHeights,
    bottom: f32,
    on_scroll: fn(Viewport) -> Message,
    row: impl Fn(usize) -> Element<'a>,
) -> Element<'a> {
    let visible = viewport.visible_rows(&heights);
    let rows = Rows {
        first: visible.start,
        capacity: viewport.capacity(&heights),
        rows: visible.map(row).collect(),
        heights,
    };
    scrollable(container(rows).padding(Padding::ZERO.bottom(bottom)))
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
        let rows = |count| RowHeights::uniform(count, 50.0);
        assert_eq!(viewport.visible_rows(&rows(1000)), 19..31);
        assert_eq!(viewport.visible_rows(&rows(25)), 19..25);
        assert_eq!(viewport.visible_rows(&rows(3)), 2..3);
        assert_eq!(viewport.visible_rows(&rows(0)), 0..0);
    }

    #[test]
    fn visible_rows_always_fit_into_capacity() {
        let heights = RowHeights::with_headers(10_000, 54.0, 29.0, vec![0, 4, 40]);
        for step in 0..500 {
            let viewport = Viewport {
                offset: step as f32 * 7.3,
                height: 433.0,
            };
            let rows = viewport.visible_rows(&heights);
            assert!(rows.len() <= viewport.capacity(&heights));
        }
    }
}
