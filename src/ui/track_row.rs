//! Строка трека: номер, обложка, название, лайк, длительность и меню.

use iced::widget::{button, column, container, row, text};
use iced::{Center, Fill, Right, Size, mouse};

use super::covers::{Covers, Shape};
use super::hover_cell::hover_cell;
use super::icons::{Icon, toned};
use super::menu_area::menu_area;
use super::theme::{self, Tone};
use super::widgets::{artist_links, clock, cover, line};
use super::{Element, widgets};
use crate::app::Message;
use crate::features::likes::Likes;
use crate::features::{player, track_menu};
use crate::spotify::models::Track;

pub const HEIGHT: f32 = 50.0;
const RADIUS: f32 = 18.0;
const NUMBER_WIDTH: f32 = 30.0;
const TIME_WIDTH: f32 = 42.0;
const GAP: f32 = 14.0;
/// Четыре цифры в узкое место помещаются только мелким шрифтом.
const FIRST_LONG_NUMBER: usize = 1000;

/// Что нужно знать строке о приложении.
#[derive(Clone, Copy)]
pub struct Context<'a> {
    pub covers: &'a Covers,
    pub likes: &'a Likes,
    /// Трек в плеере: играет или на паузе.
    pub current_uri: Option<&'a str>,
    pub is_playing: bool,
}

pub fn track_row<'a>(
    context: Context<'a>,
    number: usize,
    track: &'a Track,
    on_play: impl Fn() -> Message + 'a,
) -> Element<'a> {
    let is_current = context.current_uri == Some(track.uri.as_str());
    let is_playing = is_current && context.is_playing;
    let (number_tone, name_tone) = if is_current {
        (Tone::Accent, Tone::Accent)
    } else {
        (Tone::Muted, Tone::Text)
    };
    let number: Element<'a> = if is_playing {
        toned(Icon::Volume, 16, Tone::Accent).into()
    } else {
        let size = if number < FIRST_LONG_NUMBER { 14 } else { 11 };
        text(number)
            .size(size)
            .style(theme::text(number_tone))
            .into()
    };
    let names = column![
        line(track.name.as_str(), 14, name_tone),
        artist_links(&track.artists, 12),
    ]
    .spacing(2);
    let open_menu = |point| Message::Menu(track_menu::Message::Open(track.clone(), point));
    let dots = container(toned(Icon::Dots, 22, Tone::Text)).padding([9, 0]);
    let time = text(clock(track.duration_ms))
        .size(14)
        .style(theme::text(Tone::Muted));

    let details = row![
        cover(context.covers, track.cover.as_deref(), Shape::Row),
        names,
        like_button(context.likes, track),
        container(time).width(TIME_WIDTH).align_x(Right),
        menu_area(dots, mouse::Button::Left, open_menu),
    ]
    .spacing(GAP)
    .align_y(Center);
    let content = row![number_or_play(number, is_playing), details]
        .height(Fill)
        .align_y(Center);
    let row = button(content)
        .width(Fill)
        .height(HEIGHT)
        .padding([0, 14])
        .style(theme::flat(false, RADIUS))
        .on_press_with(move || {
            // Нажатие на текущий трек ставит его на паузу, а не начинает сначала.
            if is_current {
                Message::Player(player::Message::TogglePlay)
            } else {
                on_play()
            }
        });

    menu_area(row, mouse::Button::Right, open_menu)
}

fn number_or_play<'a>(number: Element<'a>, is_playing: bool) -> Element<'a> {
    let icon = if is_playing { Icon::Pause } else { Icon::Play };
    let cell = |content| container(content).width(NUMBER_WIDTH).center_y(HEIGHT);
    let play: Element<'a> = toned(icon, 18, Tone::Text).into();
    hover_cell(cell(number), cell(play), Size::new(NUMBER_WIDTH, HEIGHT))
}

fn like_button<'a>(likes: &Likes, track: &Track) -> Element<'a> {
    let is_liked = likes.is_liked(&track.uri);
    let icon = if is_liked {
        Icon::Heart
    } else {
        Icon::HeartOutline
    };
    let on_press = track
        .is_catalog_track()
        .then(|| Message::SetLiked(track.clone(), !is_liked));
    widgets::toggle_button(icon, is_liked, on_press)
}
