//! Ответы Web API и их перевод в модели приложения.
//! Почти все поля необязательны: API в 2026 году менялся, а часть объектов приходит `null`.

use serde::Deserialize;

use super::models::{ArtistLink, Entry, Kind, Page, Profile, Track};

/// Карточке 140 px хватает картинки 300 px, строке 40 px — 64 px.
const CARD_PX: u32 = 140;
const ROW_PX: u32 = 40;
const PROFILE_PX: u32 = 32;

#[derive(Deserialize)]
#[serde(bound(deserialize = "T: Deserialize<'de>"))]
pub struct Paging<T> {
    #[serde(default = "Vec::new")]
    items: Vec<Option<T>>,
    next: Option<String>,
}

impl<T> Paging<T> {
    pub fn into_page<U>(
        self,
        offset: u32,
        limit: u32,
        convert: impl Fn(T) -> Option<U>,
    ) -> Page<U> {
        Page {
            next: self.next.map(|_| offset + limit),
            items: self
                .items
                .into_iter()
                .flatten()
                .filter_map(convert)
                .collect(),
        }
    }
}

#[derive(Deserialize)]
pub struct ApiProfile {
    id: String,
    display_name: Option<String>,
    images: Option<Vec<Image>>,
}

impl ApiProfile {
    pub fn into_profile(self) -> Profile {
        Profile {
            name: self.display_name.unwrap_or_default(),
            avatar: pick_image(self.images, PROFILE_PX),
            id: self.id,
        }
    }
}

#[derive(Deserialize)]
pub struct FollowedArtists {
    pub artists: CursorPaging,
}

#[derive(Deserialize)]
pub struct CursorPaging {
    #[serde(default)]
    pub items: Vec<Option<Artist>>,
    pub cursors: Option<Cursors>,
}

#[derive(Deserialize)]
pub struct Cursors {
    pub after: Option<String>,
}

#[derive(Deserialize)]
pub struct SavedTrack {
    pub track: Option<ApiTrack>,
}

#[derive(Deserialize)]
pub struct PlaylistItem {
    pub item: Option<ApiTrack>,
}

#[derive(Deserialize)]
pub struct SearchResponse {
    pub tracks: Option<Paging<ApiTrack>>,
    pub artists: Option<Paging<Artist>>,
    pub albums: Option<Paging<Album>>,
    pub playlists: Option<Paging<Playlist>>,
}

#[derive(Deserialize)]
pub struct Image {
    url: String,
    width: Option<u32>,
}

#[derive(Default, Deserialize)]
pub struct ExternalUrls {
    spotify: Option<String>,
}

#[derive(Deserialize)]
pub struct Artist {
    id: Option<String>,
    uri: Option<String>,
    name: Option<String>,
    images: Option<Vec<Image>>,
    #[serde(default)]
    external_urls: ExternalUrls,
}

impl Artist {
    pub fn into_entry(self) -> Option<Entry> {
        Some(Entry {
            kind: Kind::Artist,
            id: self.id?,
            uri: self.uri?,
            name: self.name.unwrap_or_default(),
            // Подпись «Артист» добавит вид: на языке, выбранном сейчас.
            subtitle: String::new(),
            cover: pick_image(self.images, CARD_PX),
            url: self.external_urls.spotify,
            owner_id: None,
            is_collaborative: false,
        })
    }
}

#[derive(Deserialize)]
pub struct Album {
    id: Option<String>,
    uri: Option<String>,
    name: Option<String>,
    release_date: Option<String>,
    artists: Option<Vec<Artist>>,
    images: Option<Vec<Image>>,
    #[serde(default)]
    external_urls: ExternalUrls,
}

impl Album {
    pub fn into_entry(self) -> Option<Entry> {
        let year = self
            .release_date
            .and_then(|date| date.split('-').next().map(str::to_owned));
        let subtitle = [Some(join_names(self.artists)), year]
            .into_iter()
            .flatten()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
        Some(Entry {
            kind: Kind::Album,
            id: self.id?,
            uri: self.uri?,
            name: self.name.unwrap_or_default(),
            subtitle,
            cover: pick_image(self.images, CARD_PX),
            url: self.external_urls.spotify,
            owner_id: None,
            is_collaborative: false,
        })
    }
}

