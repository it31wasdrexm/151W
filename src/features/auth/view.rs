//! Экран с ключами: он же вход и настройки.

use iced::Fill;
use iced::widget::{center, column, container, row, text, text_input};

use super::Message;
use crate::app::{App, Message as AppMessage};
use crate::soloist;
use crate::spotify::auth::REDIRECT_URI;
use crate::storage::settings::ThemeMode;
use crate::ui::theme::{self, Tone};
use crate::ui::widgets::{PAGE_PADDING, accent_button, chip, flat_button, hint, page, title};
use crate::ui::{Element, widgets};

const DASHBOARD_URL: &str = "https://developer.spotify.com/dashboard";
const WIDTH: f32 = 600.0;
const INPUT_RADIUS: f32 = 8.0;

pub fn view(app: &App) -> Element<'_> {
    if app.auth.is_restoring {
        return center(hint("Открываю сохранённый вход…")).into();
    }
    let heading = if app.client.is_some() {
        "Настройки"
    } else {
        "Добро пожаловать в 151W"
    };
    let form = column![
        widgets::line(heading, 28, Tone::Text),
        appearance(app),
        spotify_keys(app),
        soloist_keys(app),
        buttons(app),
    ]
    .spacing(16)
    .max_width(WIDTH);
    page(container(form).center_x(Fill).padding(PAGE_PADDING))
}

fn section<'a>(content: iced::widget::Column<'a, AppMessage>) -> Element<'a> {
    container(content.spacing(12))
        .padding(18)
        .width(Fill)
        .style(theme::surface)
        .into()
}

fn appearance(app: &App) -> Element<'_> {
    let choice = |label, mode| {
        chip(
            label,
            app.settings.theme == mode,
            AppMessage::SetTheme(mode),
        )
    };
    section(column![
        title("Тема"),
        row![
            choice("Тёмная", ThemeMode::Dark),
            choice("Светлая", ThemeMode::Light),
        ]
        .spacing(8),
    ])
}

fn spotify_keys(app: &App) -> Element<'_> {
    section(column![
        title("Spotify"),
        hint("Создай приложение в Spotify Dashboard и впиши его Client ID. Нужен Premium."),
        row![hint("Redirect URI:"), redirect_uri()]
            .spacing(8)
            .align_y(iced::Center),
        field("Client ID", &app.auth.client_id, Message::ClientIdChanged),
        link("Открыть Dashboard", DASHBOARD_URL),
    ])
}

fn soloist_keys(app: &App) -> Element<'_> {
    let key_placeholder = if app.auth.soloist_key.is_some() {
        "Ключ сохранён. Впиши новый, чтобы заменить"
    } else {
        "Soloist API key"
    };
    section(column![
        title("Плеер Soloist"),
        hint("Без него можно смотреть библиотеку, но музыка не заиграет."),
        field(
            key_placeholder,
            &app.auth.new_soloist_key,
            Message::SoloistKeyChanged
        )
        .secure(true),
        field(
            "Путь к программе soloist (пусто — искать в PATH)",
            &app.auth.soloist_path,
            Message::SoloistPathChanged
        ),
        row![
            link("Получить ключ", soloist::KEY_URL),
            link("Скачать Soloist", soloist::DOWNLOAD_URL),
        ]
        .spacing(8),
    ])
}

fn buttons(app: &App) -> Element<'_> {
    let message = |message| Some(AppMessage::Auth(message));
    if app.client.is_some() {
        return row![
            accent_button("Сохранить", message(Message::Save)),
            flat_button("Выйти из аккаунта", message(Message::LogOut)),
        ]
        .spacing(8)
        .into();
    }
    if app.auth.login.is_some() {
        return column![
            hint("Жду входа в браузере…"),
            flat_button("Отменить", message(Message::CancelLogIn)),
        ]
        .spacing(8)
        .into();
    }
    accent_button("Войти в Spotify", message(Message::LogIn))
}

fn field<'a>(
    placeholder: &str,
    value: &str,
    on_input: fn(String) -> Message,
) -> text_input::TextInput<'a, AppMessage> {
    text_input(placeholder, value)
        .on_input(move |value| AppMessage::Auth(on_input(value)))
        .padding(11)
        .size(14)
        .style(theme::input(INPUT_RADIUS))
}

/// Поле вместо текста, чтобы адрес можно было выделить и скопировать.
fn redirect_uri<'a>() -> Element<'a> {
    text_input("", REDIRECT_URI)
        .on_input(|_| AppMessage::Auth(Message::SecretStored(Ok(()))))
        .padding(8)
        .size(14)
        .style(theme::input(INPUT_RADIUS))
        .into()
}

fn link<'a>(label: &'a str, url: &str) -> Element<'a> {
    let on_press = AppMessage::OpenUrl(url.to_owned());
    iced::widget::button(text(label).size(14))
        .padding([8, 14])
        .style(theme::chip(false))
        .on_press(on_press)
        .into()
}
