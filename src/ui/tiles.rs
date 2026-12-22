//! Большая заливка из плиток.
//!
//! Когда на экране меняется маленький кусок, tiny-skia заново закрашивает целиком каждую
//! фигуру, которая его задевает, причём медленным способом. Из плиток он берёт только
//! задетые: прокрутка на большом экране становится в разы быстрее.

use iced::advanced::widget::{Tree, Widget};
use iced::advanced::{Layout, Renderer as _, layout, mouse, renderer};
use iced::{Color, Fill, Length, Rectangle, Renderer, Size, Theme};

use super::Element;
use crate::app::Message;

const TILE: Size = Size::new(64.0, 64.0);
/// Непрозрачные плитки чуть заходят друг на друга, чтобы при дробном масштабе экрана
/// между ними не было щелей.
const OVERLAP: f32 = 1.0;

pub fn fill(renderer: &mut Renderer, area: Rectangle, color: Color) {
    if color.a == 0.0 {
        return;
    }
    let overlap = if color.a == 1.0 { OVERLAP } else { 0.0 };
    let (right, bottom) = (area.x + area.width, area.y + area.height);
    let mut y = area.y;
    while y < bottom {
        let mut x = area.x;
        while x < right {
            let bounds = Rectangle {
                x,
                y,
                width: (TILE.width + overlap).min(right - x),
                height: (TILE.height + overlap).min(bottom - y),
            };
            let quad = renderer::Quad {
                bounds,
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, color);
            x += TILE.width;
        }
        y += TILE.height;
    }
}

struct Tiles {
    color: fn(&Theme) -> Color,
}

/// Закрашивает всё доступное место.
pub fn tiles<'a>(color: fn(&Theme) -> Color) -> Element<'a> {
    Element::new(Tiles { color })
}

impl Widget<Message, Theme, Renderer> for Tiles {
    fn size(&self) -> Size<Length> {
        Size::new(Fill, Fill)
    }

    fn layout(&mut self, _: &mut Tree, _: &Renderer, limits: &layout::Limits) -> layout::Node {
        layout::atomic(limits, Fill, Fill)
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        fill(renderer, layout.bounds(), (self.color)(theme));
    }
}
