//! Высоты строк длинного списка: все одинаковые, кроме нескольких заголовков.

use std::ops::Range;

#[derive(Clone)]
pub struct RowHeights {
    count: usize,
    row: f32,
    header: f32,
    /// Номера строк-заголовков по порядку. Их единицы, поэтому ищем перебором.
    headers: Vec<usize>,
}

impl RowHeights {
    pub fn uniform(count: usize, row: f32) -> Self {
        Self::with_headers(count, row, row, Vec::new())
    }

    pub fn with_headers(count: usize, row: f32, header: f32, headers: Vec<usize>) -> Self {
        RowHeights {
            count,
            row,
            header,
            headers,
        }
    }

    pub fn count(&self) -> usize {
        self.count
    }

    pub fn height(&self, index: usize) -> f32 {
        if self.headers.contains(&index) {
            self.header
        } else {
            self.row
        }
    }

    /// Где начинается строка `index`.
    pub fn offset(&self, index: usize) -> f32 {
        let headers = self
            .headers
            .iter()
            .filter(|header| **header < index)
            .count();
        (index - headers) as f32 * self.row + headers as f32 * self.header
    }

    pub fn total(&self) -> f32 {
        self.offset(self.count)
    }

    /// Строки, которые видны на отрезке высотой `height`, начиная с `top`.
    pub fn visible(&self, top: f32, height: f32) -> Range<usize> {
        let first = self.first_ending_after(top);
        let bottom = top + height;
        let mut end = first;
        while end < self.count && self.offset(end) < bottom {
            end += 1;
        }
        first..end
    }

    /// Больше строк на отрезке высотой `height` не бывает.
    pub fn capacity(&self, height: f32) -> usize {
        (height / self.row).ceil() as usize + 1 + self.headers.len()
    }

    fn first_ending_after(&self, top: f32) -> usize {
        // Заголовки ниже строк, поэтому настоящая строка не раньше этой.
        let mut index = ((top.max(0.0) / self.row) as usize).min(self.count);
        while index < self.count && self.offset(index + 1) <= top {
            index += 1;
        }
        index
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headers_shift_rows_below_them() {
        let heights = RowHeights::with_headers(6, 50.0, 20.0, vec![0, 3]);
        assert_eq!(heights.offset(0), 0.0);
        assert_eq!(heights.offset(1), 20.0);
        assert_eq!(heights.offset(4), 140.0);
        assert_eq!(heights.total(), 240.0);
    }

    #[test]
    fn finds_visible_rows_between_headers() {
        let heights = RowHeights::with_headers(6, 50.0, 20.0, vec![0, 3]);
        assert_eq!(heights.visible(0.0, 100.0), 0..3);
        assert_eq!(heights.visible(20.0, 100.0), 1..3);
        assert_eq!(heights.visible(125.0, 20.0), 3..5);
        assert_eq!(heights.visible(500.0, 100.0), 6..6);
    }
}
