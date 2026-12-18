//! Лайки: какие треки отмечены и как отметку поменять.

use std::collections::{HashMap, HashSet};

use iced::Task;

use super::playlist;
use crate::app::{App, Message as AppMessage};
use crate::spotify::Error;
use crate::spotify::models::Track;

#[derive(Clone)]
pub enum Message {
    Checked(Vec<String>, Result<Vec<bool>, Error>),
    Saved(Track, bool, Result<(), Error>),
}

#[derive(Default)]
pub struct Likes {
    known: HashMap<String, bool>,
    /// Пока ответа нет, второй клик не принимаем: порядок запросов не гарантирован.
    saving: HashSet<String>,
}

impl Likes {
    pub fn is_liked(&self, uri: &str) -> bool {
        self.known.get(uri).copied().unwrap_or(false)
    }

    /// Забывает всё, кроме того, что сейчас сохраняется. Нужное спросим снова.
    pub fn forget(&mut self) {
        let saving = &self.saving;
        self.known.retain(|uri, _| saving.contains(uri));
        self.known.shrink_to_fit();
    }

    /// Треки из списка лайков проверять не нужно: их могли лайкнуть и на телефоне.
    pub fn remember_liked(&mut self, tracks: &[Track]) {
        for track in tracks {
            if !self.saving.contains(&track.uri) {
                self.known.insert(track.uri.clone(), true);
            }
        }
    }
}

/// Спрашивает про треки, о которых ещё ничего не известно.
pub fn check(app: &App, tracks: &[Track]) -> Task<AppMessage> {
    let uris: Vec<String> = tracks
        .iter()
        .filter(|track| track.is_catalog_track() && !app.likes.known.contains_key(&track.uri))
        .map(|track| track.uri.clone())
        .collect();
    let Some(client) = app.client.clone().filter(|_| !uris.is_empty()) else {
        return Task::none();
    };
    Task::future(async move {
        let result = client.are_liked(&uris).await;
        AppMessage::Likes(Message::Checked(uris, result))
    })
}

pub fn set(app: &mut App, track: Track, is_liked: bool) -> Task<AppMessage> {
    let Some(client) = app.client.clone() else {
        return Task::none();
    };
    if !app.likes.saving.insert(track.uri.clone()) {
        return Task::none();
    }
    app.likes.known.insert(track.uri.clone(), is_liked);
    Task::future(async move {
        let result = client.set_liked(&track.uri, is_liked).await;
        AppMessage::Likes(Message::Saved(track, is_liked, result))
    })
}

pub fn update(app: &mut App, message: Message) -> Task<AppMessage> {
    match message {
        Message::Checked(uris, Ok(liked)) => {
            for (uri, is_liked) in uris.into_iter().zip(liked) {
                app.likes.known.entry(uri).or_insert(is_liked);
            }
            Task::none()
        }
        Message::Checked(_, Err(error)) => app.fail(&error),
        Message::Saved(track, is_liked, result) => {
            app.likes.saving.remove(&track.uri);
            match result {
                Ok(()) => {
                    playlist::like_changed(app, is_liked);
                    Task::none()
                }
                Err(error) => {
                    app.likes.known.insert(track.uri, !is_liked);
                    app.fail(&error)
                }
            }
        }
    }
}
