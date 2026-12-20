//! Состояние приложения, маршруты и разбор сообщений.

use std::collections::HashSet;
use std::time::Duration;

use iced::widget::{column, container, image, row, space, stack, text};
use iced::{Center, Event, Fill, Size, Subscription, Task, Theme, event, window};

use crate::browser;
use crate::features::likes::{self, Likes};
use crate::features::{
    artist, auth, entry_menu, home, library, pins, player, playlist, profile, search, sidebar,
    track_menu, update,
};
use crate::i18n;
use crate::instance::{self, Request};
use crate::soloist::Command;
use crate::spotify::models::{ArtistLink, Entry, Kind, Track};
use crate::spotify::{self, Client};
use crate::storage::settings::{self, Language, Settings, ThemeMode};
use crate::tray;
use crate::ui::covers::{self, Covers};
use crate::ui::icons::Icon;
use crate::ui::track_row;
use crate::ui::widgets::icon_button;
use crate::ui::{Element, theme};

const NOTICE_TIME: Duration = Duration::from_secs(6);
/// Если Soloist завис, приложение всё равно должно выключиться.
const QUIT_TIMEOUT: Duration = Duration::from_secs(5);
/// Сколько страниц помнит кнопка «назад».
const MAX_HISTORY: usize = 30;
const WINDOW_SIZE: Size = Size::new(1100.0, 720.0);
const MIN_WINDOW_SIZE: Size = Size::new(820.0, 520.0);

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

/// Открытое меню. Одновременно бывает только одно.
#[derive(Clone)]
pub enum Menu {
    Track(track_menu::State),
    Entry(entry_menu::State),
    Profile,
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
    OpenMenu(Menu),
    CloseMenu,
    SetTheme(ThemeMode),
    SetLanguage(Language),
    WindowResized(Size),
    TogglePin(Entry),
    OpenArtist(ArtistLink),
    SetLiked(Track, bool),
    Likes(likes::Message),
    Update(update::Message),
    CoverLoaded(covers::Key, Result<image::Handle, String>),
    OpenUrl(String),
    UrlOpened(Result<(), browser::Error>),
    NoticeExpired(u64),
    WindowOpened,
    /// Окна больше нет: его память можно вернуть системе.
    WindowClosed,
    ShowWindow,
    /// Крестик: окно закрывается, музыка играет дальше.
    CloseWindow,
    Tray(tray::Event),
    Quit,
    QuitTimedOut,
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
    pub menu: Option<Menu>,
    pub pins: Vec<Entry>,
    pub likes: Likes,
    pub update: update::State,
    covers: Covers,
    /// `None` — окно закрыто, приложение работает в трее.
    window: Option<window::Id>,
    _tray: tray::Icon,
    theme: Theme,
    window_size: Size,
    notice: Option<Notice>,
    last_id: u64,
    pub is_closing: bool,
}

