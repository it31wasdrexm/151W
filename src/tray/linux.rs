//! Трей в Linux: протокол StatusNotifierItem.

use iced::futures::channel::mpsc::{self, Sender, UnboundedSender};
use iced::futures::{SinkExt, Stream, StreamExt};
use iced::stream;
use ksni::TrayMethods;
use ksni::menu::StandardItem;

use super::{Event, TOOLTIP, menu, picture};

/// В Linux значок живёт в фоновой задаче, хранить в приложении нечего.
pub struct Icon;

struct Tray {
    clicks: UnboundedSender<Event>,
}

impl Tray {
    fn send(&self, event: Event) {
        // Ошибка значит, что приложение уже закрывается.
        let _ = self.clicks.unbounded_send(event);
    }
}

impl ksni::Tray for Tray {
    fn id(&self) -> String {
        "w151".to_owned()
    }

    fn title(&self) -> String {
        TOOLTIP.to_owned()
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        self.send(Event::Show);
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        let Some(picture) = picture() else {
            return Vec::new();
        };
        let (width, height) = (picture.width() as i32, picture.height() as i32);
        // Трей ждёт порядок ARGB, а у нас RGBA.
        let data = picture
            .pixels()
            .flat_map(|pixel| {
                let [r, g, b, a] = pixel.0;
                [a, r, g, b]
            })
            .collect();
        vec![ksni::Icon {
            width,
            height,
            data,
        }]
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        let items = menu().into_iter().map(|(label, event)| {
            StandardItem {
                label: label.to_owned(),
                activate: Box::new(move |tray: &mut Self| tray.send(event)),
                ..StandardItem::default()
            }
            .into()
        });
        items.collect()
    }
}

pub fn start() -> (Icon, impl Stream<Item = Event> + Send) {
    let events = stream::channel(4, async |mut output: Sender<Event>| {
        let (clicks, mut clicked) = mpsc::unbounded();
        // Пока `_icon` жив, значок виден.
        let _icon = match (Tray { clicks }).spawn().await {
            Ok(icon) => icon,
            Err(error) => {
                eprintln!("значка в трее не будет: {error}");
                return;
            }
        };
        while let Some(event) = clicked.next().await {
            if output.send(event).await.is_err() {
                return;
            }
        }
    });
    (Icon, events)
}
