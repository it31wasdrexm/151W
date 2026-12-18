//! Значок в трее: управляет приложением, пока его окно закрыто.

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod platform;
#[cfg(windows)]
#[path = "windows.rs"]
mod platform;

use image::RgbaImage;

use crate::i18n::tr;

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

/// Пункты меню на текущем языке.
fn menu() -> [(&'static str, Event); 5] {
    [
        (tr("Открыть 151W", "Open 151W"), Event::Show),
        (tr("Играть / пауза", "Play / pause"), Event::TogglePlay),
        (tr("Следующий трек", "Next track"), Event::Next),
        (tr("Предыдущий трек", "Previous track"), Event::Previous),
        (tr("Выключить", "Quit"), Event::Quit),
    ]
}

fn picture() -> Option<RgbaImage> {
    let picture = image::load_from_memory(include_bytes!("../../assets/icon.png")).ok()?;
    Some(picture.thumbnail(ICON_PX, ICON_PX).into_rgba8())
}
