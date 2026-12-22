//! Маленькие общие виджеты: строка текста, обложка, карточка, кнопки.

use iced::widget::{button, column, container, row, scrollable, stack, text};
use iced::{Bottom, Center, Fill, Padding};

use super::cover_image::cover_image;
use super::covers::{Covers, Shape};
use super::glass::glass;
use super::icons::{self, Icon, toned};
use super::theme::{self, Tone};
use super::{BOLD_FONT, Element};
use crate::app::{Message, Route};
use crate::features::{entry_menu, playlist};
use crate::i18n::tr;
use crate::spotify::models::{ArtistLink, Entry, Kind};

const CARD_PADDING: f32 = 10.0;
const CARD_RADIUS: f32 = 28.0;
const CARD_GAP: f32 = 8.0;
const TILE_WIDTH: f32 = 272.0;
const TILE_RADIUS: f32 = 24.0;
const ICON_PX: u32 = 18;
const PLAY_BUTTON_PX: f32 = 52.0;
const PLAY_ICON_PX: u32 = 20;
const ROUND_BUTTON_PX: f32 = 44.0;
/// На этой высоте страница плавно уходит под плеер.
pub const FADE_HEIGHT: f32 = 48.0;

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

/// Название записи на текущем языке.
pub fn name(entry: &Entry) -> &str {
    match entry.kind {
        Kind::Liked => playlist::liked_name(),
        Kind::Artist | Kind::Album | Kind::Playlist => &entry.name,
    }
}

/// Подпись под названием. Если своей нет, пишем, что это.
pub fn subtitle(entry: &Entry) -> &str {
    if !entry.subtitle.is_empty() {
        return &entry.subtitle;
    }
    match entry.kind {
        Kind::Artist => tr("Артист", "Artist"),
        Kind::Album => tr("Альбом", "Album"),
        Kind::Playlist | Kind::Liked => tr("Плейлист", "Playlist"),
    }
}

pub fn title<'a>(content: impl text::IntoFragment<'a>) -> Element<'a> {
    heading(content, 24)
}

/// Жирная строка: название страницы или раздела.
pub fn heading<'a>(content: impl text::IntoFragment<'a>, size: u32) -> Element<'a> {
    let content = text(content)
        .size(size)
        .font(BOLD_FONT)
        .style(theme::text(Tone::Text))
        .wrapping(text::Wrapping::None);
    container(content).width(Fill).clip(true).into()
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
fn likes_cover<'a>(size: f32, radius: f32) -> Element<'a> {
    container(toned(Icon::Heart, (size * 0.5) as u32, Tone::White))
        .center(size)
        .style(theme::likes_cover(radius))
        .into()
}

/// Картинка «Лайкнутых треков» того же размера, что и обложка.
pub fn likes_picture<'a>(shape: Shape) -> Element<'a> {
    likes_cover(shape.size() as f32, shape.radius())
}

/// Обложка записи. У любимых треков её нет, вместо неё сердечко.
pub fn entry_cover<'a>(covers: &Covers, entry: &Entry, shape: Shape) -> Element<'a> {
    match entry.kind {
        Kind::Liked => likes_picture(shape),
        Kind::Artist | Kind::Album | Kind::Playlist => cover(covers, entry.cover.as_deref(), shape),
    }
}

pub fn entry_shape(entry: &Entry) -> Shape {
    match entry.kind {
        Kind::Artist => Shape::CardAvatar,
        Kind::Album | Kind::Playlist | Kind::Liked => Shape::Card,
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
        .spacing(2),
    ]
    .spacing(10);
    let card = button(content)
        .width(shape.size() as f32 + CARD_PADDING * 2.0)
        .padding(CARD_PADDING)
        .style(theme::bare)
        .on_press_with(|| Message::Open(Route::for_entry(entry)));
    entry_menu::on_right_click(glass(card, CARD_RADIUS).only_hovered(), entry)
}

