//! Вид нижнего плеера.

use iced::widget::{column, container, row, slider, text};
use iced::{Center, Fill, Right};

use super::{Connection, Message, State, position};
use crate::app::{App, Message as AppMessage, Route};
use crate::soloist::protocol::Status;
use crate::soloist::{self, Command, StopReason};
use crate::ui::covers::Shape;
use crate::ui::widgets::{clock, cover, flat_button, hint, icon_button, line};
use crate::ui::{Element, theme};

const HEIGHT: f32 = 76.0;
const SIDE_WIDTH: f32 = 250.0;
const VOLUME_WIDTH: f32 = 110.0;
const SEEK_STEP_MS: f64 = 1000.0;

pub fn view(app: &App) -> Element<'_> {
    let state = &app.player;
    let content = match state.connection {
        Connection::Ready => row![now_playing(app), controls(state), volume(state)],
        _ => problem(state),
    };
    container(content.spacing(20).align_y(Center))
        .padding([8, 16])
        .width(Fill)
        .center_y(HEIGHT)
        .style(theme::panel)
        .into()
}

fn problem(state: &State) -> iced::widget::Row<'_, AppMessage> {
    let action = match &state.connection {
        Connection::NotSet => Some(("Настройки", AppMessage::Open(Route::Settings))),
        Connection::Stopped(StopReason::Expired) => Some((
            "Скачать",
            AppMessage::OpenUrl(soloist::DOWNLOAD_URL.to_owned()),
        )),
        _ => None,
    };
    let mut content = row![container(hint(state.problem())).width(Fill)];
    if let Some((label, message)) = action {
        content = content.push(flat_button(label, Some(message)));
    }
    if matches!(state.connection, Connection::Stopped(_)) {
        let restart = AppMessage::Player(Message::Restart);
        content = content.push(flat_button("Запустить снова", Some(restart)));
    }
    content
}

fn now_playing(app: &App) -> Element<'_> {
    let Some(track) = &app.player.track else {
        return container(hint("Выбери трек")).width(SIDE_WIDTH).into();
    };
    row![
        cover(app.covers(), track.cover.as_deref(), Shape::Row),
        column![
            line(track.name.as_str(), 14, theme::TEXT),
            line(track.artists.as_str(), 12, theme::MUTED),
        ],
    ]
    .spacing(10)
    .align_y(Center)
    .width(SIDE_WIDTH)
    .into()
}

fn controls(state: &State) -> Element<'_> {
    let is_playing = matches!(state.status, Status::Playing | Status::Buffering);
    let (icon, toggle) = if is_playing {
        ("❚❚", Command::Pause)
    } else {
        ("▶", Command::Play)
    };
    let has_track = state.track.is_some();
    let press = |command| has_track.then(|| AppMessage::Player(Message::Send(command)));
    let buttons = row![
        icon_button("|◀", press(Command::Previous)),
        icon_button(icon, press(toggle)),
        icon_button("▶|", press(Command::Next)),
    ]
    .spacing(10)
    .align_y(Center);
    column![buttons, seek_bar(state)]
        .spacing(4)
        .align_x(Center)
        .width(Fill)
        .into()
}

fn seek_bar(state: &State) -> Element<'_> {
    let duration = state.track.as_ref().map_or(0, |track| track.duration_ms);
    let current = state
        .seek_target
        .unwrap_or_else(|| position::current(state.position, duration));
    let bar = slider(0.0..=duration.max(1) as f64, current as f64, |position| {
        AppMessage::Player(Message::SeekMoved(position))
    })
    .step(SEEK_STEP_MS)
    .on_release(AppMessage::Player(Message::SeekReleased));
    let time = |value| text(clock(value)).size(12).color(theme::MUTED);
    row![time(current), bar, time(duration)]
        .spacing(10)
        .align_y(Center)
        .into()
}

fn volume(state: &State) -> Element<'_> {
    let bar = slider(0..=100, state.volume, |volume| {
        AppMessage::Player(Message::VolumeMoved(volume))
    })
    .on_release(AppMessage::Player(Message::VolumeReleased))
    .width(VOLUME_WIDTH);
    container(row![hint("Громкость"), bar].spacing(10).align_y(Center))
        .width(SIDE_WIDTH)
        .align_x(Right)
        .into()
}
