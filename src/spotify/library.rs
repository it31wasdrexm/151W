//! Подписки, лайки, плейлисты и альбомы.

use reqwest::Method;
use serde_json::json;

use super::dto::{
    Album, ApiProfile, ApiTrack, Artist, FollowedArtists, Paging, Playlist, PlaylistItem,
    SavedTrack,
};
use super::models::{Entry, Page, Profile, Track};
use super::{Client, Error};

const PAGE: u32 = 50;
/// Для альбомов артиста сервер отдаёт не больше десяти.
const ALBUMS_PAGE: u32 = 10;
const MAX_CHECKED_URIS: usize = 40;

impl Client {
    pub async fn profile(&self) -> Result<Profile, Error> {
        Ok(self.get::<ApiProfile>("/me", &[]).await?.into_profile())
    }

    pub async fn followed_artists(&self) -> Result<Vec<Entry>, Error> {
        let mut artists = Vec::new();
        let mut after: Option<String> = None;
        loop {
            let mut query = vec![("type", "artist".to_owned()), ("limit", PAGE.to_string())];
            if let Some(after) = &after {
                query.push(("after", after.clone()));
            }
            let page = self
                .get::<FollowedArtists>("/me/following", &query)
                .await?
                .artists;
            artists.extend(
                page.items
                    .into_iter()
                    .flatten()
                    .filter_map(|a| a.into_entry()),
            );
            let next = page.cursors.and_then(|cursors| cursors.after);
            if next.is_none() || next == after {
                return Ok(artists);
            }
            after = next;
        }
    }

    pub async fn playlists(&self) -> Result<Vec<Entry>, Error> {
        let mut playlists = Vec::new();
        let mut offset = 0;
        loop {
            let page = self
                .get::<Paging<Playlist>>("/me/playlists", &paging(offset, PAGE))
                .await?
                .into_page(offset, PAGE, Playlist::into_entry);
            playlists.extend(page.items);
            match page.next {
                Some(next) => offset = next,
                None => return Ok(playlists),
            }
        }
    }

    pub async fn liked_tracks(&self, offset: u32) -> Result<Page<Track>, Error> {
        let page: Paging<SavedTrack> = self.get("/me/tracks", &paging(offset, PAGE)).await?;
        Ok(page.into_page(offset, PAGE, |saved| saved.track?.into_track()))
    }

    pub async fn playlist_tracks(&self, id: &str, offset: u32) -> Result<Page<Track>, Error> {
        let path = format!("/playlists/{id}/items");
        let page: Paging<PlaylistItem> = self.get(&path, &paging(offset, PAGE)).await?;
        Ok(page.into_page(offset, PAGE, |item| item.item?.into_track()))
    }

    /// В треках альбома нет обложки, поэтому подставляем обложку альбома.
    pub async fn album_tracks(&self, album: &Entry, offset: u32) -> Result<Page<Track>, Error> {
        let path = format!("/albums/{}/tracks", album.id);
        let page: Paging<ApiTrack> = self.get(&path, &paging(offset, PAGE)).await?;
        Ok(page.into_page(offset, PAGE, |track| {
            let mut track = track.into_track()?;
            track.cover = album.cover.clone();
            Some(track)
        }))
    }

    /// Артист целиком: нужен ради фото, когда известны только id и имя.
    pub async fn artist(&self, id: &str) -> Result<Option<Entry>, Error> {
        let artist: Artist = self.get(&format!("/artists/{id}"), &[]).await?;
        Ok(artist.into_entry())
    }

    pub async fn artist_albums(&self, id: &str, offset: u32) -> Result<Page<Entry>, Error> {
        let mut query = paging(offset, ALBUMS_PAGE).to_vec();
        query.push(("include_groups", "album,single".to_owned()));
        let page: Paging<Album> = self.get(&format!("/artists/{id}/albums"), &query).await?;
        Ok(page.into_page(offset, ALBUMS_PAGE, Album::into_entry))
    }

    /// Ответ в том же порядке, что и `uris`.
    pub async fn are_liked(&self, uris: &[String]) -> Result<Vec<bool>, Error> {
        let mut liked = Vec::with_capacity(uris.len());
        for chunk in uris.chunks(MAX_CHECKED_URIS) {
            let query = [("uris", chunk.join(","))];
            let part: Vec<bool> = self.get("/me/library/contains", &query).await?;
            liked.extend(part);
        }
        Ok(liked)
    }

    pub async fn set_liked(&self, uri: &str, is_liked: bool) -> Result<(), Error> {
        let method = if is_liked {
            Method::PUT
        } else {
            Method::DELETE
        };
        let query = [("uris", uri.to_owned())];
        self.send(method, "/me/library", &query, None).await?;
        Ok(())
    }

    pub async fn add_to_playlist(&self, id: &str, uri: &str) -> Result<(), Error> {
        let path = format!("/playlists/{id}/items");
        let body = json!({ "uris": [uri] });
        self.send(Method::POST, &path, &[], Some(&body)).await?;
        Ok(())
    }

    /// Убирает все повторы этого трека: так работает сам метод API.
    pub async fn remove_from_playlist(&self, id: &str, uri: &str) -> Result<(), Error> {
        let path = format!("/playlists/{id}/items");
        let body = json!({ "items": [{ "uri": uri }] });
        self.send(Method::DELETE, &path, &[], Some(&body)).await?;
        Ok(())
    }
}

fn paging(offset: u32, limit: u32) -> [(&'static str, String); 2] {
    [("offset", offset.to_string()), ("limit", limit.to_string())]
}
