//! Вид поиска: поле ввода, вкладки и результаты.

use iced::Fill;
use iced::widget::{column, container, row, text_input};

use super::{Message, State, Tab};
use crate::app::{App, Message as AppMessage};
use crate::features::{player, playlist};
use crate::i18n::tr;
use crate::ui::icons::{self, Icon};
use crate::ui::track_row::track_row;
use crate::ui::widgets::{PAGE_PADDING, cards, chip, flat_button, hint, page};
use crate::ui::{Element, theme};

const INPUT_WIDTH: f32 = 420.0;
const INPUT_RADIUS: f32 = 20.0;

pub fn input(state: &State) -> Element<'_> {
    let icon = text_input::Icon {
        font: icons::FONT,
        code_point: Icon::Search.code(),
        size: Some(18.into()),
        spacing: 10.0,
        side: text_input::Side::Left,
    };
    text_input(
        tr("Что хочешь послушать?", "What do you want to hear?"),
        &state.text,
    )
    .icon(icon)
    .on_input(|text| AppMessage::Search(Message::TextChanged(text)))
    .on_submit(AppMessage::Search(Message::Submit))
    .padding([10, 16])
    .size(14)
    .style(theme::input(INPUT_RADIUS))
    .width(INPUT_WIDTH)
    .into()
}

pub fn view(app: &App) -> Element<'_> {
    let state = &app.search;
    let results: Element<'_> = match state.tab {
        Tab::Tracks => {
            let tracks = &state.tracks.items;
            column(tracks.iter().enumerate().map(|(index, track)| {
                track_row(app.track_context(), index + 1, track, move || {
                    let request = playlist::play_tracks(tracks, index);
                    AppMessage::Player(player::Message::Play(request))
                })
            }))
            .into()
        }
        _ => cards(app.covers(), &state.entries().items),
    };
    let footer = if state.is_loading {
        hint(tr("Ищу…", "Searching…"))
    } else if state.next().is_some() {
        flat_button(tr("Ещё", "More"), Some(AppMessage::Search(Message::More)))
    } else if state.is_empty() {
        hint(tr("Ничего не нашлось", "Nothing found"))
    } else {
        hint("")
    };
    let content = column![tabs(state), results, footer]
        .spacing(14)
        .width(Fill);
    page(container(content).padding(PAGE_PADDING))
}

fn tabs(state: &State) -> Element<'_> {
    row(Tab::ALL.map(|tab| {
        let choose = AppMessage::Search(Message::TabChosen(tab));
        chip(tab.label(), tab == state.tab, choose)
    }))
    .spacing(8)
    .into()
}
