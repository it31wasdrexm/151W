//! Значок в трее: управляет приложением, пока его окно закрыто.

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod platform;
#[cfg(windows)]
#[path = "windows.rs"]
mod platform;

use image::RgbaImage;

pub use platform::{Icon, start};

const TOOLTIP: &str = "151W";
const ICON_PX: u32 = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Show,
    TogglePlay,
    Next,
    Previous,
    Quit,
}

const MENU: [(&str, Event); 5] = [
    ("Открыть 151W", Event::Show),
    ("Играть / пауза", Event::TogglePlay),
    ("Следующий трек", Event::Next),
    ("Предыдущий трек", Event::Previous),
    ("Выключить", Event::Quit),
];

fn picture() -> Option<RgbaImage> {
    let picture = image::load_from_memory(include_bytes!("../../assets/icon.png")).ok()?;
    Some(picture.thumbnail(ICON_PX, ICON_PX).into_rgba8())
}