impl App {
    pub fn new() -> (Self, Task<Message>) {
        let settings = settings::load();
        // До трея: его меню пишется на этом языке.
        i18n::set(settings.language);
        let (tray, tray_events) = tray::start();
        let mut app = App {
            window: None,
            _tray: tray,
            theme: theme::build(settings.theme),
            window_size: WINDOW_SIZE,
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
            update: update::State::default(),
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
        let requests = Task::run(instance::requests(), |request| match request {
            Request::Show => Message::ShowWindow,
            Request::Quit => Message::Quit,
        });
        let tasks = [
            app.show_window(),
            auth::restore(),
            clean_up,
            Task::run(tray_events, Message::Tray),
            requests,
        ];
        (app, Task::batch(tasks))
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        // Тик часов только двигает время, обложки на экране от него не меняются.
        let is_tick = matches!(message, Message::Player(player::Message::Tick));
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
            Message::OpenMenu(menu) => {
                self.menu = Some(menu);
                Task::none()
            }
            Message::CloseMenu => {
                self.menu = None;
                Task::none()
            }
            Message::SetTheme(mode) => self.set_theme(mode),
            Message::SetLanguage(language) => self.set_language(language),
            Message::WindowResized(size) => {
                self.window_size = size;
                Task::none()
            }
            Message::TogglePin(entry) => pins::toggle(self, entry),
            Message::OpenArtist(link) => artist::open_link(self, link),
            Message::SetLiked(track, is_liked) => {
                self.menu = None;
                likes::set(self, track, is_liked)
            }
            Message::Likes(message) => likes::update(self, message),
            Message::Update(message) => update::update(self, message),
            Message::CoverLoaded(key, result) => {
                self.covers.loaded(key, result);
                Task::none()
            }
            Message::OpenUrl(url) => {
                self.menu = None;
                Task::perform(async move { browser::open(&url).await }, Message::UrlOpened)
            }
            Message::UrlOpened(Ok(())) => Task::none(),
            Message::UrlOpened(Err(error)) => self.notify(error.to_string()),
            Message::NoticeExpired(id) => {
                self.notice.take_if(|notice| notice.id == id);
                Task::none()
            }
            Message::WindowOpened => Task::none(),
            Message::WindowClosed => {
                crate::memory::give_back();
                Task::none()
            }
            Message::ShowWindow => self.show_window(),
            Message::CloseWindow => self.close_window(),
            Message::Tray(event) => self.tray_event(event),
            Message::Quit => self.quit(),
            Message::QuitTimedOut => iced::exit(),
        };
        if self.window.is_none() || is_tick {
            return task;
        }
        let wanted = self.wanted_covers();
        Task::batch([task, self.covers.request(&wanted)])
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            window::close_requests().map(|_| Message::CloseWindow),
            event::listen_with(window_event),
            player::subscription(&self.player, self.window.is_some()),
        ])
    }

    pub fn theme(&self, _: window::Id) -> Theme {
        self.theme.clone()
    }

    fn set_theme(&mut self, mode: ThemeMode) -> Task<Message> {
        self.settings.theme = mode;
        self.theme = theme::build(mode);
        self.save_settings()
    }

    fn set_language(&mut self, language: Language) -> Task<Message> {
        self.settings.language = language;
        i18n::set(language);
        self.save_settings()
    }

    fn save_settings(&mut self) -> Task<Message> {
        match settings::save(&self.settings) {
            Ok(()) => Task::none(),
            Err(error) => self.notify(error.to_string()),
        }
    }

    pub fn open(&mut self, route: Route) -> Task<Message> {
        self.menu = None;
        if self.route == route {
            return Task::none();
        }
        let previous = std::mem::replace(&mut self.route, route);
        self.history.push(previous);
        if self.history.len() > MAX_HISTORY {
            self.history.remove(0);
        }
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
            Route::Settings => update::check_once(self),
            Route::Home | Route::Search => Task::none(),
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

    fn show_window(&mut self) -> Task<Message> {
        if self.is_closing {
            return Task::none();
        }
        if let Some(id) = self.window {
            let attention = Some(window::UserAttention::Informational);
            return Task::batch([
                window::minimize(id, false),
                window::gain_focus(id),
                window::request_user_attention(id, attention),
            ]);
        }
        let (id, open) = window::open(window_settings());
        self.window = Some(id);
        // Страницу забыли, когда окно закрылось, поэтому загружаем её снова.
        Task::batch([open.map(|_| Message::WindowOpened), self.load_route()])
    }

    /// Без входа в аккаунт играть нечему, поэтому крестик выключает приложение совсем.
    fn close_window(&mut self) -> Task<Message> {
        if self.client.is_none() && !self.auth.is_logging_in() {
            return self.quit();
        }
        self.menu = None;
        self.free_pages();
        self.window.take().map_or_else(Task::none, window::close)
    }

    /// Пока окно закрыто, страницы не видны: держать их в памяти незачем.
    fn free_pages(&mut self) {
        self.tracks = None;
        self.artist = None;
        self.likes.forget();
        self.covers.forget_except(&HashSet::new());
    }

    fn tray_event(&mut self, event: tray::Event) -> Task<Message> {
        let command = match event {
            tray::Event::Show => return self.show_window(),
            tray::Event::Quit => return self.quit(),
            tray::Event::TogglePlay => player::Message::TogglePlay,
            tray::Event::Next => player::Message::Send(Command::Next),
            tray::Event::Previous => player::Message::Send(Command::Previous),
        };
        player::update(self, command)
    }

    /// Сначала даём Soloist сохранить свою сессию и только потом выходим.
    /// Повторная просьба (установщик шлёт `--quit`, пока мы не выйдем) ничего не меняет:
    /// выход наступит, когда Soloist остановится или выйдет время.
    fn quit(&mut self) -> Task<Message> {
        if self.is_closing {
            return Task::none();
        }
        if !self.player.is_running() {
            return iced::exit();
        }
        self.is_closing = true;
        self.player.stop();
        let close_window = self.window.take().map_or_else(Task::none, window::close);
        let timeout = Task::perform(tokio::time::sleep(QUIT_TIMEOUT), |()| Message::QuitTimedOut);
        Task::batch([close_window, timeout])
    }

    fn wanted_covers(&self) -> HashSet<covers::Key> {
        let mut wanted = HashSet::new();
        if self.client.is_none() {
            return wanted;
        }
        self.player.wanted_covers(&mut wanted);
        wanted.extend(profile::wanted_cover(self));
        sidebar::wanted_covers(self, &mut wanted);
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

    pub fn track_context(&self) -> track_row::Context<'_> {
        track_row::Context {
            covers: &self.covers,
            likes: &self.likes,
            current_uri: self.player.current_uri(),
            is_playing: self.player.is_playing(),
        }
    }

    pub fn view(&self, _: window::Id) -> Element<'_> {
        container(self.content())
            .width(Fill)
            .height(Fill)
            .style(theme::background)
            .into()
    }

    fn content(&self) -> Element<'_> {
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
            container(space())
                .width(Fill)
                .height(1)
                .style(theme::divider),
            player::view(self),
        ];
        // Окно всегда внутри stack: иначе при открытии меню списки теряют прокрутку.
        let menu = self.menu.as_ref().map(|menu| match menu {
            Menu::Track(menu) => track_menu::view(self, menu, self.window_size),
            Menu::Entry(menu) => entry_menu::view(self, menu, self.window_size),
            Menu::Profile => profile::menu(self.window_size),
        });
        stack![window].extend(menu).into()
    }

    fn top_bar(&self) -> Element<'_> {
        let back = (!self.history.is_empty()).then_some(Message::Back);
        row![
            profile::slot(icon_button(Icon::Back, back)),
            container(search::input(&self.search)).center_x(Fill),
            profile::avatar(self),
        ]
        .align_y(Center)
        .padding([10, 16])
        .into()
    }

    fn notice_view(&self) -> Element<'_> {
        let Some(notice) = &self.notice else {
            return empty();
        };
        let close = icon_button(Icon::Close, Some(Message::NoticeExpired(notice.id)));
        let content = row![text(&notice.text).size(14).width(Fill), close].align_y(Center);
        container(
            container(content)
                .padding([4, 14])
                .width(Fill)
                .style(theme::surface),
        )
        .padding([6, 12])
        .into()
    }
}

fn window_settings() -> window::Settings {
    window::Settings {
        size: WINDOW_SIZE,
        min_size: Some(MIN_WINDOW_SIZE),
        icon: crate::ui::window_icon(),
        // Закрываем сами: приложение должно узнать, что окна больше нет.
        exit_on_close_request: false,
        #[cfg(target_os = "linux")]
        platform_specific: window::settings::PlatformSpecific {
            application_id: "w151".to_owned(),
            ..Default::default()
        },
        ..window::Settings::default()
    }
}

fn window_event(event: Event, _: event::Status, _: window::Id) -> Option<Message> {
    match event {
        Event::Window(window::Event::Opened { size, .. } | window::Event::Resized(size)) => {
            Some(Message::WindowResized(size))
        }
        Event::Window(window::Event::Closed) => Some(Message::WindowClosed),
        _ => None,
    }
}

fn empty<'a>() -> Element<'a> {
    iced::widget::space().into()
}
