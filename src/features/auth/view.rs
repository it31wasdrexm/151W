//! Экран входа и раздел настроек с ключами.

use iced::Fill;
use iced::widget::{Column, center, column, container, row, text_input};

use super::Message;
use crate::app::{App, Message as AppMessage};
use crate::features::{settings, update};
use crate::i18n::tr;
use crate::soloist;
use crate::spotify::auth::REDIRECT_URI;
use crate::ui::Element;
use crate::ui::theme;
use crate::ui::widgets::{PAGE_PADDING, accent_button, flat_button, heading, hint, page};

const DASHBOARD_URL: &str = "https://developer.spotify.com/dashboard";
const WIDTH: f32 = 600.0;
const INPUT_RADIUS: f32 = 14.0;

pub fn view(app: &App) -> Element<'_> {
    if app.auth.is_restoring {
        return center(hint(tr(
            "Открываю сохранённый вход…",
            "Restoring your login…",
        )))
        .into();
    }
    let form = column![
        heading(tr("Добро пожаловать в 151W", "Welcome to 151W"), 28),
        settings::appearance(app),
        account(app),
        update::view(app),
    ]
    .spacing(16)
    .max_width(WIDTH);
    page(
        container(form)
            .center_x(Fill)
            .padding(PAGE_PADDING.bottom(24)),
    )
}

/// Ключи и вход: раздел настроек.
pub fn account(app: &App) -> Element<'_> {
    column![spotify_keys(app), soloist_keys(app), buttons(app)]
        .spacing(16)
        .into()
}

fn section<'a>(name: &'a str, content: Column<'a, AppMessage>) -> Element<'a> {
    settings::group(name, container(content.spacing(12)).padding(16))
}

fn spotify_keys(app: &App) -> Element<'_> {
    section(
        "Spotify",
        column![
            hint(tr(
                "Создай приложение в Spotify Dashboard и впиши его Client ID. Нужен Premium.",
                "Create an app in the Spotify Dashboard and enter its Client ID. Premium is required."
            )),
            row![hint("Redirect URI:"), redirect_uri()]
                .spacing(8)
                .align_y(iced::Center),
            field("Client ID", &app.auth.client_id, Message::ClientIdChanged),
            link(tr("Открыть Dashboard", "Open Dashboard"), DASHBOARD_URL),
        ],
    )
}

fn soloist_keys(app: &App) -> Element<'_> {
    let key_placeholder = if app.auth.soloist_key.is_some() {
        tr(
            "Ключ сохранён. Впиши новый, чтобы заменить",
            "The key is saved. Enter a new one to replace it",
        )
    } else {
        "Soloist API key"
    };
    section(
        tr("Плеер Soloist", "Soloist player"),
        column![
            hint(tr(
                "Плеер скачается сам с сайта Spotify, нужен только твой ключ. Пользуясь плеером, ты принимаешь условия Spotify.",
                "The player downloads itself from the Spotify website, only your key is needed. By using it you accept the Spotify terms."
            )),
            field(
                key_placeholder,
                &app.auth.new_soloist_key,
                Message::SoloistKeyChanged
            )
            .secure(true),
            row![
                link(tr("Получить ключ", "Get a key"), soloist::KEY_URL),
                link(tr("Условия Spotify", "Spotify terms"), soloist::TERMS_URL),
            ]
            .spacing(8),
        ],
    )
}

fn buttons(app: &App) -> Element<'_> {
    let message = |message| Some(AppMessage::Auth(message));
    if app.client.is_some() {
        return row![
            accent_button(tr("Сохранить", "Save"), message(Message::Save)),
            flat_button(tr("Выйти из аккаунта", "Log out"), message(Message::LogOut)),
        ]
        .spacing(8)
        .into();
    }
    if app.auth.login.is_some() {
        return column![
            hint(tr(
                "Жду входа в браузере…",
                "Waiting for login in the browser…"
            )),
            flat_button(tr("Отменить", "Cancel"), message(Message::CancelLogIn)),
        ]
        .spacing(8)
        .into();
    }
    accent_button(
        tr("Войти в Spotify", "Log in to Spotify"),
        message(Message::LogIn),
    )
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
    flat_button(label, Some(AppMessage::OpenUrl(url.to_owned())))
}
