//! Окно настроек поверх приложения: внешний вид, аккаунт и обновления.

use iced::widget::{Column, button, center, column, container, mouse_area, opaque, row, space};
use iced::widget::{stack, text};
use iced::{Center, Element as IcedElement, Fill, Right, Size, Theme};

use super::{auth, update};
use crate::app::{App, Message};
use crate::i18n::tr;
use crate::storage::settings::{GlassMode, Language, ThemeMode};
use crate::ui::Element;
use crate::ui::glass::glass;
use crate::ui::icons::{Icon, icon};
use crate::ui::theme::{self, Tone};
use crate::ui::tiles::tiles;
use crate::ui::widgets::{heading, page, segments};

const MAX_SIZE: Size = Size::new(780.0, 640.0);
/// Свободное место между настройками и краем окна.
const MARGIN: f32 = 20.0;
const RADIUS: f32 = 40.0;
const PADDING: f32 = 14.0;
const TABS_WIDTH: f32 = 200.0;
const TABS_RADIUS: f32 = 28.0;
const TAB_HEIGHT: f32 = 40.0;
const ROW_HEIGHT: f32 = 52.0;
const CLOSE_PX: f32 = 36.0;
/// Отступ содержимого от полосы прокрутки.
const SCROLL_GAP: f32 = 12.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    General,
    Account,
    About,
}

impl Tab {
    const ALL: [Tab; 3] = [Tab::General, Tab::Account, Tab::About];

    fn label(self) -> &'static str {
        match self {
            Tab::General => tr("Основные", "General"),
            Tab::Account => tr("Аккаунт", "Account"),
            Tab::About => tr("О приложении", "About"),
        }
    }
}

pub fn view<'a>(app: &'a App, tab: Tab, window: Size) -> Element<'a> {
    let content = match tab {
        Tab::General => appearance(app),
        Tab::Account => auth::account(app),
        Tab::About => update::view(app),
    };
    let close = button(container(icon(Icon::Close, 14)).center(CLOSE_PX))
        .padding(0)
        .style(theme::flat(true, CLOSE_PX / 2.0))
        .on_press(Message::CloseSettings);
    let close = container(close).width(Fill).align_x(Right);
    let content = container(content).padding(iced::Padding::ZERO.right(SCROLL_GAP));
    let details = column![close, page(content), app.notice_view()].spacing(8);
    let panel = container(row![tabs(tab), details].spacing(18))
        .padding(PADDING)
        .width((window.width - MARGIN * 2.0).min(MAX_SIZE.width))
        .height((window.height - MARGIN * 2.0).min(MAX_SIZE.height));
    let panel = glass(panel, RADIUS).over(app.backdrop()).dimmed();
    let outside = mouse_area(center(opaque(panel))).on_press(Message::CloseSettings);
    opaque(stack![tiles(theme::dim), outside])
}

fn tabs<'a>(current: Tab) -> Element<'a> {
    let title = container(heading(tr("Настройки", "Settings"), 22)).padding([4, 14]);
    let links = Tab::ALL.map(|tab| {
        button(container(text(tab.label()).size(14)).center_y(Fill))
            .width(Fill)
            .height(TAB_HEIGHT)
            .padding([0, 14])
            .style(theme::item(tab == current))
            .on_press(Message::OpenSettings(tab))
            .into()
    });
    let quit = row![
        icon(Icon::Power, 14),
        text(tr("Выключить 151W", "Quit 151W")).size(14)
    ]
    .spacing(8)
    .align_y(Center);
    let quit = button(container(quit).center_x(Fill))
        .padding([7, 16])
        .style(theme::outlined)
        .on_press(Message::Quit);
    let content = column![
        title,
        space().height(6),
        Column::with_children(links).spacing(4),
        space::vertical(),
        quit
    ]
    .spacing(4);
    container(content)
        .padding(12)
        .width(TABS_WIDTH)
        .height(Fill)
        .style(theme::inset(TABS_RADIUS))
        .into()
}

/// Тема, стекло и язык. Нужны и до входа в аккаунт.
pub fn appearance(app: &App) -> Element<'_> {
    let settings = &app.settings;
    let theme = |label, mode| (label, settings.theme == mode, Message::SetTheme(mode));
    let glass = |label, mode| (label, settings.glass == mode, Message::SetGlass(mode));
    let language = |label, language| {
        let is_active = settings.language == language;
        (label, is_active, Message::SetLanguage(language))
    };
    let themes = segments([
        theme(tr("Чёрная", "Black"), ThemeMode::Dark),
        theme(tr("Белая", "White"), ThemeMode::Light),
    ]);
    let glass = segments([
        glass(tr("Обычное", "Regular"), GlassMode::Regular),
        glass(tr("Выкл", "Off"), GlassMode::Off),
    ]);
    let languages = segments([
        language("Русский", Language::Russian),
        language("English", Language::English),
    ]);
    let rows = column![
        setting(tr("Тема", "Theme"), themes),
        divider(),
        setting(tr("Стекло", "Glass"), glass),
        divider(),
        setting(tr("Язык", "Language"), languages),
    ];
    group(
        tr("Внешний вид", "Appearance"),
        container(rows).padding([0, 16]),
    )
}

/// Подпись и под ней блок строк.
pub fn group<'a>(
    name: &'a str,
    content: impl Into<IcedElement<'a, Message, Theme>>,
) -> Element<'a> {
    let name = text(name).size(12).style(theme::text(Tone::Muted));
    column![
        container(name).padding([0, 14]),
        container(content).width(Fill).style(theme::group),
    ]
    .spacing(6)
    .into()
}

fn setting<'a>(name: &'a str, control: Element<'a>) -> Element<'a> {
    row![text(name).size(14), space::horizontal(), control]
        .height(ROW_HEIGHT)
        .align_y(Center)
        .into()
}

fn divider<'a>() -> Element<'a> {
    container(space())
        .width(Fill)
        .height(1)
        .style(theme::divider)
        .into()
}
