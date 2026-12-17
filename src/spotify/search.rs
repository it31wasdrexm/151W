//! Поиск. Сервер отдаёт не больше десяти результатов каждого вида за запрос.

use super::dto::{Album, ApiTrack, Artist, Paging, Playlist, SearchResponse};
use super::models::{Entry, Page, Track};
use super::{Client, Error};

const LIMIT: u32 = 10;
/// `offset + limit` не может быть больше тысячи.
const MAX_OFFSET: u32 = 1000 - LIMIT;

/// Страница результатов. Виды, которые не запрашивали, остаются `None`.
#[derive(Clone)]
pub struct SearchPage {
    pub tracks: Option<Page<Track>>,
    pub artists: Option<Page<Entry>>,
    pub albums: Option<Page<Entry>>,
    pub playlists: Option<Page<Entry>>,
}

impl Client {
    /// `types` — виды через запятую: `track,artist,album,playlist`.
    pub async fn search(&self, text: &str, types: &str, offset: u32) -> Result<SearchPage, Error> {
        let query = [
            ("q", text.to_owned()),
            ("type", types.to_owned()),
            ("limit", LIMIT.to_string()),
            ("offset", offset.to_string()),
        ];
        let found: SearchResponse = self.get("/search", &query).await?;
        Ok(SearchPage {
            tracks: found
                .tracks
                .map(|p| convert(p, offset, ApiTrack::into_track)),
            artists: found
                .artists
                .map(|p| convert(p, offset, Artist::into_entry)),
            albums: found.albums.map(|p| convert(p, offset, Album::into_entry)),
            playlists: found
                .playlists
                .map(|p| convert(p, offset, Playlist::into_entry)),
        })
    }
}

fn convert<T, U>(page: Paging<T>, offset: u32, into: fn(T) -> Option<U>) -> Page<U> {
    let mut page = page.into_page(offset, LIMIT, into);
    page.next = page.next.filter(|next| *next <= MAX_OFFSET);
    page
}
