//! Раздел «Обновления» в настройках: проверка и установка новой версии.

use iced::Task;
use iced::widget::{column, container, row};

use super::settings;
use crate::app::{App, Message as AppMessage};
use crate::i18n::{format_tr, tr};
use crate::ui::Element;
use crate::ui::widgets::{accent_button, flat_button, hint};
use crate::updater::{self, CURRENT_VERSION, Progress, Release};

#[derive(Clone)]
pub enum Message {
    Check,
    Checked(Result<Option<Release>, updater::Error>),
    Install,
    Progress(Progress),
}

#[derive(Default)]
pub enum State {
    /// Ещё не проверяли.
    #[default]
    Unknown,
    Checking,
    UpToDate,
    Available(Release),
    Downloading(u8),
    Installing,
    /// Новая версия запускается, эта скоро закроется.
    Restarting,
    Failed(String),
}

impl State {
    fn is_busy(&self) -> bool {
        matches!(
            self,
            State::Checking | State::Downloading(_) | State::Installing | State::Restarting
        )
    }
}

/// Настройки открыли: проверяем один раз за запуск, дальше — по кнопке.
pub fn check_once(app: &mut App) -> Task<AppMessage> {
    match app.update {
        State::Unknown => update(app, Message::Check),
        _ => Task::none(),
    }
}

pub fn update(app: &mut App, message: Message) -> Task<AppMessage> {
    match message {
        Message::Check => {
            if app.update.is_busy() {
                return Task::none();
            }
            app.update = State::Checking;
            Task::perform(updater::newer(), |result| {
                AppMessage::Update(Message::Checked(result))
            })
        }
        Message::Checked(result) => {
            app.update = match result {
                Ok(Some(release)) => State::Available(release),
                Ok(None) => State::UpToDate,
                Err(error) => State::Failed(error.to_string()),
            };
            Task::none()
        }
        Message::Install => {
            let State::Available(release) = std::mem::take(&mut app.update) else {
                return Task::none();
            };
            app.update = State::Downloading(0);
            Task::run(updater::install(release), |progress| {
                AppMessage::Update(Message::Progress(progress))
            })
        }
        Message::Progress(progress) => {
            app.update = match progress {
                Progress::Percent(percent) => State::Downloading(percent),
                Progress::Installing => State::Installing,
                Progress::Done(Ok(())) => State::Restarting,
                Progress::Done(Err(error)) => State::Failed(error.to_string()),
            };
            Task::none()
        }
    }
}

pub fn view(app: &App) -> Element<'_> {
    let check = |label| flat_button(label, Some(AppMessage::Update(Message::Check)));
    let status: Element<'_> = match &app.update {
        State::Unknown => check(tr("Проверить обновления", "Check for updates")),
        State::Checking => hint(tr("Проверяю…", "Checking…")),
        State::UpToDate => row![
            hint(tr(
                "Стоит последняя версия.",
                "You have the latest version."
            )),
            check(tr("Проверить ещё раз", "Check again")),
        ]
        .spacing(12)
        .align_y(iced::Center)
        .into(),
        State::Available(release) => column![
            hint(format_tr!(
                "Вышла версия {}. Настройки и вход останутся.",
                "Version {} is out. Settings and login stay.",
                release.version
            )),
            accent_button(
                tr("Обновить", "Update"),
                Some(AppMessage::Update(Message::Install))
            ),
        ]
        .spacing(12)
        .into(),
        State::Downloading(percent) => hint(format_tr!(
            "Скачиваю… {percent}%",
            "Downloading… {percent}%"
        )),
        State::Installing => hint(installing_hint()),
        State::Restarting => hint(tr(
            "Готово, 151W перезапускается…",
            "Done, 151W is restarting…",
        )),
        State::Failed(error) => column![hint(error.as_str()), check(tr("Повторить", "Try again"))]
            .spacing(12)
            .into(),
    };
    let content = column![
        hint(format_tr!(
            "Версия {CURRENT_VERSION}",
            "Version {CURRENT_VERSION}"
        )),
        status,
    ]
    .spacing(12);
    settings::group(tr("Обновления", "Updates"), container(content).padding(16))
}

fn installing_hint() -> &'static str {
    if cfg!(windows) {
        tr(
            "Устанавливаю, 151W закроется и откроется сам…",
            "Installing, 151W will close and open again…",
        )
    } else {
        tr(
            "Устанавливаю… Если система спросит пароль, введи его.",
            "Installing… If the system asks for your password, enter it.",
        )
    }
}
