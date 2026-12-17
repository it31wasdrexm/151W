//! Состояние приложения, маршруты и разбор сообщений.

use std::collections::HashSet;
use std::time::Duration;

use iced::widget::{button, column, container, image, row, rule, stack, text};
use iced::{Center, Fill, Subscription, Task, window};

use crate::browser;
use crate::features::likes::{self, Likes};
use crate::features::{
    artist, auth, home, library, pins, player, playlist, search, sidebar, track_menu,
};
use crate::spotify::models::{Entry, Kind, Track};
use crate::spotify::{self, Client};
use crate::storage::settings::{self, Settings};
use crate::ui::covers::{self, Covers};
use crate::ui::widgets::{TrackContext, icon_button};
use crate::ui::{Element, theme};

const NOTICE_TIME: Duration = Duration::from_secs(6);
/// Если Soloist завис, окно всё равно должно закрыться.
const CLOSE_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Clone, PartialEq)]
pub enum Route {
    Home,
    Search,
    Tracks(playlist::Source),
    Artist(Entry),
    Settings,
}

impl Route {
    pub fn for_entry(entry: &Entry) -> Self {
        match entry.kind {
            Kind::Artist => Route::Artist(entry.clone()),
            Kind::Album => Route::Tracks(playlist::Source::Album(entry.clone())),
            Kind::Playlist => Route::Tracks(playlist::Source::Playlist(entry.clone())),
        }
    }
}

#[derive(Clone)]
pub enum Message {
    Open(Route),
    Back,
    Auth(auth::Message),
    Library(library::Message),
    Sidebar(sidebar::Message),
    Search(search::Message),
    Tracks(playlist::Message),
    Artist(artist::Message),
    Player(player::Message),
    Menu(track_menu::Message),
    TogglePin(Entry),
    SetLiked(Track, bool),
    Likes(likes::Message),
    CoverLoaded(covers::Key, Result<image::Handle, String>),
    OpenUrl(String),
    UrlOpened(Result<(), browser::Error>),
    NoticeExpired(u64),
    CloseRequested,
    CloseTimedOut,
}

struct Notice {
    id: u64,
    text: String,
}

pub struct App {
    pub settings: Settings,
    pub client: Option<Client>,
    pub route: Route,
    history: Vec<Route>,
    pub auth: auth::State,
    pub library: library::State,
    pub sidebar: sidebar::State,
    pub search: search::State,
    pub tracks: Option<playlist::State>,
    pub artist: Option<artist::State>,
    pub player: player::State,
    pub menu: Option<Track>,
    pub pins: Vec<Entry>,
    pub likes: Likes,
    covers: Covers,
    notice: Option<Notice>,
    last_id: u64,
    pub is_closing: bool,
}

