//! Тёмная и светлая темы. Весь внешний вид меняется здесь.

use iced::theme::{Palette, Style};
use iced::widget::{button, container, scrollable, slider, text::Style as TextStyle, text_input};
use iced::{Border, Color, Degrees, Gradient, Theme, color, gradient};

use crate::storage::settings::ThemeMode;

struct Colors {
    background: Color,
    /// Плитки, поля ввода, меню.
    surface: Color,
    hover: Color,
    border: Color,
    text: Color,
    muted: Color,
    /// То, что сейчас нельзя нажать.
    faint: Color,
    accent: Color,
    on_accent: Color,
    danger: Color,
}

const DARK: Colors = Colors {
    background: color!(0x000000),
    surface: color!(0x141414),
    hover: color!(0x232323),
    border: color!(0x2a2a2a),
    text: color!(0xffffff),
    muted: color!(0xa7a7a7),
    faint: color!(0x4d4d4d),
    accent: color!(0x8ea2ff),
    on_accent: color!(0x000000),
    danger: color!(0xff8080),
};

const LIGHT: Colors = Colors {
    background: color!(0xffffff),
    surface: color!(0xf2f2f4),
    hover: color!(0xe4e4e8),
    border: color!(0xdcdce0),
    text: color!(0x111113),
    muted: color!(0x66666e),
    faint: color!(0xb8b8be),
    accent: color!(0x4a5fe0),
    on_accent: color!(0xffffff),
    danger: color!(0xc93030),
};

const LIKES_GRADIENT: (Color, Color) = (color!(0x4b2fd6), color!(0xa9c4ff));
const RADIUS: f32 = 8.0;
const PILL: f32 = 100.0;
const SCROLLBAR_WIDTH: f32 = 6.0;

/// Цвет текста и значков.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Text,
    Muted,
    Accent,
    /// Поверх цветной картинки.
    White,
}

pub fn build(mode: ThemeMode) -> Theme {
    let colors = match mode {
        ThemeMode::Dark => &DARK,
        ThemeMode::Light => &LIGHT,
    };
    let palette = Palette {
        background: colors.background,
        text: colors.text,
        primary: colors.accent,
        success: colors.accent,
        warning: colors.accent,
        danger: colors.danger,
    };
    Theme::custom("151W", palette)
}

fn colors(theme: &Theme) -> &'static Colors {
    if is_light(theme) { &LIGHT } else { &DARK }
}

fn is_light(theme: &Theme) -> bool {
    !theme.extended_palette().is_dark
}

pub fn text(tone: Tone) -> impl Fn(&Theme) -> TextStyle {
    move |theme| {
        let colors = colors(theme);
        TextStyle {
            color: Some(match tone {
                Tone::Text => colors.text,
                Tone::Muted => colors.muted,
                Tone::Accent => colors.accent,
                Tone::White => Color::WHITE,
            }),
        }
    }
}

fn rounded(radius: f32) -> Border {
    Border {
        radius: radius.into(),
        ..Border::default()
    }
}

/// Основа окна всегда чёрная. Если менять её вместе с темой, iced перекрашивает
/// только один из двух буферов окна, и на экране остаются куски старой темы.
pub fn window(theme: &Theme) -> Style {
    Style {
        background_color: DARK.background,
        text_color: colors(theme).text,
    }
}

/// Светлый фон поверх чёрной основы. Тёмной теме он не нужен: лишняя заливка
/// замедляет прокрутку.
pub fn background(theme: &Theme) -> container::Style {
    container::Style {
        background: is_light(theme).then(|| LIGHT.background.into()),
        ..container::Style::default()
    }
}

/// Карточка настроек, строка уведомления.
pub fn surface(theme: &Theme) -> container::Style {
    container::Style::default()
        .background(colors(theme).surface)
        .border(rounded(RADIUS))
}

pub fn popup(theme: &Theme) -> container::Style {
    let colors = colors(theme);
    container::Style::default()
        .background(colors.surface)
        .border(Border {
            color: colors.border,
            width: 1.0,
            radius: RADIUS.into(),
        })
}

/// Тонкая линия между частями окна.
pub fn divider(theme: &Theme) -> container::Style {
    container::Style::default().background(colors(theme).surface)
}

pub fn menu_divider(theme: &Theme) -> container::Style {
    container::Style::default().background(colors(theme).border)
}

/// Пустое место вместо незагруженной обложки.
pub fn placeholder(radius: f32) -> impl Fn(&Theme) -> container::Style {
    move |theme| {
        container::Style::default()
            .background(colors(theme).hover)
            .border(rounded(radius))
    }
}

/// Картинка «Лайкнутых треков».
pub fn likes_cover(radius: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| {
        let (start, end) = LIKES_GRADIENT;
        let background = gradient::Linear::new(Degrees(135.0))
            .add_stop(0.0, start)
            .add_stop(1.0, end);
        container::Style::default()
            .background(Gradient::Linear(background))
            .border(rounded(radius))
    }
}

fn is_hovered(status: button::Status) -> bool {
    matches!(status, button::Status::Hovered | button::Status::Pressed)
}

/// Незаметная кнопка: строка списка, карточка, пункт меню.
pub fn flat(is_active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let colors = colors(theme);
        let background = if is_hovered(status) {
            Some(colors.hover)
        } else {
            is_active.then_some(colors.surface)
        };
        button::Style {
            background: background.map(Into::into),
            text_color: colors.text,
            border: rounded(RADIUS),
            ..button::Style::default()
        }
    }
}