#[derive(Deserialize)]
struct Owner {
    id: Option<String>,
    display_name: Option<String>,
}

#[derive(Deserialize)]
pub struct Playlist {
    id: Option<String>,
    uri: Option<String>,
    name: Option<String>,
    owner: Option<Owner>,
    collaborative: Option<bool>,
    images: Option<Vec<Image>>,
    #[serde(default)]
    external_urls: ExternalUrls,
}

impl Playlist {
    pub fn into_entry(self) -> Option<Entry> {
        let (owner_id, owner_name) = match self.owner {
            Some(owner) => (owner.id, owner.display_name),
            None => (None, None),
        };
        Some(Entry {
            kind: Kind::Playlist,
            id: self.id?,
            uri: self.uri?,
            name: self.name.unwrap_or_default(),
            subtitle: owner_name.unwrap_or_default(),
            cover: pick_image(self.images, CARD_PX),
            url: self.external_urls.spotify,
            owner_id,
            is_collaborative: self.collaborative.unwrap_or(false),
        })
    }
}

#[derive(Deserialize)]
pub struct ApiTrack {
    uri: Option<String>,
    name: Option<String>,
    artists: Option<Vec<Artist>>,
    album: Option<Album>,
    duration_ms: Option<u64>,
}

impl ApiTrack {
    pub fn is_by(&self, artist_id: &str) -> bool {
        let mut artists = self.artists.iter().flatten();
        artists.any(|artist| artist.id.as_deref() == Some(artist_id))
    }

    pub fn into_track(self) -> Option<Track> {
        Some(Track {
            uri: self.uri?,
            name: self.name.unwrap_or_default(),
            artists: self
                .artists
                .unwrap_or_default()
                .into_iter()
                .filter_map(|artist| {
                    Some(ArtistLink {
                        name: artist.name?,
                        id: artist.id,
                    })
                })
                .collect(),
            cover: self
                .album
                .and_then(|album| pick_image(album.images, ROW_PX)),
            duration_ms: self.duration_ms.unwrap_or(0),
        })
    }
}

fn join_names(artists: Option<Vec<Artist>>) -> String {
    artists
        .unwrap_or_default()
        .into_iter()
        .filter_map(|artist| artist.name)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Самая маленькая картинка, которой хватает по размеру; иначе первая (обычно самая большая).
fn pick_image(images: Option<Vec<Image>>, needed_px: u32) -> Option<String> {
    let images = images.unwrap_or_default();
    images
        .iter()
        .filter(|image| image.width.is_some_and(|width| width >= needed_px))
        .min_by_key(|image| image.width)
        .or(images.first())
        .map(|image| image.url.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playlist_page_skips_missing_tracks() -> Result<(), serde_json::Error> {
        let json = r#"{"next":"https://x","items":[null,{"item":null},{"item":{
            "uri":"spotify:track:1","name":"Song","duration_ms":1000,
            "artists":[{"name":"A"},{"name":"B"}],
            "album":{"images":[{"url":"big","width":640},{"url":"mid","width":300},{"url":"small","width":64}]}}}]}"#;
        let paging: Paging<PlaylistItem> = serde_json::from_str(json)?;
        let page = paging.into_page(50, 50, |item| item.item?.into_track());
        assert_eq!(page.next, Some(100));
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].artist_names(), "A, B");
        assert_eq!(page.items[0].cover.as_deref(), Some("small"));
        Ok(())
    }

    #[test]
    fn image_without_size_is_still_used() {
        let images = vec![Image {
            url: "only".to_owned(),
            width: None,
        }];
        assert_eq!(pick_image(Some(images), 140).as_deref(), Some("only"));
    }
}
