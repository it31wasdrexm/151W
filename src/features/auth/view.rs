//! Экран с ключами: он же вход и настройки.

use iced::Fill;
use iced::widget::{center, column, container, row, scrollable, text_input};

use super::Message;
use crate::app::{App, Message as AppMessage};
use crate::soloist;
use crate::spotify::auth::REDIRECT_URI;
use crate::ui::Element;
use crate::ui::widgets::{accent_button, flat_button, hint, title};

const DASHBOARD_URL: &str = "https://developer.spotify.com/dashboard";
const WIDTH: f32 = 560.0;

pub fn view(app: &App) -> Element<'_> {
    let state = &app.auth;
    if state.is_restoring {
        return center(hint("Открываю сохранённый вход…")).into();
    }
    let key_placeholder = if state.soloist_key.is_some() {
        "Ключ сохранён. Впиши новый, чтобы заменить"
    } else {
        "Soloist API key"
    };
    let spotify = column![
        title("Spotify"),
        hint("Создай приложение в Spotify Dashboard и впиши его Client ID. Нужен Premium."),
        row![hint("Redirect URI:"), redirect_uri()]
            .spacing(8)
            .align_y(iced::Center),
        field("Client ID", &state.client_id, Message::ClientIdChanged),
        link("Открыть Dashboard", DASHBOARD_URL),
    ]
    .spacing(10);
    let player = column![
        title("Плеер Soloist"),
        hint("Без него можно смотреть библиотеку, но музыка не заиграет."),
        field(
            key_placeholder,
            &state.new_soloist_key,
            Message::SoloistKeyChanged
        )
        .secure(true),
        field(
            "Путь к программе soloist (пусто — искать в PATH)",
            &state.soloist_path,
            Message::SoloistPathChanged
        ),
        row![
            link("Получить ключ", soloist::KEY_URL),
            link("Скачать Soloist", soloist::DOWNLOAD_URL),
        ]
        .spacing(8),
    ]
    .spacing(10);
    let form = column![spotify, player, buttons(app)]
        .spacing(28)
        .padding(24)
        .max_width(WIDTH);
    scrollable(container(form).center_x(Fill))
        .width(Fill)
        .height(Fill)
        .into()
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
        .padding(10)
        .size(14)
}

/// Поле вместо текста, чтобы адрес можно было выделить и скопировать.
fn redirect_uri<'a>() -> Element<'a> {
    text_input("", REDIRECT_URI)
        .on_input(|_| AppMessage::Auth(Message::SecretStored(Ok(()))))
        .padding(6)
        .size(14)
        .into()
}

fn link<'a>(label: &'a str, url: &str) -> Element<'a> {
    flat_button(label, Some(AppMessage::OpenUrl(url.to_owned())))
}
