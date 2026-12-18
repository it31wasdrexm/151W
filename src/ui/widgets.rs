//! Маленькие общие виджеты: строка текста, обложка, карточка, кнопки.

use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Center, Fill};

use super::cover_image::cover_image;
use super::covers::{Covers, Shape};
use super::icons::{self, Icon};
use super::theme::{self, Tone};
use super::{Element, icons::toned};
use crate::app::{Message, Route};
use crate::features::entry_menu;
use crate::i18n::tr;
use crate::spotify::models::{ArtistLink, Entry, Kind};

const CARD_PADDING: f32 = 10.0;
const TILE_WIDTH: f32 = 236.0;
const ICON_PX: u32 = 18;
const PLAY_BUTTON_PX: f32 = 52.0;
const PLAY_ICON_PX: u32 = 24;

/// Одна строка текста. Длинный текст обрезается, а не переносится.
pub fn line<'a>(content: impl text::IntoFragment<'a>, size: u32, tone: Tone) -> Element<'a> {
    let content = text(content)
        .size(size)
        .style(theme::text(tone))
        .wrapping(text::Wrapping::None);
    container(content).width(Fill).clip(true).into()
}

/// Имена артистов через запятую. Нажатие на имя открывает страницу артиста.
pub fn artist_links<'a>(artists: &'a [ArtistLink], size: u32) -> Element<'a> {
    let mut links = row![];
    for (index, artist) in artists.iter().enumerate() {
        if index > 0 {
            links = links.push(text(", ").size(size).style(theme::text(Tone::Muted)));
        }
        let name = text(artist.name.as_str())
            .size(size)
            .wrapping(text::Wrapping::None);
        let link = button(name).padding(0).style(theme::link);
        // Сообщение собирается только при нажатии: строки перерисовываются часто.
        links = links.push(if artist.id.is_some() {
            link.on_press_with(move || Message::OpenArtist(artist.clone()))
        } else {
            link
        });
    }
    container(links).width(Fill).clip(true).into()
}

/// Подпись под названием. Если своей нет, пишем, что это.
pub fn subtitle(entry: &Entry) -> &str {
    if !entry.subtitle.is_empty() {
        return &entry.subtitle;
    }
    match entry.kind {
        Kind::Artist => tr("Артист", "Artist"),
        Kind::Album => tr("Альбом", "Album"),
        Kind::Playlist => tr("Плейлист", "Playlist"),
    }
}

pub fn title<'a>(content: impl text::IntoFragment<'a>) -> Element<'a> {
    line(content, 22, Tone::Text)
}

pub fn hint<'a>(content: impl text::IntoFragment<'a>) -> Element<'a> {
    text(content)
        .size(14)
        .style(theme::text(Tone::Muted))
        .into()
}

pub fn cover<'a>(covers: &Covers, url: Option<&str>, shape: Shape) -> Element<'a> {
    let size = shape.size() as f32;
    match url.and_then(|url| covers.get(url, shape)) {
        Some(handle) => cover_image(handle.clone(), size),
        None => container("")
            .width(size)
            .height(size)
            .style(theme::placeholder(shape.radius()))
            .into(),
    }
}

/// Сердечко на цветном фоне: вместо обложки у «Лайкнутых треков».
pub fn likes_cover<'a>(size: f32, radius: f32) -> Element<'a> {
    container(toned(Icon::Heart, (size * 0.5) as u32, Tone::White))
        .center(size)
        .style(theme::likes_cover(radius))
        .into()
}

pub fn entry_shape(entry: &Entry) -> Shape {
    match entry.kind {
        Kind::Artist => Shape::Avatar,
        Kind::Album | Kind::Playlist => Shape::Card,
    }
}

/// Карточка артиста, альбома или плейлиста. Правый клик открывает меню.
pub fn card<'a>(covers: &Covers, entry: &'a Entry) -> Element<'a> {
    let shape = entry_shape(entry);
    let content = column![
        cover(covers, entry.cover.as_deref(), shape),
        column![
            line(entry.name.as_str(), 14, Tone::Text),
            line(subtitle(entry), 12, Tone::Muted),
        ]
        .spacing(3),
    ]
    .spacing(9);
    let card = button(content)
        .width(shape.size() as f32 + CARD_PADDING * 2.0)
        .padding(CARD_PADDING)
        .style(theme::flat(false))
        .on_press_with(|| Message::Open(Route::for_entry(entry)));
    entry_menu::on_right_click(card, entry)
}

pub fn cards<'a>(covers: &Covers, entries: impl IntoIterator<Item = &'a Entry>) -> Element<'a> {
    row(entries.into_iter().map(|entry| card(covers, entry)))
        .wrap()
        .into()
}

/// Плитка быстрого доступа: картинка слева, название справа.
pub fn tile<'a>(picture: Element<'a>, name: &'a str, route: Route) -> button::Button<'a, Message> {
    let content = row![picture, line(name, 14, Tone::Text)]
        .spacing(12)
        .align_y(Center);
    button(content)
        .width(TILE_WIDTH)
        .padding(8)
        .style(theme::tile)
        .on_press(Message::Open(route))
}

/// Прокрутка страницы целиком.
pub fn page<'a>(content: impl Into<Element<'a>>) -> Element<'a> {
    scrollable(content)
        .direction(theme::scrollbar(None))
        .style(theme::scroll)
        .width(Fill)
        .height(Fill)
        .into()
}

/// Место под плавающей полосой прокрутки и вокруг содержимого страницы.
pub const PAGE_PADDING: u16 = 20;

pub fn icon_button<'a>(icon: Icon, on_press: Option<Message>) -> Element<'a> {
    toggle_button(icon, false, on_press)
}

/// Кнопка-значок, которая светится, когда включена.
pub fn toggle_button<'a>(icon: Icon, is_active: bool, on_press: Option<Message>) -> Element<'a> {
    button(icons::icon(icon, ICON_PX))
        .padding(7)
        .style(theme::icon(is_active))
        .on_press_maybe(on_press)
        .into()
}

/// Большая круглая кнопка «играть» в шапке страницы.
pub fn play_button<'a>(is_playing: bool, on_press: Option<Message>) -> Element<'a> {
    let icon = if is_playing { Icon::Pause } else { Icon::Play };
    button(container(icons::icon(icon, PLAY_ICON_PX)).center(PLAY_BUTTON_PX))
        .padding(0)
        .style(theme::accent)
        .on_press_maybe(on_press)
        .into()
}

pub fn accent_button<'a>(label: &'a str, on_press: Option<Message>) -> Element<'a> {
    button(text(label).size(14))
        .padding([9, 20])
        .style(theme::accent)
        .on_press_maybe(on_press)
        .into()
}

pub fn flat_button<'a>(label: &'a str, on_press: Option<Message>) -> Element<'a> {
    button(text(label).size(14))
        .padding([9, 14])
        .style(theme::tile)
        .on_press_maybe(on_press)
        .into()
}

pub fn chip<'a>(label: &'a str, is_active: bool, on_press: Message) -> Element<'a> {
    button(text(label).size(14))
        .padding([7, 15])
        .style(theme::chip(is_active))
        .on_press(on_press)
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
