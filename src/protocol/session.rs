use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::io;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::net::UdpSocket;
use tokio::sync::{Mutex as AsyncMutex, broadcast, oneshot};
use tokio::time::{interval, timeout};

use super::catalog::is_phantom_path;
use super::codec::{MAX_PACKET_SIZE, OscArgument, OscCodecError, OscMessage};
use super::commands;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum X32Error {
    Io(String),
    Codec(String),
    Timeout,
    Disconnected,
    UnexpectedReply { expected: String, actual: String },
}

impl fmt::Display for X32Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "X32 network error: {error}"),
            Self::Codec(error) => write!(f, "X32 protocol error: {error}"),
            Self::Timeout => write!(f, "X32 request timed out"),
            Self::Disconnected => write!(f, "X32 session disconnected"),
            Self::UnexpectedReply { expected, actual } => {
                write!(f, "expected X32 reply '{expected}', received '{actual}'")
            }
        }
    }
}

impl std::error::Error for X32Error {}

impl From<io::Error> for X32Error {
    fn from(value: io::Error) -> Self {
        Self::Io(value.to_string())
    }
}

impl From<OscCodecError> for X32Error {
    fn from(value: OscCodecError) -> Self {
        Self::Codec(value.to_string())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum X32Event {
    Message(OscMessage),
    MalformedPacket(String),
    Disconnected(String),
}

type PendingReply = oneshot::Sender<Result<OscMessage, X32Error>>;

#[derive(Debug)]
pub struct X32Session {
    socket: Arc<UdpSocket>,
    target: SocketAddr,
    pending: Arc<Mutex<HashMap<String, VecDeque<PendingReply>>>>,
    events: broadcast::Sender<X32Event>,
    running: AtomicBool,
    request_timeout: Duration,
    write_lock: AsyncMutex<()>,
}

impl X32Session {
    pub async fn connect(target: SocketAddr) -> Result<Arc<Self>, X32Error> {
        let bind = if target.is_ipv4() {
            "0.0.0.0:0"
        } else {
            "[::]:0"
        };
        let socket = UdpSocket::bind(bind).await?;
        socket.connect(target).await?;
        let (events, _) = broadcast::channel(4096);
        Ok(Arc::new(Self {
            socket: Arc::new(socket),
            target,
            pending: Arc::new(Mutex::new(HashMap::new())),
            events,
            running: AtomicBool::new(false),
            request_timeout: Duration::from_millis(750),
            write_lock: AsyncMutex::new(()),
        }))
    }

    pub fn target(&self) -> SocketAddr {
        self.target
    }

    pub fn with_request_timeout(mut self, duration: Duration) -> Self {
        self.request_timeout = duration;
        self
    }

    pub fn subscribe_events(&self) -> broadcast::Receiver<X32Event> {
        self.events.subscribe()
    }

    pub fn start(self: &Arc<Self>) -> Result<(), X32Error> {
        if self.running.swap(true, Ordering::AcqRel) {
            return Ok(());
        }
        let session = Arc::clone(self);
        tokio::spawn(async move { session.receive_loop().await });
        let session = Arc::clone(self);
        tokio::spawn(async move { session.renew_loop().await });
        Ok(())
    }

    pub async fn get(&self, path: &str) -> Result<Vec<OscArgument>, X32Error> {
        let response = self.request(commands::query(path)?).await?;
        Ok(response.arguments)
    }

    pub async fn get_node(&self, path: &str) -> Result<String, X32Error> {
        let response = self.request(commands::node(path)?).await?;
        match response.arguments.first() {
            Some(OscArgument::String(value)) => Ok(value.clone()),
            _ => Err(X32Error::Codec("node reply has no string argument".into())),
        }
    }

    pub async fn set(&self, path: &str, arguments: Vec<OscArgument>) -> Result<(), X32Error> {
        self.send(&commands::set(path, arguments)?).await
    }

    pub async fn set_node(&self, data: impl Into<String>) -> Result<(), X32Error> {
        self.send(&commands::set_node(data)).await
    }

    pub async fn invoke(&self, path: &str, arguments: Vec<OscArgument>) -> Result<(), X32Error> {
        self.send(&commands::action(path, arguments)?).await
    }

    pub async fn subscribe(&self, path: &str, time_factor: i32) -> Result<(), X32Error> {
        self.send(&commands::subscribe(path, time_factor)?).await
    }

    pub async fn format_subscribe(
        &self,
        alias: &str,
        paths: &[String],
        first: i32,
        last: i32,
        time_factor: i32,
    ) -> Result<(), X32Error> {
        self.send(&commands::format_subscribe(
            alias,
            paths,
            first,
            last,
            time_factor,
        )?)
        .await
    }

    pub async fn batch_subscribe(
        &self,
        alias: &str,
        meter_path: &str,
        first: i32,
        second: i32,
        time_factor: i32,
    ) -> Result<(), X32Error> {
        self.send(&commands::batch_subscribe(
            alias,
            meter_path,
            first,
            second,
            time_factor,
        )?)
        .await
    }

    pub async fn unsubscribe(&self, alias: Option<&str>) -> Result<(), X32Error> {
        self.send(&commands::unsubscribe(alias)).await
    }

    pub async fn request(&self, message: OscMessage) -> Result<OscMessage, X32Error> {
        let expected = response_address(&message);
        let (sender, receiver) = oneshot::channel();
        self.pending
            .lock()
            .expect("pending request lock")
            .entry(expected.clone())
            .or_default()
            .push_back(sender);
        if let Err(error) = self.send(&message).await {
            self.remove_pending(&expected);
            return Err(error);
        }
        match timeout(self.request_timeout, receiver).await {
            Ok(Ok(result)) => result,
            Ok(Err(_)) => Err(X32Error::Disconnected),
            Err(_) => {
                self.remove_pending(&expected);
                Err(X32Error::Timeout)
            }
        }
    }

    pub async fn send(&self, message: &OscMessage) -> Result<(), X32Error> {
        if is_phantom_path(&message.address) {
            return Err(X32Error::Codec("phantom power is excluded".into()));
        }
        let packet = message.encode()?;
        let _guard = self.write_lock.lock().await;
        self.socket.send(&packet).await?;
        Ok(())
    }

    fn remove_pending(&self, address: &str) {
        let mut pending = self.pending.lock().expect("pending request lock");
        if let Some(waiters) = pending.get_mut(address) {
            waiters.pop_front();
            if waiters.is_empty() {
                pending.remove(address);
            }
        }
    }

    fn dispatch(&self, message: OscMessage) {
        let waiter = self
            .pending
            .lock()
            .expect("pending request lock")
            .get_mut(&message.address)
            .and_then(VecDeque::pop_front);
        if let Some(waiter) = waiter {
            let _ = waiter.send(Ok(message.clone()));
        }
        let _ = self.events.send(X32Event::Message(message));
    }

    async fn receive_loop(self: Arc<Self>) {
        let mut packet = vec![0_u8; MAX_PACKET_SIZE];
        loop {
            match self.socket.recv(&mut packet).await {
                Ok(length) => match OscMessage::decode(&packet[..length]) {
                    Ok(message) => self.dispatch(message),
                    Err(error) => {
                        let _ = self
                            .events
                            .send(X32Event::MalformedPacket(error.to_string()));
                    }
                },
                Err(error) => {
                    let error = X32Error::Io(error.to_string());
                    let waiters = self
                        .pending
                        .lock()
                        .expect("pending request lock")
                        .drain()
                        .flat_map(|(_, waiters)| waiters)
                        .collect::<Vec<_>>();
                    for waiter in waiters {
                        let _ = waiter.send(Err(error.clone()));
                    }
                    let _ = self.events.send(X32Event::Disconnected(error.to_string()));
                    self.running.store(false, Ordering::Release);
                    break;
                }
            }
        }
    }

    async fn renew_loop(self: Arc<Self>) {
        let mut ticker = interval(Duration::from_secs(5));
        ticker.tick().await;
        while self.running.load(Ordering::Acquire) {
            ticker.tick().await;
            if self.send(&commands::xremote()).await.is_err()
                || self.send(&commands::renew(None)).await.is_err()
            {
                continue;
            }
        }
    }
}

fn response_address(message: &OscMessage) -> String {
    if message.address == "/" {
        "/".to_owned()
    } else {
        message.address.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn echo_server() -> SocketAddr {
        let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let address = socket.local_addr().unwrap();
        tokio::spawn(async move {
            let mut buffer = [0_u8; 2048];
            while let Ok((length, client)) = socket.recv_from(&mut buffer).await {
                let message = OscMessage::decode(&buffer[..length]).unwrap();
                if message.address == "/xremote" || message.address == "/renew" {
                    continue;
                }
                let packet = message.encode().unwrap();
                socket.send_to(&packet, client).await.unwrap();
            }
        });
        address
    }

    #[tokio::test]
    async fn performs_requests_and_emits_events() {
        let session = X32Session::connect(echo_server().await).await.unwrap();
        session.start().unwrap();
        let mut events = session.subscribe_events();
        let values = session.get("/ch/01/mix/fader").await.unwrap();
        assert!(values.is_empty());
        assert!(matches!(events.recv().await.unwrap(), X32Event::Message(_)));
        session
            .set("/ch/01/mix/fader", vec![0.5.into()])
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn rejects_phantom_commands() {
        let session = X32Session::connect(echo_server().await).await.unwrap();
        assert!(
            session
                .set("/headamp/000/phantom", vec![1.into()])
                .await
                .is_err()
        );
    }
}