/// Имя артиста в строке: обычный текст, который светлеет под мышью.
pub fn link(theme: &Theme, status: button::Status) -> button::Style {
    let colors = colors(theme);
    button::Style {
        text_color: if is_hovered(status) {
            colors.text
        } else {
            colors.muted
        },
        ..button::Style::default()
    }
}

/// Плитка и второстепенная кнопка: видны и без мыши.
pub fn tile(theme: &Theme, status: button::Status) -> button::Style {
    let colors = colors(theme);
    let background = if is_hovered(status) {
        colors.hover
    } else {
        colors.surface
    };
    button::Style {
        background: Some(background.into()),
        text_color: match status {
            button::Status::Disabled => colors.faint,
            _ => colors.text,
        },
        border: rounded(RADIUS),
        ..button::Style::default()
    }
}

/// Кнопка из одного значка, без фона.
pub fn icon(is_active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let colors = colors(theme);
        button::Style {
            text_color: match status {
                button::Status::Disabled => colors.faint,
                _ if is_active => colors.accent,
                button::Status::Active => colors.muted,
                button::Status::Hovered | button::Status::Pressed => colors.text,
            },
            ..button::Style::default()
        }
    }
}

/// Переключатель: вкладка поиска, выбор темы.
pub fn chip(is_active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let colors = colors(theme);
        let (background, text_color) = if is_active {
            (colors.text, colors.background)
        } else if is_hovered(status) {
            (colors.border, colors.text)
        } else {
            (colors.hover, colors.text)
        };
        button::Style {
            background: Some(background.into()),
            text_color,
            border: rounded(PILL),
            ..button::Style::default()
        }
    }
}

/// Главная кнопка на экране.
pub fn accent(theme: &Theme, status: button::Status) -> button::Style {
    let colors = colors(theme);
    let (background, text_color) = match status {
        button::Status::Active => (colors.accent, colors.on_accent),
        button::Status::Hovered | button::Status::Pressed => {
            (colors.accent.scale_alpha(0.85), colors.on_accent)
        }
        button::Status::Disabled => (colors.hover, colors.faint),
    };
    button::Style {
        background: Some(background.into()),
        text_color,
        border: rounded(PILL),
        ..button::Style::default()
    }
}

/// Круглая кнопка «играть» внизу.
pub fn play(theme: &Theme, status: button::Status) -> button::Style {
    let colors = colors(theme);
    let background = match status {
        button::Status::Active => colors.text,
        button::Status::Hovered | button::Status::Pressed => colors.text.scale_alpha(0.85),
        button::Status::Disabled => colors.faint,
    };
    button::Style {
        background: Some(background.into()),
        text_color: colors.background,
        border: rounded(PILL),
        ..button::Style::default()
    }
}

/// Аватар справа сверху.
pub fn avatar(theme: &Theme, status: button::Status) -> button::Style {
    let colors = colors(theme);
    let background = if is_hovered(status) {
        colors.hover
    } else {
        colors.surface
    };
    button::Style {
        background: Some(background.into()),
        text_color: colors.text,
        border: rounded(PILL),
        ..button::Style::default()
    }
}

pub fn input(radius: f32) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |theme, status| {
        let colors = colors(theme);
        let border = match status {
            text_input::Status::Focused { .. } => colors.muted,
            text_input::Status::Hovered => colors.faint,
            text_input::Status::Active | text_input::Status::Disabled => colors.border,
        };
        text_input::Style {
            background: colors.surface.into(),
            border: Border {
                color: border,
                width: 1.0,
                radius: radius.into(),
            },
            icon: colors.muted,
            placeholder: colors.muted,
            value: colors.text,
            selection: colors.accent.scale_alpha(0.4),
        }
    }
}

pub fn rail(theme: &Theme, status: slider::Status) -> slider::Style {
    let colors = colors(theme);
    let (filled, handle_radius) = match status {
        slider::Status::Active => (colors.text, 0.0),
        slider::Status::Hovered | slider::Status::Dragged => (colors.accent, 6.0),
    };
    slider::Style {
        rail: slider::Rail {
            backgrounds: (filled.into(), colors.border.into()),
            width: 4.0,
            border: rounded(2.0),
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Circle {
                radius: handle_radius,
            },
            background: colors.text.into(),
            border_width: 0.0,
            border_color: Color::TRANSPARENT,
        },
    }
}

/// Тонкая полоса прокрутки. `gap` — место между ней и содержимым.
pub fn scrollbar(gap: Option<f32>) -> scrollable::Direction {
    let bar = scrollable::Scrollbar::new()
        .width(SCROLLBAR_WIDTH)
        .scroller_width(SCROLLBAR_WIDTH);
    scrollable::Direction::Vertical(match gap {
        Some(gap) => bar.spacing(gap),
        None => bar,
    })
}

pub fn scroll(theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let colors = colors(theme);
    let is_used = !matches!(status, scrollable::Status::Active { .. });
    let mut style = scrollable::default(theme, status);
    style.vertical_rail = scrollable::Rail {
        background: None,
        border: Border::default(),
        scroller: scrollable::Scroller {
            background: if is_used { colors.faint } else { colors.border }.into(),
            border: rounded(SCROLLBAR_WIDTH / 2.0),
        },
    };
    style
}
