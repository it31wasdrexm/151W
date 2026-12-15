// В релизе на Windows не открывать лишнее окно консоли.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod error;
mod memory;
mod platform;
mod services;
mod tabs;

use tauri::window::Color;
use tauri::{App, WindowBuilder, WindowEvent};

const MAIN_WINDOW: &str = "main";
const APP_TITLE: &str = "151W";
/// Тот же цвет, что фон интерфейса (--bg в ui/style.css), чтобы окно не мигало белым.
const BACKGROUND: Color = Color(0x0a, 0x0a, 0x0c, 0xff);

fn main() {
    let result = tauri::Builder::default()
        .manage(tabs::TabsState::default())
        .setup(|app| Ok(create_main_window(app)?))
        .invoke_handler(tauri::generate_handler![
            commands::list_services,
            commands::open_tab,
            commands::show_home
        ])
        .run(tauri::generate_context!());

    if let Err(err) = result {
        eprintln!("Не удалось запустить приложение: {err}");
        std::process::exit(1);
    }
}

/// Одно окно без своего webview: панель и вкладки добавляются в него отдельными webview.
fn create_main_window(app: &App) -> Result<(), error::Error> {
    let window = WindowBuilder::new(app, MAIN_WINDOW)
        .title(APP_TITLE)
        .inner_size(1200.0, 800.0)
        .min_inner_size(600.0, 400.0)
        .background_color(BACKGROUND)
        .build()?;

    tabs::create_panel(&window)?;

    let resized_window = window.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::Resized(_) = event
            && let Err(err) = tabs::on_window_resized(&resized_window)
        {
            eprintln!("Не удалось обновить вкладки после изменения окна: {err}");
        }
    });
    Ok(())
}
