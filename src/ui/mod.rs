//! Общий внешний вид: тема, виджеты, обложки.

pub mod cover_image;
pub mod covers;
pub mod hover_cell;
pub mod icons;
pub mod menu_area;
pub mod popup;
pub mod rows;
pub mod theme;
pub mod track_row;
pub mod virtual_list;
pub mod widgets;

use iced::Font;
use iced::window::{Icon, icon};

pub type Element<'a> = iced::Element<'a, crate::app::Message>;

const ICON_PX: u32 = 64;

/// Свой шрифт: одинаковый в Windows и Linux и быстрый (см. `assets/build-text-font.py`).
pub const FONT_BYTES: &[u8] = include_bytes!("../../assets/text.ttf");
pub const FONT: Font = Font::with_name("151W Sans");

pub fn window_icon() -> Option<Icon> {
    let picture = image::load_from_memory(include_bytes!("../../assets/icon.png")).ok()?;
    let picture = picture.thumbnail(ICON_PX, ICON_PX).into_rgba8();
    let (width, height) = picture.dimensions();
    icon::from_rgba(picture.into_raw(), width, height).ok()
}
