//! Команды, которые вызывает панель (общий интерфейс ui/). Права на них — в capabilities/panel.json.

use tauri::Window;

use crate::error::Error;
use crate::services::{self, Service};
use crate::tabs;

#[tauri::command]
pub fn list_services() -> &'static [Service] {
    services::ALL
}

/// `async`, потому что создаёт webview: на Windows синхронная команда может зависнуть.
#[tauri::command]
pub async fn open_tab(window: Window, service: String) -> Result<(), Error> {
    let service = services::find(&service).ok_or_else(|| Error::UnknownService(service.clone()))?;
    tabs::show(&window, service)
}

#[tauri::command]
pub fn show_home(window: Window) -> Result<(), Error> {
    tabs::show_home(&window)
}
