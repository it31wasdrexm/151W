//! Вид страницы со списком треков.

use iced::widget::{center, column, row};
use iced::{Center, Fill};

use super::{LIST_ID, Message, Source, State};
use crate::app::{App, Message as AppMessage};
use crate::features::player;
use crate::ui::covers::Shape;
use crate::ui::theme::Tone;
use crate::ui::track_row::{self, track_row};
use crate::ui::widgets::{accent_button, cover, flat_button, hint, likes_cover, line};
use crate::ui::{Element, virtual_list};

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
                track_row::HEIGHT,
                self.tracks.len(),
                |viewport| AppMessage::Tracks(Message::Scrolled(viewport)),
                |index| {
                    track_row(
                        app.track_context(),
                        index + 1,
                        &self.tracks[index],
                        move || AppMessage::Player(player::Message::Play(self.play_from(index))),
                    )
                },
            )
        };
        let mut page = column![self.header(app), list].spacing(16);
        if self.has_failed {
            let retry = AppMessage::Tracks(Message::Retry);
            page = page.push(flat_button("Не загрузилось. Повторить", Some(retry)));
        }
        page.padding([6, 20]).width(Fill).height(Fill).into()
    }

    fn header<'a>(&'a self, app: &'a App) -> Element<'a> {
        let shape = Shape::Card;
        let picture = match &self.source {
            Source::Liked => likes_cover(shape.size() as f32, shape.radius()),
            Source::Playlist(entry) | Source::Album(entry) => {
                cover(app.covers(), entry.cover.as_deref(), shape)
            }
        };
        let (name, subtitle, url) = match &self.source {
            Source::Liked => ("Лайкнутые треки", "Твоя музыка", None),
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
            picture,
            column![
                line(name, 30, Tone::Text),
                line(subtitle, 13, Tone::Muted),
                buttons,
            ]
            .spacing(10),
        ]
        .spacing(22)
        .align_y(Center)
        .into()
    }
}
