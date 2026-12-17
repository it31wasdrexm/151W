//! Тёмная тема с одним акцентным цветом. Весь внешний вид меняется здесь.

use iced::theme::Palette;
use iced::widget::{button, container};
use iced::{Border, Color, Theme, color};

pub const BACKGROUND: Color = color!(0x121318);
pub const PANEL: Color = color!(0x1a1c23);
pub const HOVER: Color = color!(0x272a34);
pub const TEXT: Color = color!(0xeceef4);
pub const MUTED: Color = color!(0x9499a8);
pub const ACCENT: Color = color!(0x8ea2ff);
pub const DANGER: Color = color!(0xff8080);

const RADIUS: f32 = 8.0;

pub fn dark() -> Theme {
    Theme::custom(
        "151W",
        Palette {
            background: BACKGROUND,
            text: TEXT,
            primary: ACCENT,
            success: ACCENT,
            warning: color!(0xffc66d),
            danger: DANGER,
        },
    )
}

pub fn panel(_: &Theme) -> container::Style {
    container::Style::default().background(PANEL)
}

pub fn notice(_: &Theme) -> container::Style {
    container::Style::default().background(HOVER)
}

pub fn dialog(_: &Theme) -> container::Style {
    container::Style::default()
        .background(PANEL)
        .border(Border {
            color: HOVER,
            width: 1.0,
            radius: RADIUS.into(),
        })
}

/// Затемнение под открытым меню.
pub fn backdrop(_: &Theme) -> container::Style {
    container::Style::default().background(Color::BLACK.scale_alpha(0.6))
}

/// Пустое место вместо незагруженной обложки.
pub fn placeholder(radius: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| {
        container::Style::default()
            .background(HOVER)
            .border(Border {
                radius: radius.into(),
                ..Border::default()
            })
    }
}

/// Незаметная кнопка: строка списка, карточка, значок.
pub fn flat(is_active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let is_hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: (is_hovered || is_active).then(|| HOVER.into()),
            text_color: match status {
                button::Status::Disabled => MUTED,
                _ => TEXT,
            },
            border: rounded(),
            ..button::Style::default()
        }
    }
}

/// Главная кнопка на экране.
pub fn accent(_: &Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Active => ACCENT,
        button::Status::Hovered | button::Status::Pressed => ACCENT.scale_alpha(0.85),
        button::Status::Disabled => HOVER,
    };
    button::Style {
        background: Some(background.into()),
        text_color: match status {
            button::Status::Disabled => MUTED,
            _ => BACKGROUND,
        },
        border: rounded(),
        ..button::Style::default()
    }
}

fn rounded() -> Border {
    Border {
        radius: RADIUS.into(),
        ..Border::default()
    }
}
