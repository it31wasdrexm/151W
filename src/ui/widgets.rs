//! Маленькие общие виджеты: строка текста, обложка, карточка, строка трека.

use iced::widget::{button, column, container, image, mouse_area, row, text};
use iced::{Center, Color, Fill};

use super::covers::{Covers, Shape};
use super::{Element, theme};
use crate::app::{Message, Route};
use crate::features::likes::Likes;
use crate::features::track_menu;
use crate::spotify::models::{Entry, Kind, Track};

pub const TRACK_ROW_HEIGHT: f32 = 52.0;
const CARD_PADDING: f32 = 8.0;

/// Одна строка текста. Длинный текст обрезается, а не переносится.
pub fn line<'a>(content: impl text::IntoFragment<'a>, size: u32, color: Color) -> Element<'a> {
    let content = text(content)
        .size(size)
        .color(color)
        .wrapping(text::Wrapping::None);
    container(content).width(Fill).clip(true).into()
}

pub fn title<'a>(content: impl text::IntoFragment<'a>) -> Element<'a> {
    line(content, 22, theme::TEXT)
}

pub fn hint<'a>(content: impl text::IntoFragment<'a>) -> Element<'a> {
    text(content).size(14).color(theme::MUTED).into()
}

pub fn cover<'a>(covers: &Covers, url: Option<&str>, shape: Shape) -> Element<'a> {
    let size = shape.size() as f32;
    match url.and_then(|url| covers.get(url, shape)) {
        Some(handle) => image(handle.clone()).width(size).height(size).into(),
        None => container("")
            .width(size)
            .height(size)
            .style(theme::placeholder(shape.radius()))
            .into(),
    }
}

pub fn entry_shape(entry: &Entry) -> Shape {
    match entry.kind {
        Kind::Artist => Shape::Avatar,
        Kind::Album | Kind::Playlist => Shape::Card,
    }
}

/// Карточка артиста, альбома или плейлиста. Правый клик закрепляет.
pub fn card<'a>(covers: &Covers, entry: &'a Entry) -> Element<'a> {
    let shape = entry_shape(entry);
    let content = column![
        cover(covers, entry.cover.as_deref(), shape),
        line(entry.name.as_str(), 14, theme::TEXT),
        line(entry.subtitle.as_str(), 12, theme::MUTED),
    ]
    .spacing(5);
    let card = button(content)
        .width(shape.size() as f32 + CARD_PADDING * 2.0)
        .padding(CARD_PADDING)
        .style(theme::flat(false))
        .on_press_with(|| Message::Open(Route::for_entry(entry)));
    mouse_area(card)
        .on_right_press(Message::TogglePin(entry.clone()))
        .into()
}

pub fn cards<'a>(covers: &Covers, entries: &'a [Entry]) -> Element<'a> {
    row(entries.iter().map(|entry| card(covers, entry)))
        .spacing(6)
        .wrap()
        .into()
}

/// Что нужно знать строке трека о приложении.
#[derive(Clone, Copy)]
pub struct TrackContext<'a> {
    pub covers: &'a Covers,
    pub likes: &'a Likes,
    pub playing_uri: Option<&'a str>,
}

pub fn track_row<'a>(
    context: TrackContext<'a>,
    track: &'a Track,
    on_play: impl Fn() -> Message + 'a,
) -> Element<'a> {
    let is_playing = context.playing_uri == Some(track.uri.as_str());
    let name_color = if is_playing {
        theme::ACCENT
    } else {
        theme::TEXT
    };
    let names = column![
        line(track.name.as_str(), 14, name_color),
        line(track.artists.as_str(), 12, theme::MUTED),
    ];
    let main = button(
        row![
            cover(context.covers, track.cover.as_deref(), Shape::Row),
            names
        ]
        .spacing(10)
        .align_y(Center),
    )
    .width(Fill)
    .padding(4)
    .style(theme::flat(false))
    .on_press_with(on_play);

    let open_menu = || Message::Menu(track_menu::Message::Open(track.clone()));
    let content = row![
        main,
        like_button(context.likes, track),
        text(clock(track.duration_ms)).size(13).color(theme::MUTED),
        icon_button("•••", Some(open_menu())),
    ]
    .spacing(8)
    .height(TRACK_ROW_HEIGHT)
    .align_y(Center);
    mouse_area(content).on_right_press(open_menu()).into()
}

fn like_button<'a>(likes: &Likes, track: &Track) -> Element<'a> {
    let is_liked = likes.is_liked(&track.uri);
    let (icon, color) = if is_liked {
        ("♥", theme::ACCENT)
    } else {
        ("♡", theme::MUTED)
    };
    let on_press = track
        .is_catalog_track()
        .then(|| Message::SetLiked(track.clone(), !is_liked));
    button(text(icon).size(17).color(color))
        .padding([2, 6])
        .style(theme::flat(false))
        .on_press_maybe(on_press)
        .into()
}

pub fn icon_button<'a>(icon: &'a str, on_press: Option<Message>) -> Element<'a> {
    button(text(icon).size(14))
        .padding([4, 8])
        .style(theme::flat(false))
        .on_press_maybe(on_press)
        .into()
}

pub fn accent_button<'a>(label: &'a str, on_press: Option<Message>) -> Element<'a> {
    button(text(label).size(14))
        .padding([8, 16])
        .style(theme::accent)
        .on_press_maybe(on_press)
        .into()
}

pub fn flat_button<'a>(label: &'a str, on_press: Option<Message>) -> Element<'a> {
    button(text(label).size(14))
        .padding([8, 12])
        .style(theme::flat(true))
        .on_press_maybe(on_press)
        .into()
}

/// Миллисекунды как `3:07`.
pub fn clock(milliseconds: u64) -> String {
    let seconds = milliseconds / 1000;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

#[cfg(test)]
mod tests {
    use super::clock;

    #[test]
    fn clock_pads_seconds() {
        assert_eq!(clock(187_900), "3:07");
        assert_eq!(clock(0), "0:00");
    }
}
