//! Нижний плеер: что играет и управление Soloist.

mod position;
mod view;

use std::collections::HashSet;
use std::time::Duration;

use iced::{Subscription, Task};

use crate::app::{App, Message as AppMessage};
use crate::i18n::{format_tr, tr};
use crate::soloist::install::{self, Progress};
use crate::soloist::protocol::{Entity, Options, Position, Status};
use crate::soloist::{self, Command, Config, Event, Link, Request, ServerMessage, StopReason};
use crate::spotify::models::{ArtistLink, Track};
use crate::spotify::{Error, PlayRequest};
use crate::ui::covers::{Key, Shape};
use crate::ui::{Element, widgets};

pub use view::{HEIGHT, view};

const TICK: Duration = Duration::from_secs(1);

#[derive(Clone)]
pub enum Message {
    Soloist(Event),
    Play(PlayRequest),
    PlayRequested(Result<(), Error>),
    Send(Command),
    /// Пауза, если играет, иначе продолжить.
    TogglePlay,
    ToggleShuffle,
    CycleRepeat,
    SeekMoved(f64),
    SeekReleased,
    VolumeMoved(u8),
    VolumeReleased,
    Install(Progress),
    Restart,
    Tick,
}

enum Connection {
    /// Ключа нет, плеер не запускали.
    NotSet,
    /// Скачиваем Soloist, в процентах.
    Installing(u8),
    Starting,
    /// Soloist работает, но устройство ещё не выбрали в приложении Spotify.
    NotPaired,
    Ready,
    Stopped(StopReason),
}

struct NowPlaying {
    uri: String,
    name: String,
    artists: Vec<ArtistLink>,
    cover: Option<String>,
    duration_ms: u64,
}

pub struct State {
    connection: Connection,
    link: Option<Link>,
    /// Запущенный процесс. `None` — не запущен.
    running: Option<Config>,
    /// Что запустить, когда остановится текущий.
    next: Option<Config>,
    is_stopping: bool,
    /// Soloist только что скачан. Если он и такой устарел, второй раз качать незачем.
    is_fresh: bool,
    launches: u64,
    track: Option<NowPlaying>,
    status: Status,
    position: Position,
    options: Options,
    volume: u8,
    /// Куда тянут ползунок, пока его не отпустили.
    seek_target: Option<u64>,
}

impl Default for State {
    fn default() -> Self {
        State {
            connection: Connection::NotSet,
            link: None,
            running: None,
            next: None,
            is_stopping: false,
            is_fresh: false,
            launches: 0,
            track: None,
            status: Status::Idle,
            position: Position::default(),
            options: Options::default(),
            volume: 50,
            seek_target: None,
        }
    }
}

impl State {
    pub fn is_running(&self) -> bool {
        self.running.is_some()
    }

    pub fn is_playing(&self) -> bool {
        matches!(self.status, Status::Playing | Status::Buffering)
    }

    pub fn current_uri(&self) -> Option<&str> {
        self.track.as_ref().map(|track| track.uri.as_str())
    }

    pub fn wanted_covers(&self, wanted: &mut HashSet<Key>) {
        let cover = self.track.as_ref().and_then(|track| track.cover.clone());
        wanted.extend(cover.map(|url| Key {
            url,
            shape: Shape::Side,
        }));
    }

    pub fn stop(&mut self) {
        self.next = None;
        self.request_stop();
    }

    /// Два Soloist не могут делить одну папку, поэтому новый ждёт, пока выйдет старый.
    fn launch(&mut self, config: Config) {
        if self.is_running() {
            self.next = Some(config);
            self.request_stop();
        } else {
            self.running = Some(config);
            self.is_stopping = false;
            self.connection = Connection::Starting;
        }
    }

    fn request_stop(&mut self) {
        self.is_stopping = self.is_running();
        if let Some(link) = &self.link {
            // Очередь полна или процесс уже вышел: тогда придёт Stopped.
            let _ = link.try_send(Request::Shutdown);
        }
    }

    fn forget_track(&mut self) {
        self.track = None;
        self.status = Status::Idle;
        self.position = Position::default();
        self.seek_target = None;
    }

    fn set_track(&mut self, item: Option<Entity>) {
        self.track = item
            .filter(|item| !item.uri.is_empty())
            .map(|item| NowPlaying {
                name: item
                    .name()
                    .unwrap_or(tr("Без названия", "Untitled"))
                    .to_owned(),
                artists: item.creators(),
                cover: item.small_cover().map(str::to_owned),
                duration_ms: item.duration_ms(),
                uri: item.uri,
            });
        self.seek_target = None;
    }