impl App {
    pub fn new() -> (Self, Task<Message>) {
        let settings = settings::load();
        let app = App {
            auth: auth::State::new(&settings),
            settings,
            client: None,
            route: Route::Home,
            history: Vec::new(),
            library: library::State::from_cache(),
            sidebar: sidebar::State::default(),
            search: search::State::default(),
            tracks: None,
            artist: None,
            player: player::State::default(),
            menu: None,
            pins: crate::storage::pins::load(),
            likes: Likes::default(),
            covers: Covers::new(),
            notice: None,
            last_id: 0,
            is_closing: false,
        };
        let clean_up = Task::future(async {
            match tokio::task::spawn_blocking(covers::remove_old_files).await {
                Ok(Ok(())) => {}
                Ok(Err(error)) => eprintln!("старые обложки не удалены: {error}"),
                Err(error) => eprintln!("старые обложки не удалены: {error}"),
            }
        })
        .discard();
        (app, Task::batch([auth::restore(), clean_up]))
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        let task = match message {
            Message::Open(route) => self.open(route),
            Message::Back => self.back(),
            Message::Auth(message) => auth::update(self, message),
            Message::Library(message) => library::update(self, message),
            Message::Sidebar(message) => sidebar::update(self, message),
            Message::Search(message) => search::update(self, message),
            Message::Tracks(message) => playlist::update(self, message),
            Message::Artist(message) => artist::update(self, message),
            Message::Player(message) => player::update(self, message),
            Message::Menu(message) => track_menu::update(self, message),
            Message::TogglePin(entry) => pins::toggle(self, entry),
            Message::SetLiked(track, is_liked) => likes::set(self, track, is_liked),
            Message::Likes(message) => likes::update(self, message),
            Message::CoverLoaded(key, result) => {
                self.covers.loaded(key, result);
                Task::none()
            }
            Message::OpenUrl(url) => {
                Task::perform(async move { browser::open(&url).await }, Message::UrlOpened)
            }
            Message::UrlOpened(Ok(())) => Task::none(),
            Message::UrlOpened(Err(error)) => self.notify(error.to_string()),
            Message::NoticeExpired(id) => {
                self.notice.take_if(|notice| notice.id == id);
                Task::none()
            }
            Message::CloseRequested => self.close(),
            Message::CloseTimedOut => iced::exit(),
        };
        let wanted = self.wanted_covers();
        Task::batch([task, self.covers.request(&wanted)])
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            window::close_requests().map(|_| Message::CloseRequested),
            player::subscription(&self.player),
        ])
    }

    fn open(&mut self, route: Route) -> Task<Message> {
        if self.route == route {
            return Task::none();
        }
        let previous = std::mem::replace(&mut self.route, route);
        self.history.push(previous);
        self.load_route()
    }

    fn back(&mut self) -> Task<Message> {
        match self.history.pop() {
            Some(route) => {
                self.route = route;
                self.load_route()
            }
            None => Task::none(),
        }
    }

    fn load_route(&mut self) -> Task<Message> {
        self.tracks = None;
        self.artist = None;
        match self.route.clone() {
            Route::Tracks(source) => playlist::open(self, source),
            Route::Artist(entry) => artist::open(self, entry),
            Route::Home | Route::Search | Route::Settings => Task::none(),
        }
    }

    /// После входа и выхода старые страницы не нужны.
    pub fn reset_pages(&mut self) {
        self.route = Route::Home;
        self.history.clear();
        self.tracks = None;
        self.artist = None;
        self.menu = None;
        self.search = search::State::default();
        self.likes = Likes::default();
    }

    /// Номер запроса: по нему отбрасываем ответы для уже закрытых страниц.
    pub fn next_id(&mut self) -> u64 {
        self.last_id += 1;
        self.last_id
    }

    pub fn notify(&mut self, text: impl Into<String>) -> Task<Message> {
        let id = self.next_id();
        self.notice = Some(Notice {
            id,
            text: text.into(),
        });
        Task::perform(tokio::time::sleep(NOTICE_TIME), move |()| {
            Message::NoticeExpired(id)
        })
    }

    pub fn fail(&mut self, error: &spotify::Error) -> Task<Message> {
        let log_out = match error {
            // Несколько запросов могут узнать об этом сразу, выйти нужно один раз.
            spotify::Error::SessionExpired if self.client.is_some() => auth::log_out(self),
            _ => Task::none(),
        };
        Task::batch([log_out, self.notify(error.to_string())])
    }

    fn close(&mut self) -> Task<Message> {
        if self.is_closing || !self.player.is_running() {
            return iced::exit();
        }
        self.is_closing = true;
        self.player.stop();
        Task::perform(tokio::time::sleep(CLOSE_TIMEOUT), |()| {
            Message::CloseTimedOut
        })
    }

    fn wanted_covers(&self) -> HashSet<covers::Key> {
        let mut wanted = HashSet::new();
        if self.client.is_none() {
            return wanted;
        }
        self.player.wanted_covers(&mut wanted);
        match &self.route {
            Route::Home => home::wanted_covers(self, &mut wanted),
            Route::Search => self.search.wanted_covers(&mut wanted),
            Route::Tracks(_) => {
                if let Some(page) = &self.tracks {
                    page.wanted_covers(&mut wanted);
                }
            }
            Route::Artist(_) => {
                if let Some(page) = &self.artist {
                    page.wanted_covers(&mut wanted);
                }
            }
            Route::Settings => {}
        }
        wanted
    }

    pub fn covers(&self) -> &Covers {
        &self.covers
    }

    pub fn track_context(&self) -> TrackContext<'_> {
        TrackContext {
            covers: &self.covers,
            likes: &self.likes,
            playing_uri: self.player.playing_uri(),
        }
    }

    pub fn view(&self) -> Element<'_> {
        if self.client.is_none() {
            return column![auth::view(self), self.notice_view()].into();
        }
        let page = match &self.route {
            Route::Home => home::view(self),
            Route::Search => search::view(self),
            Route::Tracks(_) => self.tracks.as_ref().map_or_else(empty, |p| p.view(self)),
            Route::Artist(_) => self.artist.as_ref().map_or_else(empty, |p| p.view(self)),
            Route::Settings => auth::view(self),
        };
        let content = column![self.top_bar(), page].width(Fill).height(Fill);
        let window = column![
            row![sidebar::view(self), content].height(Fill),
            self.notice_view(),
            rule::horizontal(1),
            player::view(self),
        ];
        // Окно всегда внутри stack: иначе при открытии меню списки теряют прокрутку.
        let menu = self.menu.as_ref().map(|t| track_menu::view(self, t));
        stack![window].extend(menu).into()
    }

    fn top_bar(&self) -> Element<'_> {
        let back = (!self.history.is_empty()).then_some(Message::Back);
        row![
            icon_button("←", back),
            container(search::input(&self.search)).center_x(Fill),
        ]
        .align_y(Center)
        .padding([10, 16])
        .into()
    }

    fn notice_view(&self) -> Element<'_> {
        let Some(notice) = &self.notice else {
            return empty();
        };
        let close = button(text("×"))
            .padding([0, 8])
            .style(theme::flat(false))
            .on_press(Message::NoticeExpired(notice.id));
        container(row![text(&notice.text).size(14).width(Fill), close].align_y(Center))
            .padding([8, 16])
            .width(Fill)
            .style(theme::notice)
            .into()
    }
}

fn empty<'a>() -> Element<'a> {
    iced::widget::space().into()
}
