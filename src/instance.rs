//! Одна копия приложения на пользователя. Повторный запуск не открывает вторую,
//! а просит первую показать окно. `--quit` просит её выключиться (нужно установщику).

use std::io::Write;
use std::time::Duration;

use iced::futures::channel::mpsc::Sender;
use iced::futures::{SinkExt, Stream};
use iced::stream;
use tokio::io::{AsyncRead, AsyncReadExt};

const SHOW: u8 = b's';
const QUIT: u8 = b'q';
const READ_TIMEOUT: Duration = Duration::from_secs(1);
/// Сколько `--quit` ждёт, пока приложение остановит Soloist и выйдет.
const QUIT_ATTEMPTS: u32 = 40;
const QUIT_RETRY: Duration = Duration::from_millis(200);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    Show,
    Quit,
}

/// Просит уже запущенную копию показать окно. `false` — копии нет, мы первые.
pub fn show_running() -> bool {
    send(SHOW)
}

pub fn quit_running() {
    for _ in 0..QUIT_ATTEMPTS {
        if !send(QUIT) {
            return;
        }
        std::thread::sleep(QUIT_RETRY);
    }
}

fn send(request: u8) -> bool {
    match platform::connect() {
        Some(mut running) => {
            if let Err(error) = running.write_all(&[request]) {
                eprintln!("запущенная копия не ответила: {error}");
            }
            true
        }
        None => false,
    }
}

/// Просьбы от следующих запусков и от системы.
pub fn requests() -> impl Stream<Item = Request> + Send {
    stream::channel(4, async |mut output: Sender<Request>| {
        let mut from_system = output.clone();
        let listen = async {
            if let Err(error) = platform::listen(&mut output).await {
                eprintln!("повторный запуск не найдёт эту копию: {error}");
            }
        };
        let stop = async {
            match platform::stop_signal().await {
                // Ошибка значит, что приложение и так закрывается.
                Ok(()) => drop(from_system.send(Request::Quit).await),
                Err(error) => eprintln!("сигналы системы не слышны: {error}"),
            }
        };
        tokio::join!(listen, stop);
    })
}

/// Возвращает `false`, когда приложение закрывается.
async fn forward(mut client: impl AsyncRead + Unpin, output: &mut Sender<Request>) -> bool {
    let mut byte = [SHOW];
    // Молчание и обрыв связи считаем обычным запуском.
    let _ = tokio::time::timeout(READ_TIMEOUT, client.read(&mut byte)).await;
    let request = if byte[0] == QUIT {
        Request::Quit
    } else {
        Request::Show
    };
    output.send(request).await.is_ok()
}

#[cfg(unix)]
mod platform {
    use std::io;
    use std::os::unix::net::UnixStream;
    use std::path::PathBuf;

    use tokio::net::UnixListener;
    use tokio::signal::unix::{SignalKind, signal};

    use super::{Request, Sender, forward};
    use crate::storage::paths;

    pub fn connect() -> Option<UnixStream> {
        UnixStream::connect(socket()?).ok()
    }

    pub async fn listen(output: &mut Sender<Request>) -> io::Result<()> {
        let socket = socket().ok_or(io::ErrorKind::NotFound)?;
        if let Some(dir) = socket.parent() {
            std::fs::create_dir_all(dir)?;
        }
        // Файл мог остаться от прошлого запуска. Живой копии нет: это проверили при старте.
        match std::fs::remove_file(&socket) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
        let listener = UnixListener::bind(socket)?;
        loop {
            let (client, _) = listener.accept().await?;
            if !forward(client, output).await {
                return Ok(());
            }
        }
    }

    /// Система просит выйти: `kill`, Ctrl+C или конец сеанса. Без этого Soloist
    /// остался бы работать один.
    pub async fn stop_signal() -> io::Result<()> {
        let mut terminate = signal(SignalKind::terminate())?;
        let mut interrupt = signal(SignalKind::interrupt())?;
        let mut hangup = signal(SignalKind::hangup())?;
        tokio::select! {
            _ = terminate.recv() => {}
            _ = interrupt.recv() => {}
            _ = hangup.recv() => {}
        }
        Ok(())
    }

    /// Папка доступна только этому пользователю, чужие команды сюда не придут.
    fn socket() -> Option<PathBuf> {
        let dir = match std::env::var_os("XDG_RUNTIME_DIR") {
            Some(dir) => PathBuf::from(dir),
            None => paths::cache_dir().ok()?,
        };
        Some(dir.join("w151.sock"))
    }
}

#[cfg(windows)]
mod platform {
    use std::fs::{File, OpenOptions};
    use std::io;

    use tokio::net::windows::named_pipe::ServerOptions;

    use super::{Request, Sender, forward};

    pub fn connect() -> Option<File> {
        OpenOptions::new().write(true).open(pipe()).ok()
    }

    pub async fn listen(output: &mut Sender<Request>) -> io::Result<()> {
        let pipe = pipe();
        let mut server = ServerOptions::new()
            .first_pipe_instance(true)
            .create(&pipe)?;
        loop {
            server.connect().await?;
            // Новый канал создаём сразу, чтобы следующий запуск тоже нашёл нас.
            let client = std::mem::replace(&mut server, ServerOptions::new().create(&pipe)?);
            if !forward(client, output).await {
                return Ok(());
            }
        }
    }

    /// В Windows при выходе из системы закрываются все программы, Soloist тоже.
    pub async fn stop_signal() -> io::Result<()> {
        std::future::pending().await
    }

    /// Имя своё у каждого пользователя: каналы в Windows общие на весь компьютер.
    fn pipe() -> String {
        let user = std::env::var("USERNAME").unwrap_or_default();
        format!(r"\\.\pipe\w151-{user}")
    }
}