pub fn cards<'a>(covers: &Covers, entries: impl IntoIterator<Item = &'a Entry>) -> Element<'a> {
    row(entries.into_iter().map(|entry| card(covers, entry)))
        .spacing(CARD_GAP)
        .wrap()
        .vertical_spacing(CARD_GAP)
        .into()
}

/// Плитка быстрого доступа: картинка слева, название справа.
pub fn tile<'a>(picture: Element<'a>, name: &'a str, route: Route) -> Element<'a> {
    let content = row![picture, line(name, 14, Tone::Text)]
        .spacing(14)
        .align_y(Center);
    let tile = button(content)
        .width(TILE_WIDTH)
        .padding(10)
        .style(theme::flat(false, TILE_RADIUS))
        .on_press(Message::Open(route));
    glass(tile, TILE_RADIUS).into()
}

/// Страница, низ которой плавно растворяется в фоне. Это одна полоса градиента поверх
/// страницы: нажатия и прокрутку она не перехватывает.
pub fn faded<'a>(page: impl Into<Element<'a>>) -> Element<'a> {
    let fade = container("")
        .width(Fill)
        .height(FADE_HEIGHT)
        .style(theme::fade);
    // Поля страницы не трогаем: на них лежит тень панели слева.
    let sides = Padding {
        top: 0.0,
        bottom: 0.0,
        ..PAGE_PADDING
    };
    let fade = container(fade).padding(sides).height(Fill).align_y(Bottom);
    stack![page.into(), fade].into()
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

/// Поля страницы. Снизу столько, чтобы конец страницы не остался под `faded`.
pub const PAGE_PADDING: Padding = Padding {
    top: 20.0,
    right: 24.0,
    bottom: FADE_HEIGHT + 8.0,
    left: 24.0,
};

pub fn icon_button<'a>(icon: Icon, on_press: Option<Message>) -> Element<'a> {
    toggle_button(icon, false, on_press)
}

/// Кнопка-значок, которая светится, когда включена.
pub fn toggle_button<'a>(icon: Icon, is_active: bool, on_press: Option<Message>) -> Element<'a> {
    button(icons::icon(icon, ICON_PX))
        .padding(9)
        .style(theme::icon(is_active))
        .on_press_maybe(on_press)
        .into()
}

/// Круглая стеклянная кнопка.
pub fn round_button<'a>(icon: Icon, on_press: Option<Message>) -> Element<'a> {
    let button = button(container(icons::icon(icon, ICON_PX)).center(ROUND_BUTTON_PX))
        .padding(0)
        .style(theme::flat(false, ROUND_BUTTON_PX / 2.0))
        .on_press_maybe(on_press);
    glass(button, ROUND_BUTTON_PX / 2.0).into()
}

/// Стеклянная кнопка в шапке страницы, той же высоты, что и «играть».
pub fn header_button<'a>(label: &'a str, on_press: Option<Message>) -> Element<'a> {
    let button = button(container(text(label).size(14)).center_y(PLAY_BUTTON_PX))
        .padding([0, 24])
        .style(theme::flat(false, PLAY_BUTTON_PX / 2.0))
        .on_press_maybe(on_press);
    glass(button, PLAY_BUTTON_PX / 2.0).into()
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
        .padding([8, 20])
        .style(theme::accent)
        .on_press_maybe(on_press)
        .into()
}

pub fn flat_button<'a>(label: &'a str, on_press: Option<Message>) -> Element<'a> {
    button(text(label).size(14))
        .padding([7, 16])
        .style(theme::outlined)
        .on_press_maybe(on_press)
        .into()
}

/// Переключатель: один вариант из нескольких.
pub fn segments<'a>(options: impl IntoIterator<Item = (&'a str, bool, Message)>) -> Element<'a> {
    let options = options.into_iter().map(|(label, is_active, message)| {
        button(text(label).size(14))
            .padding([6, 14])
            .style(theme::segment(is_active))
            .on_press(message)
            .into()
    });
    container(row(options))
        .padding(3)
        .style(theme::segments)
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
