//! Значки приложения: маленький шрифт из `assets/build-icons.py`.

use iced::Font;
use iced::widget::text;

use super::theme::{self, Tone};

pub const FONT_BYTES: &[u8] = include_bytes!("../../assets/icons.ttf");
pub const FONT: Font = Font::with_name("151W Icons");

/// Порядок и коды — как в `assets/build-icons.py`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Play = 0xE000,
    Pause,
    Next,
    Previous,
    Shuffle,
    Repeat,
    RepeatOne,
    Heart,
    HeartOutline,
    Queue,
    Plus,
    Remove,
    Dots,
    Search,
    Home,
    Back,
    Forward,
    Close,
    Settings,
    Volume,
    Open,
    Person,
    Power,
    Pin,
}

impl Icon {
    pub fn code(self) -> char {
        char::from_u32(self as u32).unwrap_or(' ')
    }
}

/// Значок цвета кнопки, на которой он лежит.
pub fn icon<'a>(icon: Icon, size: u32) -> text::Text<'a> {
    text(icon.code())
        .font(FONT)
        .size(size)
        .line_height(1.0)
        .shaping(text::Shaping::Basic)
}

pub fn toned<'a>(which: Icon, size: u32, tone: Tone) -> text::Text<'a> {
    icon(which, size).style(theme::text(tone))
}
