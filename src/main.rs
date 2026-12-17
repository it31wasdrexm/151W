// Без этого в Windows рядом с окном открывается консоль.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod browser;
mod features;
mod http;
mod runtime;
mod soloist;
mod spotify;
mod storage;
mod ui;

use iced::{Size, window};

use app::{App, WINDOW_SIZE};
use runtime::SmallRuntime;

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title("151W")
        .theme(App::theme)
        .style(|_, theme| ui::theme::window(theme))
        .font(ui::FONT_BYTES)
        .font(ui::icons::FONT_BYTES)
        .default_font(ui::FONT)
        .executor::<SmallRuntime>()
        .subscription(App::subscription)
        .window(window::Settings {
            size: WINDOW_SIZE,
            min_size: Some(Size::new(820.0, 520.0)),
            icon: ui::window_icon(),
            // Закрываемся сами, чтобы успеть остановить Soloist.
            exit_on_close_request: false,
            #[cfg(target_os = "linux")]
            platform_specific: window::settings::PlatformSpecific {
                application_id: "w151".to_owned(),
                ..Default::default()
            },
            ..window::Settings::default()
        })
        .run()
}
