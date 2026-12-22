//! Тёмная и светлая темы. Весь внешний вид меняется здесь.

use std::sync::atomic::{AtomicBool, Ordering};

use iced::theme::{Palette, Style};
use iced::widget::{button, container, scrollable, slider, text::Style as TextStyle, text_input};
use iced::{Border, Color, Degrees, Gradient, Theme, color, gradient};

use super::shadow::Shadow;
use crate::storage::settings::{GlassMode, ThemeMode};

struct Colors {
    background: Color,
    text: Color,
    muted: Color,
    /// То, что сейчас нельзя нажать.
    faint: Color,
    /// Заливка главных кнопок.
    accent: Color,
    /// Текст и значки: на белом фоне сам акцент читается плохо.
    accent_text: Color,
    on_accent: Color,
    danger: Color,
    /// Строка под мышью. Этот и следующие цвета полупрозрачные: лежат поверх стекла.
    hover: Color,
    /// Открытая страница, выбранный вариант.
    active: Color,
    /// Группа настроек, поле ввода, переключатель.
    group: Color,
    line: Color,
    /// Незаполненная часть ползунка.
    rail: Color,
    glass: Color,
    glass_border: Color,
    /// Блик сверху-слева и снизу-справа.
    shine: (Color, Color),
    /// Заливка поверх размытого окна.
    glass_tint: Color,
    shadow: Option<Shadow>,
}

const DARK: Colors = Colors {
    background: color!(0x000000),
    text: color!(0xffffff),
    muted: color!(0xb3b3b3),
    faint: color!(0x4d4d4d),
    accent: color!(0x8ea2ff),
    accent_text: color!(0x8ea2ff),
    on_accent: color!(0x000000),
    danger: color!(0xff8080),
    hover: color!(0xffffff, 0.12),
    active: color!(0xffffff, 0.14),
    group: color!(0xffffff, 0.07),
    line: color!(0xffffff, 0.1),
    rail: color!(0xffffff, 0.22),
    // Белый 8% на чёрном: готовый непрозрачный цвет рисуется быстрее.
    glass: color!(0x141414),
    glass_border: color!(0x303030),
    shine: (color!(0x686868), color!(0x393939)),
    glass_tint: color!(0x1e1e22, 0.6),
    // Тень на чёрном не видна.
    shadow: None,
};

const LIGHT: Colors = Colors {
    background: color!(0xffffff),
    text: color!(0x111111),
    muted: color!(0x585858),
    faint: color!(0xb8b8b8),
    accent: color!(0x8ea2ff),
    accent_text: color!(0x4a5fe0),
    on_accent: color!(0x000000),
    danger: color!(0xc93030),
    hover: color!(0x000000, 0.1),
    active: color!(0x000000, 0.14),
    group: color!(0x000000, 0.05),
    line: color!(0x000000, 0.08),
    rail: color!(0x000000, 0.22),
    glass: color!(0xffffff),
    glass_border: color!(0xebebeb),
    shine: (color!(0xffffff), color!(0xf3f3f3)),
    glass_tint: color!(0xffffff, 0.6),
    shadow: Some(Shadow {
        offset: 12.0,
        blur: 34.0,
        alpha: 0.14,
    }),
};

/// Из чего рисуется стекло. Без бликов и тени — плоская панель с рамкой.
pub struct GlassColors {
    pub fill: Color,
    pub border: Color,
    pub shine: Option<(Color, Color)>,
    pub shadow: Option<Shadow>,
}

/// Режим один на всё приложение, как язык: так его не нужно передавать в каждую панель.
static IS_GLASS_ON: AtomicBool = AtomicBool::new(true);

pub fn set_glass(mode: GlassMode) {
    IS_GLASS_ON.store(mode == GlassMode::Regular, Ordering::Relaxed);
}

pub fn glass_colors(theme: &Theme) -> GlassColors {
    let colors = colors(theme);
    let is_on = IS_GLASS_ON.load(Ordering::Relaxed);
    GlassColors {
        fill: colors.glass,
        border: colors.glass_border,
        shine: is_on.then_some(colors.shine),
        shadow: colors.shadow.filter(|_| is_on),
    }
}

pub fn glass_tint(theme: &Theme) -> Color {
    colors(theme).glass_tint
}

const LIKES_GRADIENT: (Color, Color) = (color!(0x4b2fd6), color!(0xa9c4ff));
/// Строка панели слева, пункт меню.
const ITEM_RADIUS: f32 = 16.0;
const GROUP_RADIUS: f32 = 22.0;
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
                Tone::Accent => colors.accent_text,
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
pub fn background(theme: &Theme) -> Color {
    if is_light(theme) {
        LIGHT.background
    } else {
        Color::TRANSPARENT
    }
}

