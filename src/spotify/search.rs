//! Поиск. Сервер отдаёт не больше десяти результатов каждого вида за запрос.

use super::dto::{Album, ApiTrack, Artist, Paging, Playlist, SearchResponse};
use super::models::{Entry, Page, Track};
use super::{Client, Error};

const LIMIT: u32 = 10;
/// `offset + limit` не может быть больше тысячи.
const MAX_OFFSET: u32 = 1000 - LIMIT;
/// В поиске по артисту попадаются чужие треки. Если после отбора осталось мало,
/// сразу просим следующую страницу, но не больше этого числа раз.
const ARTIST_REQUESTS: u32 = 3;
const ENOUGH_ARTIST_TRACKS: usize = 5;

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

    /// Треки артиста. Отдельного метода в API больше нет, поэтому ищем по имени
    /// и оставляем только те, где есть сам артист.
    pub async fn artist_tracks(&self, artist: &Entry, offset: u32) -> Result<Page<Track>, Error> {
        let text = artist_query(&artist.name);
        let mut found = Page {
            items: Vec::new(),
            next: Some(offset),
        };
        for _ in 0..ARTIST_REQUESTS {
            let Some(offset) = found.next else { break };
            let query = [
                ("q", text.clone()),
                ("type", "track".to_owned()),
                ("limit", LIMIT.to_string()),
                ("offset", offset.to_string()),
            ];
            let response: SearchResponse = self.get("/search", &query).await?;
            let page = response.tracks.map_or_else(Page::default, |page| {
                convert(page, offset, |track| {
                    track.is_by(&artist.id).then(|| track.into_track())?
                })
            });
            found.next = page.next;
            found.items.extend(page.items);
            if found.items.len() >= ENOUGH_ARTIST_TRACKS {
                break;
            }
        }
        Ok(found)
    }
}

fn artist_query(name: &str) -> String {
    format!("artist:\"{}\"", name.replace('"', ""))
}

fn convert<T, U>(page: Paging<T>, offset: u32, into: impl Fn(T) -> Option<U>) -> Page<U> {
    let mut page = page.into_page(offset, LIMIT, into);
    page.next = page.next.filter(|next| *next <= MAX_OFFSET);
    page
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_in_name_do_not_break_the_query() {
        assert_eq!(artist_query("A$AP Rocky"), "artist:\"A$AP Rocky\"");
        assert_eq!(artist_query("The \"X\""), "artist:\"The X\"");
    }
}
