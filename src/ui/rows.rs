//! Видимые строки длинного списка.
//!
//! Обычная колонка помнит строки по месту на экране: сдвинул список на одну строку —
//! и текст во всех строках раскладывается заново. Здесь строка номер `n` всегда живёт
//! в ячейке `n % capacity`, поэтому при прокрутке считаются только новые строки.

use iced::advanced::widget::{Operation, Tree, Widget};
use iced::advanced::{Clipboard, Layout, Shell, layout, mouse, overlay, renderer};
use iced::{Event, Fill, Length, Point, Rectangle, Renderer, Size, Theme, Vector};

use super::Element;
use crate::app::Message;

pub struct Rows<'a> {
    pub rows: Vec<Element<'a>>,
    /// Номер первой строки из `rows`.
    pub first: usize,
    /// Сколько строк во всём списке.
    pub count: usize,
    /// Сколько строк помещается на экран. Не меньше, чем `rows.len()`.
    pub capacity: usize,
    pub row_height: f32,
}

impl<'a> Rows<'a> {
    fn cell(&self, index: usize) -> usize {
        (self.first + index) % self.capacity
    }
}

impl Widget<Message, Theme, Renderer> for Rows<'_> {
    fn children(&self) -> Vec<Tree> {
        let mut cells: Vec<Tree> = (0..self.capacity).map(|_| Tree::empty()).collect();
        for (index, row) in self.rows.iter().enumerate() {
            cells[self.cell(index)] = Tree::new(row);
        }
        cells
    }

    fn diff(&self, tree: &mut Tree) {
        if tree.children.len() != self.capacity {
            tree.children = self.children();
            return;
        }
        for (index, row) in self.rows.iter().enumerate() {
            tree.children[self.cell(index)].diff(row);
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(Fill, Length::Fixed(self.count as f32 * self.row_height))
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let width = limits.max().width;
        let row_limits = layout::Limits::new(Size::ZERO, Size::new(width, self.row_height));
        let (first, capacity, height) = (self.first, self.capacity, self.row_height);
        let rows = self.rows.iter_mut().zip(first..).map(|(row, number)| {
            let cell = &mut tree.children[number % capacity];
            row.as_widget_mut()
                .layout(cell, renderer, &row_limits)
                .move_to(Point::new(0.0, number as f32 * height))
        });
        let nodes = rows.collect();
        layout::Node::with_children(Size::new(width, self.count as f32 * height), nodes)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        for (index, (row, layout)) in self.rows.iter().zip(layout.children()).enumerate() {
            if layout.bounds().intersects(viewport) {
                let cell = &tree.children[self.cell(index)];
                row.as_widget()
                    .draw(cell, renderer, theme, style, layout, cursor, viewport);
            }
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let (first, capacity) = (self.first, self.capacity);
        let rows = self.rows.iter_mut().zip(first..).zip(layout.children());
        for ((row, number), layout) in rows {
            let cell = &mut tree.children[number % capacity];
            row.as_widget_mut()
                .operate(cell, layout, renderer, operation);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let (first, capacity) = (self.first, self.capacity);
        let rows = self.rows.iter_mut().zip(first..).zip(layout.children());
        for ((row, number), layout) in rows {
            let cell = &mut tree.children[number % capacity];
            row.as_widget_mut().update(
                cell, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.rows
            .iter()
            .zip(layout.children())
            .enumerate()
            .find(|(_, (_, layout))| cursor.is_over(layout.bounds()))
            .map_or(mouse::Interaction::None, |(index, (row, layout))| {
                let cell = &tree.children[self.cell(index)];
                row.as_widget()
                    .mouse_interaction(cell, layout, cursor, viewport, renderer)
            })
    }

    /// Строки списков ничего не показывают поверх окна: меню рисует приложение.
    fn overlay<'b>(
        &'b mut self,
        _tree: &'b mut Tree,
        _layout: Layout<'b>,
        _renderer: &Renderer,
        _viewport: &Rectangle,
        _translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        None
    }
}

impl<'a> From<Rows<'a>> for Element<'a> {
    fn from(rows: Rows<'a>) -> Self {
        Element::new(rows)
    }
}
