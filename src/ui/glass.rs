//! Стеклянная панель: тень, заливка, рамка и блики вокруг содержимого.
//!
//! Программный рендер iced не умеет размывать то, что под панелью. На однотонном фоне
//! это и не нужно, а под меню и настройками лежит готовая размытая картинка (`backdrop`).

use std::cell::RefCell;

use iced::advanced::image::{FilterMethod, Image, Renderer as _};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{
    Clipboard, Layout, Renderer as _, Shell, Widget, layout, mouse, overlay, renderer,
};
use iced::{
    Border, Color, Event, Length, Point, Radians, Rectangle, Renderer, Size, Theme, Vector,
};

use super::Element;
use super::backdrop::{Backdrop, Pane, mix};
use super::rounded::corners;
use super::theme::{self, GlassColors};
use super::tiles;
use crate::app::Message;

/// Рамка и блик внутри неё.
const RIM: f32 = 2.0;

pub struct Glass<'a> {
    content: Element<'a>,
    radius: f32,
    backdrop: Option<&'a Backdrop>,
    /// Окно под панелью затемнено (`theme::dim`), на снимке этого ещё нет.
    is_dimmed: bool,
    is_only_hovered: bool,
}

pub fn glass<'a>(content: impl Into<Element<'a>>, radius: f32) -> Glass<'a> {
    Glass {
        content: content.into(),
        radius,
        backdrop: None,
        is_dimmed: false,
        is_only_hovered: false,
    }
}

impl<'a> Glass<'a> {
    /// Панель поверх содержимого окна: под ней видно размытое окно.
    pub fn over(mut self, backdrop: Option<&'a Backdrop>) -> Self {
        self.backdrop = backdrop;
        self
    }

    pub fn dimmed(mut self) -> Self {
        self.is_dimmed = true;
        self
    }

    /// Стекло появляется только под мышью.
    pub fn only_hovered(mut self) -> Self {
        self.is_only_hovered = true;
        self
    }
}

fn quad(bounds: Rectangle, border: Border) -> renderer::Quad {
    renderer::Quad {
        bounds,
        border,
        ..renderer::Quad::default()
    }
}

/// На дробных координатах между кусками панели появляются щели.
fn whole_pixels(bounds: Rectangle) -> Rectangle {
    let (left, top) = (bounds.x.round(), bounds.y.round());
    let right = (bounds.x + bounds.width).round();
    let bottom = (bounds.y + bounds.height).round();
    Rectangle::new(Point::new(left, top), Size::new(right - left, bottom - top))
}

/// Обводка из четырёх сторон и четырёх углов. Одну большую фигуру tiny-skia закрашивал бы
/// целиком на каждый кадр прокрутки, даже если внутри она прозрачная.
/// Порядок цветов — как в CSS: верх, право, низ, лево. Лишние дуги закроет заливка.
fn draw_ring(renderer: &mut Renderer, bounds: Rectangle, radius: f32, sides: [Color; 4]) {
    let [top, right, bottom, left] = sides;
    let arcs = [
        mix(left, top, 0.5),
        mix(top, right, 0.5),
        mix(right, bottom, 0.5),
        mix(bottom, left, 0.5),
    ];
    for (corner, color) in corners(bounds, radius).into_iter().zip(arcs) {
        let border = Border {
            color,
            width: 1.0,
            radius: radius.into(),
        };
        renderer.fill_quad(quad(corner, border), Color::TRANSPARENT);
    }
    let across = Rectangle {
        x: bounds.x + radius,
        width: bounds.width - radius * 2.0,
        height: 1.0,
        ..bounds
    };
    let along = Rectangle {
        y: bounds.y + radius,
        width: 1.0,
        height: bounds.height - radius * 2.0,
        ..bounds
    };
    let (far_x, far_y) = (bounds.width - 1.0, bounds.height - 1.0);
    tiles::fill(renderer, across, top);
    tiles::fill(renderer, along + Vector::new(far_x, 0.0), right);
    tiles::fill(renderer, across + Vector::new(0.0, far_y), bottom);
    tiles::fill(renderer, along, left);
}

