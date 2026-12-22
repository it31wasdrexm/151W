//! Состояние приложения, маршруты и разбор сообщений.

use std::collections::HashSet;
use std::time::Duration;

use iced::widget::{column, container, image, row, stack, text};
use iced::{Center, Event, Fill, Padding, Size, Subscription, Task, Theme, event, window};

use crate::browser;
use crate::features::likes::{self, Likes};
use crate::features::{
    artist, auth, entry_menu, home, library, pins, player, playlist, profile, search,
    settings as settings_view, sidebar, track_menu, update,
};
use crate::i18n;
use crate::instance::{self, Request};
use crate::soloist::Command;
use crate::spotify::models::{ArtistLink, Entry, Kind, Track};
use crate::spotify::{self, Client};
use crate::storage::settings::{self, GlassMode, Language, Settings, ThemeMode};
use crate::tray;
use crate::ui::backdrop::Backdrop;
use crate::ui::covers::{self, Covers};
use crate::ui::icons::Icon;
use crate::ui::tiles::tiles;
use crate::ui::track_row;
use crate::ui::widgets::{PAGE_PADDING, faded, icon_button, round_button};
use crate::ui::{Element, theme};

const NOTICE_TIME: Duration = Duration::from_secs(6);
/// Если Soloist завис, приложение всё равно должно выключиться.
const QUIT_TIMEOUT: Duration = Duration::from_secs(5);
/// Сколько страниц помнит кнопка «назад».
const MAX_HISTORY: usize = 30;
const WINDOW_SIZE: Size = Size::new(1100.0, 720.0);
const MIN_WINDOW_SIZE: Size = Size::new(820.0, 520.0);
/// Место между заголовком окна и панелями.
const WINDOW_TOP: f32 = 10.0;
const SIDEBAR_MARGIN: f32 = 12.0;
/// Место между страницей и плеером, под плеером и по бокам от него.
const PLAYER_GAP: f32 = 4.0;
const PLAYER_BOTTOM: f32 = 12.0;
const PLAYER_MIN_MARGIN: f32 = 24.0;
/// На широком окне плеер не растягивается, а стоит по центру.
const PLAYER_MAX_WIDTH: f32 = 920.0;

#[derive(Clone, PartialEq)]
pub enum Route {
    Home,
    Search,
    Tracks(playlist::Source),
    Artist(Entry),
}

