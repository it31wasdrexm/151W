//! Геометрия скруглённого прямоугольника.

use iced::{Point, Rectangle, Size};

/// Расстояние от точки до края: внутри отрицательное.
pub fn distance_to_edge(point: Point, bounds: Rectangle, radius: f32) -> f32 {
    let (half_width, half_height) = (bounds.width / 2.0, bounds.height / 2.0);
    let radius = radius.min(half_width).min(half_height);
    let dx = (point.x - bounds.center_x()).abs() - half_width + radius;
    let dy = (point.y - bounds.center_y()).abs() - half_height + radius;
    dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - radius
}

/// Какая часть пикселя с центром в этой точке закрашена.
pub fn coverage(distance: f32) -> f32 {
    (0.5 - distance).clamp(0.0, 1.0)
}

/// Квадраты, в которые вписаны скруглённые углы: по часовой стрелке от левого верхнего.
pub fn corners(bounds: Rectangle, radius: f32) -> [Rectangle; 4] {
    let side = radius * 2.0;
    let (left, top) = (bounds.x, bounds.y);
    let (right, bottom) = (left + bounds.width - side, top + bounds.height - side);
    [(left, top), (right, top), (right, bottom), (left, bottom)]
        .map(|(x, y)| Rectangle::new(Point::new(x, y), Size::new(side, side)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_is_negative_inside_and_positive_in_cut_corner() {
        let bounds = Rectangle::with_size(Size::new(100.0, 100.0));
        let distance = |x, y| distance_to_edge(Point::new(x, y), bounds, 20.0);
        assert_eq!(distance(50.0, 50.0), -50.0);
        assert_eq!(distance(50.0, 0.0), 0.0);
        assert!(distance(1.0, 1.0) > 0.0);
    }
}
