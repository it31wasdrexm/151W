//! Экран с ключами: он же вход и настройки.

use iced::Fill;
use iced::widget::{center, column, container, row, text, text_input};

use super::Message;
use crate::app::{App, Message as AppMessage};
use crate::features::update;
use crate::i18n::tr;
use crate::soloist;
use crate::spotify::auth::REDIRECT_URI;
use crate::storage::settings::{Language, ThemeMode};
use crate::ui::theme::{self, Tone};
use crate::ui::widgets::{PAGE_PADDING, accent_button, chip, flat_button, hint, page, title};
use crate::ui::{Element, widgets};

const DASHBOARD_URL: &str = "https://developer.spotify.com/dashboard";
const WIDTH: f32 = 600.0;
const INPUT_RADIUS: f32 = 8.0;

pub fn view(app: &App) -> Element<'_> {
    if app.auth.is_restoring {
        return center(hint(tr(
            "Открываю сохранённый вход…",
            "Restoring your login…",
        )))
        .into();
    }
    let heading = if app.client.is_some() {
        tr("Настройки", "Settings")
    } else {
        tr("Добро пожаловать в 151W", "Welcome to 151W")
    };
    let form = column![
        widgets::line(heading, 28, Tone::Text),
        appearance(app),
        language(app),
        spotify_keys(app),
        soloist_keys(app),
        section(update::view(app)),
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
        title(tr("Тема", "Theme")),
        row![
            choice(tr("Тёмная", "Dark"), ThemeMode::Dark),
            choice(tr("Светлая", "Light"), ThemeMode::Light),
        ]
        .spacing(8),
    ])
}

fn language(app: &App) -> Element<'_> {
    let choice = |label, language| {
        chip(
            label,
            app.settings.language == language,
            AppMessage::SetLanguage(language),
        )
    };
    section(column![
        title(tr("Язык", "Language")),
        row![
            choice("Русский", Language::Russian),
            choice("English", Language::English),
        ]
        .spacing(8),
    ])
}

fn spotify_keys(app: &App) -> Element<'_> {
    section(column![
        title("Spotify"),
        hint(tr(
            "Создай приложение в Spotify Dashboard и впиши его Client ID. Нужен Premium.",
            "Create an app in the Spotify Dashboard and enter its Client ID. Premium is required."
        )),
        row![hint("Redirect URI:"), redirect_uri()]
            .spacing(8)
            .align_y(iced::Center),
        field("Client ID", &app.auth.client_id, Message::ClientIdChanged),
        link(tr("Открыть Dashboard", "Open Dashboard"), DASHBOARD_URL),
    ])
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
    section(column![
        title(tr("Плеер Soloist", "Soloist player")),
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
    ])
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
    let on_press = AppMessage::OpenUrl(url.to_owned());
    iced::widget::button(text(label).size(14))
        .padding([8, 14])
        .style(theme::chip(false))
        .on_press(on_press)
        .into()
}
