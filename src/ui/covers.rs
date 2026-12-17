//! Обложки: скачивание и готовые уменьшенные копии на диске.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use iced::Task;
use iced::widget::image::Handle;
use image::imageops::FilterType;
use image::{ImageFormat, RgbaImage};
use sha2::{Digest, Sha256};
use tokio::sync::Semaphore;

use crate::app::Message;
use crate::http;
use crate::storage::paths;

/// Помним только пути к файлам, сами картинки — в `cover_image`.
const MAX_REMEMBERED: usize = 400;
const EXTENSION: &str = "png";
const MAX_DOWNLOADS: usize = 4;
const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;
const MAX_FILE_AGE: Duration = Duration::from_secs(30 * 24 * 60 * 60);

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Shape {
    /// Квадрат 40 px в строке списка.
    Row,
    /// Квадрат 140 px на карточке.
    Card,
    /// Круг 140 px: артист.
    Avatar,
    /// Круг 32 px: аватар пользователя.
    Profile,
}

impl Shape {
    pub fn size(self) -> u32 {
        match self {
            Shape::Row => 40,
            Shape::Card | Shape::Avatar => 140,
            Shape::Profile => 32,
        }
    }

    /// Часть имени файла в кэше.
    fn name(self) -> &'static str {
        match self {
            Shape::Row => "row",
            Shape::Card => "card",
            Shape::Avatar => "avatar",
            Shape::Profile => "profile",
        }
    }

    pub fn radius(self) -> f32 {
        match self {
            Shape::Row => 5.0,
            Shape::Card => 8.0,
            Shape::Avatar => 70.0,
            Shape::Profile => 16.0,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Key {
    pub url: String,
    pub shape: Shape,
}

enum Cover {
    Loading,
    Ready(Handle),
    Failed,
}

pub struct Covers {
    covers: HashMap<Key, Cover>,
    downloads: Arc<Semaphore>,
    http: Option<reqwest::Client>,
}

impl Covers {
    pub fn new() -> Self {
        Covers {
            covers: HashMap::new(),
            downloads: Arc::new(Semaphore::new(MAX_DOWNLOADS)),
            http: http::client()
                .inspect_err(|error| eprintln!("обложки отключены: {error}"))
                .ok(),
        }
    }

    pub fn get(&self, url: &str, shape: Shape) -> Option<&Handle> {
        let key = Key {
            url: url.to_owned(),
            shape,
        };
        match self.covers.get(&key)? {
            Cover::Ready(handle) => Some(handle),
            Cover::Loading | Cover::Failed => None,
        }
    }

    /// Загружает то, что сейчас на экране, и забывает лишнее.
    pub fn request(&mut self, wanted: &HashSet<Key>) -> Task<Message> {
        let Some(http) = &self.http else {
            return Task::none();
        };
        let mut tasks = Vec::new();
        for key in wanted {
            if self.covers.contains_key(key) {
                continue;
            }
            self.covers.insert(key.clone(), Cover::Loading);
            let load = load(http.clone(), self.downloads.clone(), key.clone());
            let key = key.clone();
            tasks.push(Task::perform(load, move |result| {
                Message::CoverLoaded(key.clone(), result)
            }));
        }
        if self.covers.len() > MAX_REMEMBERED {
            self.covers
                .retain(|key, cover| matches!(cover, Cover::Loading) || wanted.contains(key));
        }
        Task::batch(tasks)
    }

    pub fn loaded(&mut self, key: Key, result: Result<Handle, String>) {
        let cover = match result {
            Ok(handle) => Cover::Ready(handle),
            Err(error) => {
                eprintln!("обложка не загрузилась: {error}");
                Cover::Failed
            }
        };
        self.covers.insert(key, cover);
    }
}

/// Готовит обложку на диске. В память она попадёт, когда появится на экране.
async fn load(
    http: reqwest::Client,
    downloads: Arc<Semaphore>,
    key: Key,
) -> Result<Handle, String> {
    let file = cache_dir()?.join(file_name(&key));
    // Чтение заранее: тогда при рисовании окно не ждёт диск.
    if tokio::fs::read(&file).await.is_ok() {
        return Ok(Handle::from_path(file));
    }
    let _permit = downloads.acquire().await.map_err(|e| e.to_string())?;
    let bytes = download(&http, &key.url).await?;
    tokio::task::spawn_blocking(move || prepare(&bytes, key.shape, &file))
        .await
        .map_err(|error| error.to_string())?
}

async fn download(http: &reqwest::Client, url: &str) -> Result<Vec<u8>, String> {
    let request = http.get(url).send().await;
    let response = request
        .and_then(|response| response.error_for_status())
        .map_err(|error| error.without_url().to_string())?;
    if response.content_length().unwrap_or(0) > MAX_FILE_BYTES {
        return Err("слишком большой файл".to_owned());
    }
    let bytes = response.bytes().await;
    bytes
        .map(Vec::from)
        .map_err(|error| error.without_url().to_string())
}

/// Уменьшает, скругляет и сохраняет обложку.
fn prepare(bytes: &[u8], shape: Shape, file: &Path) -> Result<Handle, String> {
    let picture = image::load_from_memory(bytes).map_err(|error| error.to_string())?;
    let size = shape.size();
    let mut picture = picture
        .resize_to_fill(size, size, FilterType::Triangle)
        .into_rgba8();
    round_corners(&mut picture, shape.radius());
    match save(&picture, file) {
        Ok(()) => Ok(Handle::from_path(file)),
        Err(error) => {
            // Без кэша обложка всё равно покажется, просто скачается ещё раз.
            eprintln!("обложка не сохранилась: {error}");
            Ok(Handle::from_rgba(size, size, picture.into_raw()))
        }
    }
}

/// Сначала пишем рядом и переименовываем, чтобы не оставить половину картинки.
fn save(picture: &RgbaImage, file: &Path) -> Result<(), String> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    }
    let temporary = file.with_extension("tmp");
    picture
        .save_with_format(&temporary, ImageFormat::Png)
        .map_err(|error| error.to_string())?;
    std::fs::rename(&temporary, file).map_err(|error| error.to_string())
}

