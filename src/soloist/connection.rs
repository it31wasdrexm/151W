//! Разговор с запущенным Soloist по WebSocket.

use std::time::Duration;

use iced::futures::channel::mpsc::Sender;
use iced::futures::{SinkExt, StreamExt};
use tokio::net::TcpStream;
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};

use super::{Event, Request, ServerMessage};

const CONNECT_ATTEMPTS: u32 = 60;
const CONNECT_RETRY: Duration = Duration::from_millis(250);

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

pub enum End {
    Shutdown,
    NoConnection,
}

/// Держит связь, пока её не попросят закрыть. После обрыва подключается снова.
pub async fn serve(
    address: &str,
    events: &mut Sender<Event>,
    requests: &mut mpsc::Receiver<Request>,
) -> End {
    loop {
        let connected = tokio::select! {
            socket = connect(address) => socket,
            () = wait_for_shutdown(requests) => return End::Shutdown,
        };
        let Some(socket) = connected else {
            return End::NoConnection;
        };
        if events.send(Event::Connected).await.is_err() {
            return End::Shutdown;
        }
        if let Some(end) = talk(socket, events, requests).await {
            return end;
        }
    }
}

async fn connect(address: &str) -> Option<Socket> {
    let url = format!("ws://{address}");
    for _ in 0..CONNECT_ATTEMPTS {
        tokio::time::sleep(CONNECT_RETRY).await;
        if let Ok((socket, _)) = connect_async(&url).await {
            return Some(socket);
        }
    }
    None
}

/// Команды, пришедшие без связи, теряются: выполнять их с опозданием хуже.
async fn wait_for_shutdown(requests: &mut mpsc::Receiver<Request>) {
    while let Some(Request::Send(_)) = requests.recv().await {}
}

/// `None` — связь оборвалась, можно подключиться заново.
async fn talk(
    mut socket: Socket,
    events: &mut Sender<Event>,
    requests: &mut mpsc::Receiver<Request>,
) -> Option<End> {
    loop {
        tokio::select! {
            request = requests.recv() => match request {
                Some(Request::Send(command)) => {
                    let message = Message::text(command.to_json());
                    if socket.send(message).await.is_err() {
                        return None;
                    }
                }
                Some(Request::Shutdown) | None => return Some(End::Shutdown),
            },
            message = socket.next() => match message {
                Some(Ok(Message::Text(text))) => match serde_json::from_str::<ServerMessage>(&text) {
                    Ok(ServerMessage::Other) => {}
                    Ok(message) => {
                        if events.send(Event::Message(message)).await.is_err() {
                            return Some(End::Shutdown);
                        }
                    }
                    Err(error) => eprintln!("непонятное сообщение Soloist: {error}"),
                },
                Some(Ok(_)) => {}
                Some(Err(_)) | None => return None,
            },
        }
    }
}
