//! Вид поиска: поле ввода, вкладки и результаты.

use iced::Fill;
use iced::widget::{button, column, row, scrollable, text, text_input};

use super::{Message, State, Tab};
use crate::app::{App, Message as AppMessage};
use crate::features::{player, playlist};
use crate::ui::widgets::{cards, flat_button, hint, track_row};
use crate::ui::{Element, theme};

const INPUT_WIDTH: f32 = 420.0;

pub fn input(state: &State) -> Element<'_> {
    text_input("Поиск", &state.text)
        .on_input(|text| AppMessage::Search(Message::TextChanged(text)))
        .on_submit(AppMessage::Search(Message::Submit))
        .padding(9)
        .size(14)
        .width(INPUT_WIDTH)
        .into()
}

pub fn view(app: &App) -> Element<'_> {
    let state = &app.search;
    let results: Element<'_> = match state.tab {
        Tab::Tracks => {
            let tracks = &state.tracks.items;
            column(tracks.iter().enumerate().map(|(index, track)| {
                track_row(app.track_context(), track, move || {
                    let request = playlist::play_tracks(tracks, index);
                    AppMessage::Player(player::Message::Play(request))
                })
            }))
            .into()
        }
        _ => cards(app.covers(), &state.entries().items),
    };
    let footer = if state.is_loading {
        hint("Ищу…")
    } else if state.next().is_some() {
        flat_button("Ещё", Some(AppMessage::Search(Message::More)))
    } else if state.is_empty() {
        hint("Ничего не нашлось")
    } else {
        hint("")
    };
    let content = column![tabs(state), results, footer]
        .spacing(14)
        .padding(20)
        .width(Fill);
    scrollable(content).width(Fill).height(Fill).into()
}

fn tabs(state: &State) -> Element<'_> {
    row(Tab::ALL.map(|tab| {
        button(text(tab.label()).size(14))
            .padding([6, 12])
            .style(theme::flat(tab == state.tab))
            .on_press(AppMessage::Search(Message::TabChosen(tab)))
            .into()
    }))
    .spacing(6)
    .into()
}
