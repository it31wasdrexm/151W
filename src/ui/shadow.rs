//! Мягкая тень вокруг панели.
//!
//! Встроенная тень iced рисуется поверх соседей и считается заново по всей площади панели
//! на каждый кадр. Здесь углы — маленькие готовые картинки, а стороны — полоски градиента.
//! Под самой панелью тени нет, поэтому порядок рисования не важен.

use std::cell::RefCell;
use std::collections::HashMap;

use iced::advanced::image::{FilterMethod, Handle, Image, Renderer as _};
use iced::advanced::{Renderer as _, renderer};
use iced::{Color, Degrees, Gradient, Point, Radians, Rectangle, Renderer, Size, Vector, gradient};
use image::{Rgba, RgbaImage};

use super::rounded::{coverage, distance_to_edge};

/// Больше точек градиент iced не хранит.
const GRADIENT_STOPS: u8 = 8;

/// Как `box-shadow` в макете.
#[derive(Clone, Copy)]
pub struct Shadow {
    /// Насколько тень сдвинута вниз.
    pub offset: f32,
    pub blur: f32,
    pub alpha: f32,
}

/// От чего зависит картинка угла. Размеры панелей целые, поэтому `u32`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Key {
    radius: u32,
    /// Ширина и высота, но не больше, чем влияет на угол.
    size: (u32, u32),
    /// Сколько срезано слева и сверху краем окна.
    cut: (u32, u32),
    part: (Side, Part),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Side {
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Part {
    Top,
    Bottom,
    /// Панель низкая: край рисуется одной картинкой.
    Whole,
}

thread_local! {
    /// Панелей разной формы мало, поэтому картинки не забываем.
    static CORNERS: RefCell<HashMap<Key, Handle>> = RefCell::default();
}

impl Shadow {
    /// Прозрачность тени на расстоянии `distance` от её края. Дальше `blur` тени нет.
    fn at(&self, distance: f32) -> f32 {
        let slope = 1.7 / (self.blur / 2.0);
        let falloff = |distance: f32| 1.0 / (1.0 + (slope * distance).exp());
        let edge = falloff(self.blur);
        self.alpha * ((falloff(distance) - edge) / (1.0 - edge)).max(0.0)
    }

    /// У маленьких панелей размытая тень бледнее.
    fn faded(self, panel: Size) -> Self {
        let along = |length: f32| (length / self.blur * 0.85).tanh();
        Shadow {
            alpha: self.alpha * along(panel.width) * along(panel.height),
            ..self
        }
    }

    pub fn draw(self, renderer: &mut Renderer, panel: Rectangle, radius: f32) {
        let shadow = self.faded(panel.size());
        // Углы тени ниже углов панели на её сдвиг.
        let cap = radius + self.offset;
        let is_tall = panel.height >= cap + radius;
        let parts: &[Part] = if is_tall {
            shadow.draw_sides(renderer, panel, radius);
            &[Part::Top, Part::Bottom]
        } else {
            &[Part::Whole]
        };
        for &part in parts {
            for side in [Side::Left, Side::Right] {
                shadow.draw_corner(renderer, panel, radius, (side, part));
            }
        }
        shadow.draw_top_and_bottom(renderer, panel, radius);
    }

    /// Вся область с тенью.
    fn reach(&self, panel: Rectangle) -> Rectangle {
        (panel + Vector::new(0.0, self.offset)).expand(self.blur)
    }

    fn draw_corner(
        &self,
        renderer: &mut Renderer,
        panel: Rectangle,
        radius: f32,
        part: (Side, Part),
    ) {
        let full = self.corner_area(panel, radius, part);
        // Картинку, которая начинается за краем окна, tiny-skia растягивает на лишний пиксель.
        let cut = Vector::new((-full.x).max(0.0), (-full.y).max(0.0));
        let size = Size::new(full.width - cut.x, full.height - cut.y);
        if size.width < 1.0 || size.height < 1.0 {
            return;
        }
        let area = Rectangle::new(full.position() + cut, size);
        // Дальше этого размер панели на угол уже не влияет.
        let far = (self.blur * 4.0).max(radius * 2.0 + self.offset);
        let key = Key {
            radius: radius as u32,
            size: (panel.width.min(far) as u32, panel.height.min(far) as u32),
            cut: (cut.x as u32, cut.y as u32),
            part,
        };
        let handle = CORNERS.with_borrow_mut(|corners| {
            let picture = corners.entry(key);
            picture
                .or_insert_with(|| self.corner(panel, radius, area))
                .clone()
        });
        // Иначе iced забыл бы картинку после кадра, в котором она не перерисовалась.
        if renderer.measure_image(&handle).is_none() {
            return;
        }
        let image = Image {
            handle,
            filter_method: FilterMethod::Linear,
            rotation: Radians(0.0),
            border_radius: 0.0.into(),
            opacity: 1.0,
            snap: true,
        };
        renderer.draw_image(image, area, area);
    }

    fn corner_area(&self, panel: Rectangle, radius: f32, (side, part): (Side, Part)) -> Rectangle {
        let reach = self.reach(panel);
        let width = self.blur + radius;
        let x = match side {
            Side::Left => reach.x,
            Side::Right => reach.x + reach.width - width,
        };
        let (reach_bottom, panel_bottom) = (reach.y + reach.height, panel.y + panel.height);
        let (top, bottom) = match part {
            Part::Top => (reach.y, panel.y + radius + self.offset),
            Part::Bottom => (panel_bottom - radius, reach_bottom),
            Part::Whole => (reach.y, reach_bottom),
        };
        Rectangle::new(Point::new(x, top), Size::new(width, bottom - top))
    }

    fn corner(&self, panel: Rectangle, radius: f32, area: Rectangle) -> Handle {
        let shape = panel + Vector::new(0.0, self.offset);
        let picture = RgbaImage::from_fn(
            area.width.round() as u32,
            area.height.round() as u32,
            |x, y| {
                let point = area.position() + Vector::new(x as f32 + 0.5, y as f32 + 0.5);
                let outside = 1.0 - coverage(distance_to_edge(point, panel, radius));
                let alpha = self.at(distance_to_edge(point, shape, radius)) * outside;
                Rgba([0, 0, 0, (alpha * 255.0).round() as u8])
            },
        );
        Handle::from_rgba(picture.width(), picture.height(), picture.into_raw())
    }

    fn draw_sides(&self, renderer: &mut Renderer, panel: Rectangle, radius: f32) {
        let top = panel.y + radius + self.offset;
        let left = Rectangle {
            x: panel.x - self.blur,
            y: top,
            width: self.blur,
            height: panel.y + panel.height - radius - top,
        };
        let right = Rectangle {
            x: panel.x + panel.width,
            ..left
        };
        self.draw_strip(renderer, left, Degrees(270.0), 0.0);
        self.draw_strip(renderer, right, Degrees(90.0), 0.0);
    }

    fn draw_top_and_bottom(&self, renderer: &mut Renderer, panel: Rectangle, radius: f32) {
        let top = Rectangle {
            x: panel.x + radius,
            y: panel.y + self.offset - self.blur,
            width: panel.width - radius * 2.0,
            height: self.blur - self.offset,
        };
        let bottom = Rectangle {
            y: panel.y + panel.height,
            height: self.blur + self.offset,
            ..top
        };
        self.draw_strip(renderer, top, Degrees(0.0), self.offset);
        self.draw_strip(renderer, bottom, Degrees(180.0), -self.offset);
    }

    /// Полоска вдоль стороны: `angle` смотрит от панели, у панели расстояние `nearest`.
    fn draw_strip(&self, renderer: &mut Renderer, area: Rectangle, angle: Degrees, nearest: f32) {
        if area.width <= 0.0 || area.height <= 0.0 {
            return;
        }
        let last = f32::from(GRADIENT_STOPS - 1);
        let gradient = (0..GRADIENT_STOPS).fold(gradient::Linear::new(angle), |gradient, stop| {
            let place = f32::from(stop) / last;
            let alpha = self.at(nearest + (self.blur - nearest) * place);
            gradient.add_stop(place, Color::BLACK.scale_alpha(alpha))
        });
        let quad = renderer::Quad {
            bounds: area,
            ..renderer::Quad::default()
        };
        renderer.fill_quad(quad, Gradient::Linear(gradient));
    }
}
