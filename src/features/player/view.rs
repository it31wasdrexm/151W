//! Вид нижнего плеера.

use iced::widget::{button, column, container, row, slider, text};
use iced::{Center, Fill, Right};

use super::{Connection, Message, State, position};
use crate::app::{App, Message as AppMessage, Route};
use crate::i18n::tr;
use crate::soloist::Command;
use crate::soloist::protocol::Repeat;
use crate::ui::Element;
use crate::ui::covers::Shape;
use crate::ui::icons::{Icon, icon, toned};
use crate::ui::theme::{self, Tone};
use crate::ui::widgets::{
    artist_links, clock, cover, flat_button, hint, icon_button, line, toggle_button,
};

const HEIGHT: f32 = 84.0;
const SIDE_WIDTH: f32 = 230.0;
const VOLUME_WIDTH: f32 = 110.0;
const SEEK_WIDTH: f32 = 520.0;
const PLAY_PX: f32 = 36.0;
const SEEK_STEP_MS: f64 = 1000.0;

pub fn view(app: &App) -> Element<'_> {
    let state = &app.player;
    let content = match state.connection {
        Connection::Ready => row![now_playing(app), controls(state), volume(state)],
        _ => problem(state),
    };
    container(content.spacing(20).align_y(Center))
        .padding([0, 16])
        .width(Fill)
        .center_y(HEIGHT)
        .into()
}

fn problem(state: &State) -> iced::widget::Row<'_, AppMessage> {
    let action = match &state.connection {
        Connection::NotSet => Some((
            tr("Настройки", "Settings"),
            AppMessage::Open(Route::Settings),
        )),
        _ => None,
    };
    let mut content = row![container(hint(state.problem())).width(Fill)];
    if let Some((label, message)) = action {
        content = content.push(flat_button(label, Some(message)));
    }
    if matches!(state.connection, Connection::Stopped(_)) {
        let restart = AppMessage::Player(Message::Restart);
        content = content.push(flat_button(
            tr("Запустить снова", "Start again"),
            Some(restart),
        ));
    }
    content
}

fn now_playing(app: &App) -> Element<'_> {
    let Some(track) = &app.player.track else {
        return container(hint(tr("Выбери трек", "Choose a track")))
            .width(SIDE_WIDTH)
            .into();
    };
    row![
        cover(app.covers(), track.cover.as_deref(), Shape::Row),
        column![
            line(track.name.as_str(), 14, Tone::Text),
            artist_links(&track.artists, 12),
        ]
        .spacing(2),
    ]
    .spacing(12)
    .align_y(Center)
    .width(SIDE_WIDTH)
    .into()
}

fn controls(state: &State) -> Element<'_> {
    let has_track = state.track.is_some();
    let press = |message| has_track.then_some(AppMessage::Player(message));
    let play_icon = if state.is_playing() {
        Icon::Pause
    } else {
        Icon::Play
    };
    let play = button(container(icon(play_icon, 19)).center(PLAY_PX))
        .padding(0)
        .style(theme::play)
        .on_press_maybe(press(Message::TogglePlay));
    let repeat = state.options.repeat;
    let repeat_icon = if repeat == Repeat::Track {
        Icon::RepeatOne
    } else {
        Icon::Repeat
    };
    let buttons = row![
        toggle_button(
            Icon::Shuffle,
            state.options.shuffle,
            press(Message::ToggleShuffle)
        ),
        icon_button(Icon::Previous, press(Message::Send(Command::Previous))),
        play,
        icon_button(Icon::Next, press(Message::Send(Command::Next))),
        toggle_button(
            repeat_icon,
            repeat != Repeat::Off,
            press(Message::CycleRepeat)
        ),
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
    .style(theme::rail)
    .on_release(AppMessage::Player(Message::SeekReleased));
    let time = |value| text(clock(value)).size(12).style(theme::text(Tone::Muted));
    let content = row![time(current), bar, time(duration)]
        .spacing(10)
        .align_y(Center);
    container(content).max_width(SEEK_WIDTH).into()
}

fn volume(state: &State) -> Element<'_> {
    let bar = slider(0..=100, state.volume, |volume| {
        AppMessage::Player(Message::VolumeMoved(volume))
    })
    .style(theme::rail)
    .on_release(AppMessage::Player(Message::VolumeReleased))
    .width(VOLUME_WIDTH);
    let content = row![toned(Icon::Volume, 18, Tone::Muted), bar]
        .spacing(10)
        .align_y(Center);
    container(content).width(SIDE_WIDTH).align_x(Right).into()
}
