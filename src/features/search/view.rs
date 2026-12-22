//! Вид поиска: поле ввода, вкладки и результаты.

use iced::Fill;
use iced::widget::{column, container, text_input};

use super::{Message, State, Tab};
use crate::app::{App, Message as AppMessage};
use crate::features::{player, playlist};
use crate::i18n::tr;
use crate::ui::glass::glass;
use crate::ui::icons::{self, Icon};
use crate::ui::track_row::track_row;
use crate::ui::widgets::{PAGE_PADDING, cards, flat_button, hint, list_panel, page, segments};
use crate::ui::{Element, theme};

const INPUT_WIDTH: f32 = 420.0;
const INPUT_HEIGHT: f32 = 44.0;

pub fn input(state: &State) -> Element<'_> {
    let icon = text_input::Icon {
        font: icons::FONT,
        code_point: Icon::Search.code(),
        size: Some(18.into()),
        spacing: 10.0,
        side: text_input::Side::Left,
    };
    let input = text_input(
        tr("Что хочешь послушать?", "What do you want to hear?"),
        &state.text,
    )
    .icon(icon)
    .on_input(|text| AppMessage::Search(Message::TextChanged(text)))
    .on_submit(AppMessage::Search(Message::Submit))
    .padding([12, 18])
    .size(14)
    .style(theme::bare_input);
    let input = container(input)
        .max_width(INPUT_WIDTH)
        .center_y(INPUT_HEIGHT);
    glass(input, INPUT_HEIGHT / 2.0).into()
}

pub fn view(app: &App) -> Element<'_> {
    let state = &app.search;
    let results: Element<'_> = match state.tab {
        Tab::Tracks => {
            let tracks = &state.tracks.items;
            let rows = column(tracks.iter().enumerate().map(|(index, track)| {
                track_row(app.track_context(), index + 1, track, move || {
                    let request = playlist::play_tracks(tracks, index);
                    AppMessage::Player(player::Message::Play(request))
                })
            }));
            if tracks.is_empty() {
                rows.into()
            } else {
                list_panel(rows)
            }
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
    segments(Tab::ALL.map(|tab| {
        let choose = AppMessage::Search(Message::TabChosen(tab));
        (tab.label(), tab == state.tab, choose)
    }))
}
