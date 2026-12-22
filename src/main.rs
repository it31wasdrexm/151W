// Без этого в Windows рядом с окном открывается консоль.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod browser;
mod features;
mod http;
mod i18n;
mod instance;
mod memory;
mod runtime;
mod soloist;
mod spotify;
mod storage;
mod tray;
mod ui;
mod updater;

use app::App;
use runtime::SmallRuntime;

fn main() -> iced::Result {
    memory::limit();
    if std::env::args().any(|argument| argument == "--quit") {
        instance::quit_running();
        return Ok(());
    }
    // После обновления: новая версия сама выключает старую и ждёт её выхода.
    if std::env::args().any(|argument| argument == "--replace") {
        instance::quit_running();
    }
    if instance::show_running() {
        return Ok(());
    }
    // `daemon`, а не `application`: музыка играет и тогда, когда окно закрыто.
    iced::daemon(App::new, App::update, App::view)
        .title(|_: &App, _| "151W".to_owned())
        .theme(App::theme)
        .style(|_, theme| ui::theme::window(theme))
        .subscription(App::subscription)
        .font(ui::FONT_BYTES)
        .font(ui::BOLD_FONT_BYTES)
        .font(ui::icons::FONT_BYTES)
        .default_font(ui::FONT)
        .executor::<SmallRuntime>()
        .run()
}
