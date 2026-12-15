//! Экономия памяти: всё, чего пользователь сейчас не видит, просим движок ужать.

use tauri::Window;

use crate::error::Error;
use crate::platform::{self, MemoryMode};
use crate::tabs;

/// Видна только панель и видимая вкладка сервиса, и только пока окно не свёрнуто.
pub fn update(window: &Window, visible_tab: Option<&str>) -> Result<(), Error> {
    let minimized = window.is_minimized()?;

    for webview in window.webviews() {
        let label = webview.label();
        let in_view = !minimized && (label == tabs::PANEL_LABEL || Some(label) == visible_tab);
        let mode = if in_view {
            MemoryMode::Normal
        } else {
            MemoryMode::Low
        };
        platform::set_memory_mode(&webview, mode)?;
    }
    Ok(())
}