/// Скругляем сами, один раз при загрузке: рисовать готовую картинку дешевле.
fn round_corners(picture: &mut RgbaImage, radius: f32) {
    let (width, height) = picture.dimensions();
    for (x, y, pixel) in picture.enumerate_pixels_mut() {
        let dx = distance_to_core(x, width, radius);
        let dy = distance_to_core(y, height, radius);
        let outside = (dx * dx + dy * dy).sqrt() - radius;
        let coverage = (0.5 - outside).clamp(0.0, 1.0);
        pixel.0[3] = (f32::from(pixel.0[3]) * coverage) as u8;
    }
}

/// Насколько центр пикселя зашёл в полосу скругления у края.
fn distance_to_core(position: u32, length: u32, radius: f32) -> f32 {
    let center = position as f32 + 0.5;
    let far_edge = length as f32 - radius;
    (radius - center).max(center - far_edge).max(0.0)
}

fn cache_dir() -> Result<PathBuf, String> {
    paths::cache_dir()
        .map(|dir| dir.join("covers"))
        .map_err(|error| error.to_string())
}

fn file_name(key: &Key) -> String {
    let hash: String = Sha256::digest(&key.url)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("{hash}-{}.{EXTENSION}", key.shape.name())
}

/// Убирает обложки старше месяца, чтобы папка не росла бесконечно, и недописанные файлы.
pub fn remove_old_files() -> Result<(), String> {
    let dir = cache_dir()?;
    if !dir.exists() {
        return Ok(());
    }
    for file in std::fs::read_dir(dir).map_err(|error| error.to_string())? {
        let file = file.map_err(|error| error.to_string())?;
        let modified = file.metadata().and_then(|data| data.modified());
        let is_old = modified.is_ok_and(|time| {
            SystemTime::now()
                .duration_since(time)
                .is_ok_and(|age| age > MAX_FILE_AGE)
        });
        let path = file.path();
        let is_cover = path
            .extension()
            .is_some_and(|extension| extension == EXTENSION);
        if is_old || !is_cover {
            std::fs::remove_file(path).map_err(|error| error.to_string())?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avatar_is_round() {
        let mut picture = RgbaImage::from_pixel(140, 140, image::Rgba([9, 9, 9, 255]));
        round_corners(&mut picture, Shape::Avatar.radius());
        assert_eq!(picture.get_pixel(0, 0).0[3], 0);
        assert_eq!(picture.get_pixel(70, 70).0[3], 255);
        assert_eq!(picture.get_pixel(70, 1).0[3], 255);
    }
}
