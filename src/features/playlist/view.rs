//! Вид страницы со списком треков.

use iced::widget::{center, column, row};
use iced::{Center, Fill};

use super::{LIST_ID, Message, Source, State};
use crate::app::{App, Message as AppMessage};
use crate::features::player;
use crate::ui::widgets::{
    TRACK_ROW_HEIGHT, accent_button, flat_button, hint, line, title, track_row,
};
use crate::ui::{Element, theme, virtual_list};

impl State {
    pub fn view<'a>(&'a self, app: &'a App) -> Element<'a> {
        let list = if self.tracks.is_empty() && !self.has_failed {
            let message = if self.is_loading {
                "Загружаю…"
            } else {
                "Здесь пусто"
            };
            center(hint(message)).into()
        } else {
            virtual_list::view(
                LIST_ID,
                self.viewport,
                TRACK_ROW_HEIGHT,
                self.tracks.len(),
                |viewport| AppMessage::Tracks(Message::Scrolled(viewport)),
                |index| {
                    track_row(app.track_context(), &self.tracks[index], move || {
                        AppMessage::Player(player::Message::Play(self.play_from(index)))
                    })
                },
            )
        };
        let mut page = column![self.header(), list].spacing(12);
        if self.has_failed {
            let retry = AppMessage::Tracks(Message::Retry);
            page = page.push(flat_button("Не загрузилось. Повторить", Some(retry)));
        }
        page.padding([10, 20]).width(Fill).height(Fill).into()
    }

    fn header(&self) -> Element<'_> {
        let (name, subtitle, url) = match &self.source {
            Source::Liked => ("Лайкнутые треки", "", None),
            Source::Playlist(entry) | Source::Album(entry) => (
                entry.name.as_str(),
                entry.subtitle.as_str(),
                entry.url.clone(),
            ),
        };
        let play = (!self.tracks.is_empty())
            .then(|| AppMessage::Player(player::Message::Play(self.play_from(0))));
        let mut buttons = row![accent_button("Слушать", play)].spacing(8);
        if let Some(url) = url {
            let open = AppMessage::OpenUrl(url);
            buttons = buttons.push(flat_button("Открыть в Spotify", Some(open)));
        }
        row![
            column![title(name), line(subtitle, 13, theme::MUTED)],
            buttons
        ]
        .spacing(12)
        .align_y(Center)
        .into()
    }
}