    fn receive(&mut self, message: ServerMessage) {
        match message {
            ServerMessage::AuthState { logged_in: true } => self.connection = Connection::Ready,
            ServerMessage::AuthState { logged_in: false } => {
                self.connection = Connection::NotPaired;
                self.forget_track();
            }
            ServerMessage::PlaybackState {
                status,
                item,
                position,
                volume,
                options,
            } => {
                self.status = status.unwrap_or(Status::Idle);
                self.set_track(item);
                self.position = position.unwrap_or_default();
                self.volume = volume.unwrap_or(self.volume);
                self.options = options.unwrap_or(self.options);
            }
            ServerMessage::OptionsChanged { options } => self.options = options,
            ServerMessage::TrackChanged { item } => self.set_track(item),
            ServerMessage::PlaybackChanged { status } => self.status = status,
            ServerMessage::VolumeChanged { volume } => self.volume = volume,
            ServerMessage::PositionSync { position } => self.position = position,
            ServerMessage::Error { .. } | ServerMessage::Other => {}
        }
    }
}

/// Запускает Soloist с текущими настройками. Если его ещё нет, сначала скачивает.
pub fn start(app: &mut App) -> Task<AppMessage> {
    if matches!(app.player.connection, Connection::Installing(_)) {
        // Запустим, когда скачается.
        return Task::none();
    }
    let Some(api_key) = app.auth.soloist_key.clone() else {
        app.player.connection = Connection::NotSet;
        return Task::none();
    };
    let Some(program) = install::installed() else {
        return install(app);
    };
    app.player.launches += 1;
    app.player.launch(Config {
        program,
        api_key,
        device_name: soloist::device_name(),
        launch: app.player.launches,
    });
    Task::none()
}

fn install(app: &mut App) -> Task<AppMessage> {
    app.player.connection = Connection::Installing(0);
    Task::run(install::install(), |progress| {
        AppMessage::Player(Message::Install(progress))
    })
}

fn install_progress(app: &mut App, progress: Progress) -> Task<AppMessage> {
    match progress {
        Progress::Percent(percent) => {
            app.player.connection = Connection::Installing(percent);
            Task::none()
        }
        Progress::Done(Ok(())) => {
            app.player.is_fresh = true;
            app.player.connection = Connection::NotSet;
            // Пока качали, из аккаунта могли выйти.
            if app.client.is_some() {
                start(app)
            } else {
                Task::none()
            }
        }
        Progress::Done(Err(error)) => {
            app.player.connection = Connection::Stopped(StopReason::NotInstalled(error));
            Task::none()
        }
    }
}

/// Время на экране тикает, только когда окно открыто.
pub fn subscription(state: &State, is_visible: bool) -> Subscription<AppMessage> {
    let soloist = state.running.clone().map(|config| {
        soloist::run(config).map(|event| AppMessage::Player(Message::Soloist(event)))
    });
    let is_ticking = is_visible && state.status == Status::Playing;
    let tick =
        is_ticking.then(|| iced::time::every(TICK).map(|_| AppMessage::Player(Message::Tick)));
    Subscription::batch(soloist.into_iter().chain(tick))
}

pub fn update(app: &mut App, message: Message) -> Task<AppMessage> {
    match message {
        Message::Soloist(event) => soloist_event(app, event),
        Message::Play(request) => play(app, request),
        Message::PlayRequested(Ok(())) => Task::none(),
        Message::PlayRequested(Err(error)) => app.fail(&error),
        Message::Send(command) => send_or_notify(app, command),
        Message::TogglePlay => {
            let command = if app.player.is_playing() {
                Command::Pause
            } else {
                Command::Play
            };
            send_or_notify(app, command)
        }
        // Новый вид кнопок придёт от Soloist: так они всегда показывают правду.
        Message::ToggleShuffle => {
            let is_on = !app.player.options.shuffle;
            send_or_notify(app, Command::SetShuffle(is_on))
        }
        Message::CycleRepeat => {
            let commands = app.player.options.repeat.next().commands();
            Task::batch(commands.map(|command| send_or_notify(app, command)))
        }
        Message::SeekMoved(position) => {
            app.player.seek_target = Some(position as u64);
            Task::none()
        }
        Message::SeekReleased => match app.player.seek_target.take() {
            Some(position_ms) => {
                app.player.position = position::moved_to(position_ms, app.player.position);
                send_or_notify(app, Command::Seek { position_ms })
            }
            None => Task::none(),
        },
        Message::VolumeMoved(volume) => {
            app.player.volume = volume;
            Task::none()
        }
        Message::VolumeReleased => {
            let volume = app.player.volume;
            send_or_notify(app, Command::SetVolume(volume))
        }
        Message::Install(progress) => install_progress(app, progress),
        Message::Restart => {
            app.player.is_fresh = false;
            start(app)
        }
        // Само сообщение перерисовывает время.
        Message::Tick => Task::none(),
    }
}

