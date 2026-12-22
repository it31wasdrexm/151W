//! Размытый снимок окна: его видно сквозь меню и настройки.
//!
//! Снимок делается один раз, когда панель открывают, и не пересчитывается, пока она открыта.

use std::sync::atomic::{AtomicU64, Ordering};

use iced::widget::image::Handle;
use iced::window::Screenshot;
use iced::{Color, Point, Rectangle, Size};
use image::imageops::{self, FilterType};
use image::{Rgba, RgbaImage};

use super::rounded::{coverage, distance_to_edge};
use super::theme::GlassColors;

/// Во столько раз уменьшаем снимок: размытой картинке мелкие детали не нужны.
const SHRINK: u32 = 4;
/// Размытие в точках экрана, как `blur(22px)` в макете.
const BLUR: f32 = 22.0;
const SATURATION: f32 = 2.0;

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Clone)]
pub struct Backdrop {
    id: u64,
    /// Всё окно, уменьшенное и размытое.
    pixels: RgbaImage,
    scale_factor: f32,
}

/// Готовая картинка одной панели.
pub struct Pane {
    backdrop_id: u64,
    bounds: Rectangle,
    handle: Handle,
}

impl Pane {
    pub fn is_for(&self, backdrop: &Backdrop, bounds: Rectangle) -> bool {
        self.backdrop_id == backdrop.id && self.bounds == bounds
    }

    pub fn handle(&self) -> &Handle {
        &self.handle
    }
}

impl Backdrop {
    /// Долгая работа: вызывать вне потока окна.
    pub fn new(screenshot: &Screenshot) -> Option<Self> {
        let size = screenshot.size;
        let picture = RgbaImage::from_raw(size.width, size.height, screenshot.rgba.to_vec())?;
        let width = (size.width / SHRINK).max(1);
        let height = (size.height / SHRINK).max(1);
        let small = imageops::resize(&picture, width, height, FilterType::Triangle);
        drop(picture);
        let sigma = BLUR * screenshot.scale_factor / SHRINK as f32;
        let mut pixels = imageops::fast_blur(&small, sigma);
        pixels.pixels_mut().for_each(saturate);
        Some(Backdrop {
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            pixels,
            scale_factor: screenshot.scale_factor,
        })
    }

    /// Кусок под панелью `bounds` вместе с заливкой, рамкой и скруглёнными углами.
    pub fn pane(
        &self,
        bounds: Rectangle,
        radius: f32,
        dim: f32,
        tint: Color,
        colors: &GlassColors,
    ) -> Pane {
        let scale = self.scale_factor;
        let width = (bounds.width * scale).round().max(1.0);
        let height = (bounds.height * scale).round().max(1.0);
        let shape = Rectangle::with_size(Size::new(width, height));
        let (left, top) = (bounds.x * scale, bounds.y * scale);
        let (bright, faint) = colors.shine.unwrap_or((colors.border, colors.border));
        let picture = RgbaImage::from_fn(width as u32, height as u32, |x, y| {
            let point = Point::new(x as f32 + 0.5, y as f32 + 0.5);
            // Глубина от края панели в точках: по ней понятно, где рамка и блик.
            let distance = distance_to_edge(point, shape, radius * scale);
            let depth = -distance;
            let color = if depth < scale {
                colors.border
            } else if depth < scale * 2.0 {
                mix(bright, faint, (point.x + point.y) / (width + height))
            } else {
                let under = mix(self.at(left + point.x, top + point.y), Color::BLACK, dim);
                mix(under, Color { a: 1.0, ..tint }, tint.a)
            };
            let [r, g, b, _] = color.into_rgba8();
            Rgba([r, g, b, (coverage(distance) * 255.0) as u8])
        });
        Pane {
            backdrop_id: self.id,
            bounds,
            handle: Handle::from_rgba(picture.width(), picture.height(), picture.into_raw()),
        }
    }

    /// Цвет размытого окна в точке экрана, с плавным переходом между соседними пикселями.
    fn at(&self, x: f32, y: f32) -> Color {
        let (width, height) = self.pixels.dimensions();
        let place = |value: f32, length: u32| {
            let value = (value / SHRINK as f32 - 0.5).clamp(0.0, (length - 1) as f32);
            let first = value as u32;
            (first, (first + 1).min(length - 1), value.fract())
        };
        let (x0, x1, dx) = place(x, width);
        let (y0, y1, dy) = place(y, height);
        let pixel = |x, y| {
            let [r, g, b, _] = self.pixels.get_pixel(x, y).0;
            Color::from_rgb8(r, g, b)
        };
        let top = mix(pixel(x0, y0), pixel(x1, y0), dx);
        let bottom = mix(pixel(x0, y1), pixel(x1, y1), dx);
        mix(top, bottom, dy)
    }
}

fn saturate(pixel: &mut Rgba<u8>) {
    let [r, g, b, _] = pixel.0.map(f32::from);
    let gray = 0.213 * r + 0.715 * g + 0.072 * b;
    for channel in &mut pixel.0[..3] {
        let value = gray + (f32::from(*channel) - gray) * SATURATION;
        *channel = value.clamp(0.0, 255.0) as u8;
    }
}

pub fn mix(from: Color, to: Color, amount: f32) -> Color {
    let channel = |from: f32, to: f32| from + (to - from) * amount;
    Color::from_rgb(
        channel(from.r, to.r),
        channel(from.g, to.g),
        channel(from.b, to.b),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saturation_keeps_gray() {
        let mut pixel = Rgba([90, 90, 90, 255]);
        saturate(&mut pixel);
        assert!(pixel.0[..3].iter().all(|channel| channel.abs_diff(90) <= 1));
    }
}