fn fill_rounded(renderer: &mut Renderer, bounds: Rectangle, radius: f32, color: Color) {
    let round = Border {
        radius: radius.into(),
        ..Border::default()
    };
    for corner in corners(bounds, radius) {
        renderer.fill_quad(quad(corner, round), color);
    }
    let band = |y: f32| Rectangle {
        x: bounds.x + radius,
        y,
        width: bounds.width - radius * 2.0,
        height: radius,
    };
    let middle = Rectangle {
        y: bounds.y + radius,
        height: bounds.height - radius * 2.0,
        ..bounds
    };
    tiles::fill(renderer, band(bounds.y), color);
    tiles::fill(renderer, middle, color);
    tiles::fill(renderer, band(bounds.y + bounds.height - radius), color);
}

fn draw_panel(renderer: &mut Renderer, bounds: Rectangle, radius: f32, colors: &GlassColors) {
    let radius = radius.min(bounds.width / 2.0).min(bounds.height / 2.0);
    draw_ring(renderer, bounds, radius, [colors.border; 4]);
    let rim = match colors.shine {
        Some((bright, dim)) => {
            let sides = [bright, dim, dim, bright];
            draw_ring(renderer, bounds.shrink(1.0), radius - 1.0, sides);
            RIM
        }
        None => 1.0,
    };
    fill_rounded(renderer, bounds.shrink(rim), radius - rim, colors.fill);
}

#[derive(Default)]
struct State {
    /// Готовая картинка панели: считается один раз, пока панель не изменилась.
    pane: RefCell<Option<Pane>>,
}

impl Widget<Message, Theme, Renderer> for Glass<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let content = self.content.as_widget_mut();
        let node = content.layout(&mut tree.children[0], renderer, limits);
        layout::Node::with_children(node.size(), vec![node])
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
        let bounds = whole_pixels(layout.bounds());
        let Some(content_layout) = layout.children().next() else {
            return;
        };
        let draw_content = |renderer: &mut Renderer| {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                content_layout,
                cursor,
                viewport,
            );
        };
        if self.is_only_hovered && !cursor.is_over(bounds) {
            draw_content(renderer);
            return;
        }

        let colors = theme::glass_colors(theme);
        if let Some(shadow) = &colors.shadow {
            shadow.draw(renderer, bounds, self.radius);
        }
        let Some(backdrop) = self.backdrop else {
            let draw_all = |renderer: &mut Renderer| {
                draw_panel(renderer, bounds, self.radius, &colors);
                draw_content(renderer);
            };
            // Свой слой закрывает тени соседних панелей: углы теней — картинки,
            // а картинки рисуются поверх заливок того же слоя.
            if colors.shadow.is_some() {
                renderer.with_layer(bounds, draw_all);
            } else {
                draw_all(renderer);
            }
            return;
        };

        let state = tree.state.downcast_ref::<State>();
        let mut pane = state.pane.borrow_mut();
        if !pane
            .as_ref()
            .is_some_and(|pane| pane.is_for(backdrop, bounds))
        {
            let tint = theme::glass_tint(theme);
            let dim = if self.is_dimmed {
                theme::dim(theme).a
            } else {
                0.0
            };
            *pane = Some(backdrop.pane(bounds, self.radius, dim, tint, &colors));
        }
        if let Some(pane) = pane.as_ref() {
            let image = Image {
                handle: pane.handle().clone(),
                filter_method: FilterMethod::Linear,
                rotation: Radians(0.0),
                border_radius: 0.0.into(),
                opacity: 1.0,
                snap: true,
            };
            renderer.draw_image(image, bounds, bounds);
        }
        // Картинки рисуются после заливок того же слоя, поэтому содержимому нужен свой слой.
        renderer.with_layer(bounds, draw_content);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(layout) = layout.children().next() {
            let content = self.content.as_widget_mut();
            content.operate(&mut tree.children[0], layout, renderer, operation);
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
        if let Some(layout) = layout.children().next() {
            let tree = &mut tree.children[0];
            self.content.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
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
        layout
            .children()
            .next()
            .map_or(mouse::Interaction::None, |layout| {
                let content = self.content.as_widget();
                content.mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
            })
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let layout = layout.children().next()?;
        let content = self.content.as_widget_mut();
        content.overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a> From<Glass<'a>> for Element<'a> {
    fn from(glass: Glass<'a>) -> Self {
        Element::new(glass)
    }
}