fn soloist_event(app: &mut App, event: Event) -> Task<AppMessage> {
    match event {
        Event::Started(link) => {
            app.player.link = Some(link);
            if app.player.is_stopping {
                app.player.request_stop();
            }
            Task::none()
        }
        // Дальше Soloist сам пришлёт auth_state и playback_state.
        Event::Connected => Task::none(),
        Event::Message(ServerMessage::Error { message }) => {
            app.notify(format!("Soloist: {message}"))
        }
        Event::Message(message) => {
            app.player.receive(message);
            Task::none()
        }
        Event::Stopped(reason) => {
            let player = &mut app.player;
            player.running = None;
            player.link = None;
            player.is_stopping = false;
            player.forget_track();
            let is_old = reason == StopReason::Expired && !player.is_fresh;
            player.connection = Connection::Stopped(reason);
            if app.is_closing {
                return iced::exit();
            }
            // Каждая версия Soloist живёт 90 дней, обновляем её сами.
            if is_old && app.client.is_some() {
                app.player.next = None;
                return install(app);
            }
            if let Some(next) = app.player.next.take() {
                app.player.launch(next);
            }
            Task::none()
        }
    }
}

fn play(app: &mut App, request: PlayRequest) -> Task<AppMessage> {
    if request == PlayRequest::Tracks(Vec::new()) {
        return app.notify(tr(
            "Этот трек нельзя включить отсюда",
            "This track cannot be played from here",
        ));
    }
    let Some(client) = app.client.clone() else {
        return Task::none();
    };
    if let Err(problem) = send(app, Command::Activate) {
        return app.notify(problem);
    }
    Task::future(async move {
        let result = client.play(&soloist::device_name(), &request).await;
        AppMessage::Player(Message::PlayRequested(result))
    })
}

fn send_or_notify(app: &mut App, command: Command) -> Task<AppMessage> {
    match send(app, command) {
        Ok(()) => Task::none(),
        Err(problem) => app.notify(problem),
    }
}

/// Кнопка «играть» в шапке страницы. Если играет трек с этой страницы, она ставит паузу.
pub fn page_button<'a>(
    app: &App,
    tracks: &[Track],
    play: impl FnOnce() -> PlayRequest,
) -> Element<'a> {
    let current = app.player.current_uri();
    let is_here = current.is_some_and(|uri| tracks.iter().any(|track| track.uri == uri));
    let (is_playing, message) = if is_here {
        (app.player.is_playing(), Some(Message::TogglePlay))
    } else {
        (false, (!tracks.is_empty()).then(|| Message::Play(play())))
    };
    widgets::play_button(is_playing, message.map(AppMessage::Player))
}

/// Ошибка — готовый текст для пользователя.
pub fn send(app: &App, command: Command) -> Result<(), String> {
    let link = app
        .player
        .link
        .as_ref()
        .filter(|_| matches!(app.player.connection, Connection::Ready))
        .ok_or_else(|| app.player.problem())?;
    link.try_send(Request::Send(command))
        .map_err(|_| tr("Soloist не отвечает", "Soloist does not answer").to_owned())
}

impl State {
    /// Почему музыка сейчас не играет и что с этим делать.
    fn problem(&self) -> String {
        match &self.connection {
            Connection::NotSet => tr(
                "Чтобы слушать музыку, добавь ключ Soloist в настройках",
                "To listen to music, add a Soloist key in the settings",
            )
            .to_owned(),
            Connection::Installing(percent) => format_tr!(
                "Скачиваю плеер Soloist с сайта Spotify… {percent}%",
                "Downloading the Soloist player from Spotify… {percent}%"
            ),
            Connection::Starting => tr("Soloist запускается…", "Soloist is starting…").to_owned(),
            Connection::NotPaired => format_tr!(
                "Открой приложение Spotify в этой же сети и выбери устройство «{}»",
                "Open the Spotify app on the same network and choose the device \"{}\"",
                soloist::device_name()
            ),
            Connection::Ready => tr("Выбери трек", "Choose a track").to_owned(),
            Connection::Stopped(reason) => reason.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(launch: u64) -> Config {
        Config {
            program: "soloist".into(),
            api_key: "key".to_owned(),
            device_name: "151W".to_owned(),
            launch,
        }
    }

    #[test]
    fn second_launch_waits_for_the_first_to_stop() {
        let mut state = State::default();
        state.launch(config(1));
        state.launch(config(2));
        assert_eq!(state.running.as_ref().map(|c| c.launch), Some(1));
        assert_eq!(state.next.as_ref().map(|c| c.launch), Some(2));
        assert!(state.is_stopping);
    }

    #[test]
    fn stop_cancels_planned_launch() {
        let mut state = State::default();
        state.launch(config(1));
        state.launch(config(2));
        state.stop();
        assert!(state.next.is_none());
    }
}