impl Route {
    pub fn for_entry(entry: &Entry) -> Self {
        match entry.kind {
            Kind::Artist => Route::Artist(entry.clone()),
            Kind::Album => Route::Tracks(playlist::Source::Album(entry.clone())),
            Kind::Playlist => Route::Tracks(playlist::Source::Playlist(entry.clone())),
            Kind::Liked => Route::Tracks(playlist::Source::Liked),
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

/// То, что открывается поверх окна.
#[derive(Clone)]
pub enum Over {
    Menu(Menu),
    Settings(settings_view::Tab),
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
    OpenSettings(settings_view::Tab),
    CloseSettings,
    /// Окно под меню или настройками снято и размыто.
    BackdropReady(Over, Option<Backdrop>),
    SetTheme(ThemeMode),
    SetGlass(GlassMode),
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
    settings_tab: Option<settings_view::Tab>,
    /// Размытое окно под меню и настройками. Нужно, только пока они открыты.
    backdrop: Option<Backdrop>,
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
        theme::set_glass(settings.glass);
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
            settings_tab: None,
            backdrop: None,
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
            Message::OpenMenu(menu) => self.open_menu(menu),
            Message::CloseMenu => {
                self.menu = None;
                Task::none()
            }
            Message::OpenSettings(tab) => self.open_settings(tab),
            Message::CloseSettings => {
                self.settings_tab = None;
                Task::none()
            }
            Message::BackdropReady(over, backdrop) => {
                self.show_over(over, backdrop);
                Task::none()
            }
            Message::SetTheme(mode) => self.set_theme(mode),
            Message::SetGlass(mode) => self.set_glass(mode),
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
        if self.menu.is_none() && self.settings_tab.is_none() {
            self.backdrop = None;
        }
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
        // На снимке осталась старая тема. Новый не сделать: на нём были бы сами настройки.
        self.backdrop = None;
        self.save_settings()
    }

    fn set_glass(&mut self, mode: GlassMode) -> Task<Message> {
        self.settings.glass = mode;
        theme::set_glass(mode);
        self.backdrop = None;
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

    pub fn open_menu(&mut self, menu: Menu) -> Task<Message> {
        self.open_over(Over::Menu(menu))
    }

    pub fn open_settings(&mut self, tab: settings_view::Tab) -> Task<Message> {
        let check = update::check_once(self);
        // Настройки открывают из меню: окно под ним уже размыто.
        let open = if self.menu.is_some() || self.settings_tab.is_some() {
            let backdrop = self.backdrop.take();
            self.show_over(Over::Settings(tab), backdrop);
            Task::none()
        } else {
            self.open_over(Over::Settings(tab))
        };
        Task::batch([check, open])
    }

    /// Сначала снимаем и размываем окно, потом показываем поверх него `over`.
    fn open_over(&mut self, over: Over) -> Task<Message> {
        let id = match (self.window, self.settings.glass) {
            (Some(id), GlassMode::Regular) => id,
            _ => {
                self.show_over(over, None);
                return Task::none();
            }
        };
        window::screenshot(id).then(move |screenshot| {
            let over = over.clone();
            Task::future(async move {
                let blur = tokio::task::spawn_blocking(move || Backdrop::new(&screenshot));
                Message::BackdropReady(over, blur.await.ok().flatten())
            })
        })
    }

    fn show_over(&mut self, over: Over, backdrop: Option<Backdrop>) {
        // Пока окно снималось, его могли закрыть, а из аккаунта — выйти.
        if self.window.is_none() || self.client.is_none() {
            return;
        }
        self.backdrop = backdrop;
        match over {
            Over::Menu(menu) => self.menu = Some(menu),
            Over::Settings(tab) => {
                self.menu = None;
                self.settings_tab = Some(tab);
            }
        }
    }

    pub fn backdrop(&self) -> Option<&Backdrop> {
        self.backdrop.as_ref()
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
        self.settings_tab = None;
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
        self.settings_tab = None;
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
        stack![tiles(theme::background), self.content()].into()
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
        };
        // Страница кончается выше плеера и растворяется перед ним: выглядит так, будто она
        // уходит под плеер, но рисовать под ним ничего не нужно.
        let content = column![
            self.top_bar(),
            faded(page),
            self.notice_view(),
            self.player_bar()
        ]
        .width(Fill)
        .height(Fill);
        let sidebar = container(sidebar::view(self)).padding(Padding {
            top: WINDOW_TOP,
            right: 0.0,
            bottom: SIDEBAR_MARGIN,
            left: SIDEBAR_MARGIN,
        });
        let window = row![sidebar, content];
        let size = self.window_size;
        let menu = self.menu.as_ref().map(|menu| match menu {
            Menu::Track(menu) => track_menu::view(self, menu, size),
            Menu::Entry(menu) => entry_menu::view(self, menu, size),
            Menu::Profile => profile::menu(size, self.backdrop()),
        });
        let settings = self
            .settings_tab
            .map(|tab| settings_view::view(self, tab, size));
        // Окно всегда внутри stack: иначе при открытии меню списки теряют прокрутку.
        stack![window].extend(menu).extend(settings).into()
    }

    fn top_bar(&self) -> Element<'_> {
        let back = (!self.history.is_empty()).then_some(Message::Back);
        row![
            profile::slot(round_button(Icon::Back, back)),
            container(search::input(&self.search)).center_x(Fill),
            profile::avatar(self),
        ]
        .spacing(12)
        .align_y(Center)
        .padding(
            Padding {
                top: WINDOW_TOP,
                ..PAGE_PADDING
            }
            .bottom(0),
        )
        .into()
    }

    fn player_bar(&self) -> Element<'_> {
        let content_width = self.window_size.width - SIDEBAR_MARGIN - sidebar::WIDTH;
        let margin = ((content_width - PLAYER_MAX_WIDTH) / 2.0).max(PLAYER_MIN_MARGIN);
        let player = container(player::view(self, content_width - margin * 2.0)).padding(Padding {
            top: PLAYER_GAP,
            right: margin,
            bottom: PLAYER_BOTTOM,
            left: margin,
        });
        // Второй слой stack рисуется позже страницы: иначе её растворение закрыло бы тень плеера.
        let place = iced::widget::space()
            .width(Fill)
            .height(PLAYER_GAP + player::HEIGHT + PLAYER_BOTTOM);
        stack![place, player].into()
    }

    pub fn notice_view(&self) -> Element<'_> {
        let Some(notice) = &self.notice else {
            return empty();
        };
        let close = icon_button(Icon::Close, Some(Message::NoticeExpired(notice.id)));
        let content = row![text(&notice.text).size(14).width(Fill), close].align_y(Center);
        container(
            container(content)
                .padding([4, 14])
                .width(Fill)
                .style(theme::group),
        )
        .padding([6, 24])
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
