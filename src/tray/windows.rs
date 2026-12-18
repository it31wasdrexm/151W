//! Трей в Windows.

use std::sync::Arc;

use iced::futures::Stream;
use iced::futures::channel::mpsc::{self, UnboundedSender};
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use super::{Event, TOOLTIP, menu as menu_items, picture};

/// Пока этот объект жив, значок виден.
pub struct Icon(#[expect(dead_code)] Option<TrayIcon>);

/// Вызывать в главном потоке: сообщения значка разбирает цикл событий окна.
pub fn start() -> (Icon, impl Stream<Item = Event> + Send) {
    let (clicks, clicked) = mpsc::unbounded();
    let icon = build(clicks)
        .inspect_err(|error| eprintln!("значка в трее не будет: {error}"))
        .ok();
    (Icon(icon), clicked)
}

fn build(clicks: UnboundedSender<Event>) -> Result<TrayIcon, Box<dyn std::error::Error>> {
    let menu = Menu::new();
    for (index, (label, _)) in menu_items().iter().enumerate() {
        menu.append(&MenuItem::with_id(index.to_string(), label, true, None))?;
    }
    let mut builder = TrayIconBuilder::new()
        .with_tooltip(TOOLTIP)
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false);
    if let Some(picture) = picture() {
        let (width, height) = picture.dimensions();
        let icon = tray_icon::Icon::from_rgba(picture.into_raw(), width, height)?;
        builder = builder.with_icon(icon);
    }
    let icon = builder.build()?;

    // Ошибка отправки значит, что приложение уже закрывается.
    let menu_clicks = clicks.clone();
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        let index = event.id.0.parse::<usize>().ok();
        if let Some((_, event)) = index.and_then(|index| menu_items().get(index).copied()) {
            let _ = menu_clicks.unbounded_send(event);
        }
    })));
    TrayIconEvent::set_event_handler(Some(move |event| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = event
        {
            let _ = clicks.unbounded_send(Event::Show);
        }
    }));
    Ok(icon)
}
