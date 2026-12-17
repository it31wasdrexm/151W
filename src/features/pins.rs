//! Закрепить и открепить: правый клик по карточке или строке слева.

use iced::Task;

use crate::app::{App, Message};
use crate::spotify::models::Entry;
use crate::storage;

pub fn toggle(app: &mut App, entry: Entry) -> Task<Message> {
    let count = app.pins.len();
    app.pins.retain(|pin| pin.uri != entry.uri);
    let is_pinned = app.pins.len() == count;
    let text = if is_pinned {
        format!("Закреплено: {}", entry.name)
    } else {
        format!("Откреплено: {}", entry.name)
    };
    if is_pinned {
        app.pins.push(entry);
    }
    match storage::pins::save(&app.pins) {
        Ok(()) => app.notify(text),
        Err(error) => app.notify(error.to_string()),
    }
}
