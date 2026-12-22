//! Вид страницы со списком треков.

use iced::widget::{center, column, container, row, space};
use iced::{Center, Fill};

use super::{LIST_ID, Message, Source, State};
use crate::app::{App, Message as AppMessage};
use crate::features::player;
use crate::i18n::tr;
use crate::ui::covers::Shape;
use crate::ui::theme::Tone;
use crate::ui::track_row::track_row;
use crate::ui::widgets::{
    PAGE_PADDING, cover, flat_button, header_button, heading, hint, likes_picture, line,
    list_panel, list_panel_height, subtitle,
};
use crate::ui::{Element, virtual_list};

impl State {
    pub fn view<'a>(&'a self, app: &'a App) -> Element<'a> {
        let list: Element<'_> = if self.tracks.is_empty() && !self.has_failed {
            let message = if self.is_loading {
                tr("Загружаю…", "Loading…")
            } else {
                tr("Здесь пусто", "Nothing here")
            };
            center(hint(message)).into()
        } else if self.tracks.is_empty() {
            // Ничего не загрузилось: ниже будет только кнопка «Повторить».
            space().into()
        } else {
            let heights = self.heights();
            let height = list_panel_height(heights.total());
            let list = virtual_list::view(
                LIST_ID,
                self.viewport,
                heights,
                |viewport| AppMessage::Tracks(Message::Scrolled(viewport)),
                |index| {
                    track_row(
                        app.track_context(),
                        index + 1,
                        &self.tracks[index],
                        move || AppMessage::Player(player::Message::Play(self.play_from(index))),
                    )
                },
            );
            // Короткий список не растягиваем на всю высоту окна.
            container(list_panel(list)).max_height(height).into()
        };
        let mut page = column![self.header(app), list].spacing(18);
        if self.has_failed {
            let retry = AppMessage::Tracks(Message::Retry);
            let label = tr("Не загрузилось. Повторить", "Failed to load. Retry");
            page = page.push(flat_button(label, Some(retry)));
        }
        page.padding(PAGE_PADDING.bottom(0))
            .width(Fill)
            .height(Fill)
            .into()
    }

    fn header<'a>(&'a self, app: &'a App) -> Element<'a> {
        let shape = Shape::Header;
        let picture = match &self.source {
            Source::Liked => likes_picture(shape),
            Source::Playlist(entry) | Source::Album(entry) => {
                cover(app.covers(), entry.cover.as_deref(), shape)
            }
        };
        let (name, subtitle, url) = match &self.source {
            Source::Liked => (super::liked_name(), tr("Твоя музыка", "Your music"), None),
            Source::Playlist(entry) | Source::Album(entry) => {
                (entry.name.as_str(), subtitle(entry), entry.url.clone())
            }
        };
        let play = player::page_button(app, &self.tracks, || self.play_from(0));
        let mut buttons = row![play].spacing(10).align_y(Center);
        if let Some(url) = url {
            let open = AppMessage::OpenUrl(url);
            let label = tr("Открыть в Spotify", "Open in Spotify");
            buttons = buttons.push(header_button(label, Some(open)));
        }
        row![
            picture,
            column![heading(name, 42), line(subtitle, 14, Tone::Muted), buttons,].spacing(8),
        ]
        .spacing(24)
        .align_y(Center)
        .into()
    }
}
