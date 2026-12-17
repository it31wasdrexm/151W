//! Картинка обложки, которая занимает память, только пока видна на экране.
//!
//! Обычный `image` загружает картинку уже при раскладке, даже если она далеко за краем
//! страницы. Размер обложки известен заранее, поэтому здесь она нужна только при рисовании.

use iced::advanced::image::{FilterMethod, Handle, Image, Renderer as _};
use iced::advanced::widget::{Tree, Widget};
use iced::advanced::{Layout, layout, mouse, renderer};
use iced::{Length, Radians, Rectangle, Renderer, Size, Theme};

use super::Element;
use crate::app::Message;

struct CoverImage {
    handle: Handle,
    size: f32,
}

pub fn cover_image<'a>(handle: Handle, size: f32) -> Element<'a> {
    Element::new(CoverImage { handle, size })
}

impl Widget<Message, Theme, Renderer> for CoverImage {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(self.size), Length::Fixed(self.size))
    }

    fn layout(&mut self, _: &mut Tree, _: &Renderer, limits: &layout::Limits) -> layout::Node {
        layout::atomic(limits, self.size, self.size)
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        if !bounds.intersects(viewport) {
            return;
        }
        // Запрос размера отмечает картинку нужной. Иначе iced забыл бы её после кадра,
        // в котором перерисовался другой кусок окна.
        if renderer.measure_image(&self.handle).is_none() {
            return;
        }
        let image = Image {
            handle: self.handle.clone(),
            filter_method: FilterMethod::Linear,
            rotation: Radians(0.0),
            border_radius: 0.0.into(),
            opacity: 1.0,
            snap: true,
        };
        renderer.draw_image(image, bounds, bounds);
    }
}