/// Переход от страницы к фону окна, сверху вниз.
pub fn fade(theme: &Theme) -> container::Style {
    let background = colors(theme).background;
    let gradient = gradient::Linear::new(Degrees(180.0))
        .add_stop(0.0, background.scale_alpha(0.0))
        .add_stop(1.0, background);
    container::Style::default().background(Gradient::Linear(gradient))
}

/// Группа строк в настройках, строка уведомления.
pub fn group(theme: &Theme) -> container::Style {
    container::Style::default()
        .background(colors(theme).group)
        .border(rounded(GROUP_RADIUS))
}

/// Панель разделов внутри настроек: цвета самого окна.
pub fn inset(radius: f32) -> impl Fn(&Theme) -> container::Style {
    move |theme| {
        container::Style::default()
            .background(colors(theme).background)
            .border(rounded(radius))
    }
}

/// Дорожка переключателя.
pub fn segments(theme: &Theme) -> container::Style {
    container::Style::default()
        .background(colors(theme).group)
        .border(rounded(PILL))
}

/// Затемнение окна под настройками. На белом хватает слабого.
pub fn dim(theme: &Theme) -> Color {
    Color::BLACK.scale_alpha(if is_light(theme) { 0.2 } else { 0.45 })
}

/// Светлое кольцо вокруг аватара.
pub fn avatar_ring(theme: &Theme) -> container::Style {
    container::Style::default().border(Border {
        color: if is_light(theme) {
            Color::WHITE
        } else {
            colors(theme).text.scale_alpha(0.45)
        },
        width: 2.0,
        radius: PILL.into(),
    })
}

/// Тонкая линия между пунктами.
pub fn divider(theme: &Theme) -> container::Style {
    container::Style::default().background(colors(theme).line)
}

/// Пустое место вместо незагруженной обложки.
pub fn placeholder(radius: f32) -> impl Fn(&Theme) -> container::Style {
    move |theme| {
        container::Style::default()
            .background(colors(theme).active)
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
pub fn flat(is_active: bool, radius: f32) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let colors = colors(theme);
        let background = if is_active {
            Some(colors.active)
        } else {
            is_hovered(status).then_some(colors.hover)
        };
        button::Style {
            background: background.map(Into::into),
            text_color: match status {
                button::Status::Disabled => colors.faint,
                _ => colors.text,
            },
            border: rounded(radius),
            ..button::Style::default()
        }
    }
}

/// Пункт меню и строка панели слева.
pub fn item(is_active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    flat(is_active, ITEM_RADIUS)
}

/// Содержимое карточки: стекло под ней рисует `Glass`.
pub fn bare(theme: &Theme, _: button::Status) -> button::Style {
    button::Style {
        text_color: colors(theme).text,
        ..button::Style::default()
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

/// Второстепенная кнопка с рамкой.
pub fn outlined(theme: &Theme, status: button::Status) -> button::Style {
    let colors = colors(theme);
    button::Style {
        background: Some(
            if is_hovered(status) {
                colors.active
            } else {
                colors.group
            }
            .into(),
        ),
        text_color: match status {
            button::Status::Disabled => colors.faint,
            _ => colors.text,
        },
        border: Border {
            color: colors.active,
            width: 1.0,
            radius: PILL.into(),
        },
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
                _ if is_active => colors.accent_text,
                button::Status::Active => colors.text,
                button::Status::Hovered | button::Status::Pressed => colors.muted,
            },
            ..button::Style::default()
        }
    }
}

/// Вариант переключателя: вкладка поиска, выбор темы.
pub fn segment(is_active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let colors = colors(theme);
        let background = if is_active {
            Some(colors.rail)
        } else {
            is_hovered(status).then_some(colors.group)
        };
        button::Style {
            background: background.map(Into::into),
            text_color: colors.text,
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
        button::Status::Disabled => (colors.active, colors.faint),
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

/// Поле поиска: стекло вокруг него рисует `Glass`.
pub fn bare_input(theme: &Theme, _: text_input::Status) -> text_input::Style {
    let colors = colors(theme);
    text_input::Style {
        background: Color::TRANSPARENT.into(),
        border: Border::default(),
        icon: colors.text,
        placeholder: colors.muted,
        value: colors.text,
        selection: colors.accent.scale_alpha(0.4),
    }
}

pub fn input(radius: f32) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |theme, status| {
        let colors = colors(theme);
        let border = match status {
            text_input::Status::Focused { .. } => colors.muted,
            text_input::Status::Hovered => colors.rail,
            text_input::Status::Active | text_input::Status::Disabled => colors.line,
        };
        text_input::Style {
            background: colors.group.into(),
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
        slider::Status::Hovered | slider::Status::Dragged => (colors.accent_text, 6.0),
    };
    slider::Style {
        rail: slider::Rail {
            backgrounds: (filled.into(), colors.rail.into()),
            width: 5.0,
            border: rounded(2.5),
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
            background: if is_used { colors.faint } else { colors.rail }.into(),
            border: rounded(SCROLLBAR_WIDTH / 2.0),
        },
    };
    style
}
