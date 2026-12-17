//! Место в начале строки: обычно номер трека, а под мышью — значок «играть».
//!
//! Готовый `hover` из iced рисует второй слой на всю строку, а каждый слой замедляет
//! прокрутку. Здесь рисуется что-то одно, без слоёв.

use iced::advanced::widget::{Tree, Widget};
use iced::advanced::{Layout, layout, mouse, renderer};
use iced::{Length, Rectangle, Renderer, Size, Theme};

use super::Element;
use crate::app::Message;

struct HoverCell<'a> {
    /// Обычный вид и вид под мышью.
    views: [Element<'a>; 2],
    size: Size,
}

/// Мышь ловится на всей ширине строки, а не только на самой ячейке.
pub fn hover_cell<'a>(
    normal: impl Into<Element<'a>>,
    hovered: impl Into<Element<'a>>,
    size: Size,
) -> Element<'a> {
    Element::new(HoverCell {
        views: [normal.into(), hovered.into()],
        size,
    })
}

impl Widget<Message, Theme, Renderer> for HoverCell<'_> {
    fn children(&self) -> Vec<Tree> {
        self.views.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.views);
    }

    fn size(&self) -> Size<Length> {
        Size::new(
            Length::Fixed(self.size.width),
            Length::Fixed(self.size.height),
        )
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        let limits = layout::Limits::new(Size::ZERO, self.size);
        let views = self.views.iter_mut().zip(&mut tree.children);
        let nodes = views
            .map(|(view, tree)| view.as_widget_mut().layout(tree, renderer, &limits))
            .collect();
        layout::Node::with_children(self.size, nodes)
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
        let bounds = layout.bounds();
        let row = Rectangle {
            x: viewport.x,
            width: viewport.width,
            ..bounds
        };
        let is_hovered = row
            .intersection(viewport)
            .is_some_and(|visible| cursor.is_over(visible));
        let index = usize::from(is_hovered);
        let view = self.views[index].as_widget();
        if let Some(layout) = layout.children().nth(index) {
            view.draw(
                &tree.children[index],
                renderer,
                theme,
                style,
                layout,
                cursor,
                viewport,
            );
        }
    }
}
