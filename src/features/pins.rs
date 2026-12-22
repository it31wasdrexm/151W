//! Закрепить и открепить: меню по правому клику на карточке или строке слева.
//! Закреплённое показывается только наверху, в списках плейлистов и артистов его нет.

use iced::Task;

use crate::app::{App, Message};
use crate::i18n::format_tr;
use crate::spotify::models::Entry;
use crate::storage;
use crate::ui::widgets;

pub fn toggle(app: &mut App, entry: Entry) -> Task<Message> {
    app.menu = None;
    let count = app.pins.len();
    app.pins.retain(|pin| pin.uri != entry.uri);
    let is_pinned = app.pins.len() == count;
    let text = if is_pinned {
        format_tr!("Закреплено: {}", "Pinned: {}", widgets::name(&entry))
    } else {
        format_tr!("Откреплено: {}", "Unpinned: {}", widgets::name(&entry))
    };
    if is_pinned {
        app.pins.push(entry);
    }
    match storage::pins::save(&app.pins) {
        Ok(()) => app.notify(text),
        Err(error) => app.notify(error.to_string()),
    }
}
