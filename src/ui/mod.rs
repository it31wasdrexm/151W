//! Общий внешний вид: тема, виджеты, обложки.

pub mod covers;
pub mod theme;
pub mod virtual_list;
pub mod widgets;

use iced::window::{Icon, icon};

pub type Element<'a> = iced::Element<'a, crate::app::Message>;

const ICON_PX: u32 = 64;

pub fn window_icon() -> Option<Icon> {
    let picture = image::load_from_memory(include_bytes!("../../assets/icon.png")).ok()?;
    let picture = picture.thumbnail(ICON_PX, ICON_PX).into_rgba8();
    let (width, height) = picture.dimensions();
    icon::from_rgba(picture.into_raw(), width, height).ok()
}
