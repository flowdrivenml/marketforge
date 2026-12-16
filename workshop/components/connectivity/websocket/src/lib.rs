//! A single WebSocket on the caller's Tokio runtime. See the component README
//! for cancellation, backpressure and transmission guarantees.

use std::{
    collections::VecDeque,
    future::poll_fn,
    net::IpAddr,
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
    time::Duration,
};

use futures_util::{Sink, SinkExt, Stream, StreamExt};
use marketforge_sdk::{
    Transmission,
    websocket::{SendError, WebSocket},
};
use rustls::{ClientConfig, RootCertStore, pki_types::ServerName};
use tokio::{
    io::{AsyncRead, AsyncWrite, ReadBuf},
    net::TcpStream,
    time::{Instant, timeout},
};
use tokio_rustls::TlsConnector;
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream, client_async_with_config,
    tungstenite::{Error as WireError, client::IntoClientRequest, protocol::WebSocketConfig},
};

pub use tokio_tungstenite::tungstenite::Message;

#[derive(Clone, Debug)]
pub struct Config {
    pub nodelay: bool,
    pub roots: RootCertStore,
    pub connect_timeout: Duration,
    pub handshake_timeout: Duration,
    pub read_timeout: Duration,
    pub write_timeout: Duration,
    pub close_timeout: Duration,
    pub max_frame_bytes: usize,
    pub max_message_bytes: usize,
    pub max_write_bytes: usize,
    /// Maximum messages held while servicing input during a blocked write.
    pub max_read_ahead: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            nodelay: true,
            roots: RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned()),
            connect_timeout: Duration::from_secs(10),
            handshake_timeout: Duration::from_secs(10),
            read_timeout: Duration::from_secs(60),
            write_timeout: Duration::from_secs(10),
            close_timeout: Duration::from_secs(5),
            max_frame_bytes: 4 << 20,
            max_message_bytes: 8 << 20,
            max_write_bytes: 4 << 20,
            max_read_ahead: 4,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid configuration: {0}")]
    Configuration(&'static str),
    #[error("invalid WebSocket endpoint (cleartext requires a loopback IP)")]
    Endpoint,
    #[error("TCP operation failed")]
    Tcp(#[source] std::io::Error),
    #[error("TLS negotiation failed")]
    Tls(#[source] std::io::Error),
    #[error("{0} deadline expired")]
    Timeout(&'static str),
    #[error("WebSocket protocol or I/O error")]
    Protocol(#[source] Box<WireError>),
    #[error("session ended")]
    Closed,
    #[error("unsupported or oversized outgoing message")]
    Rejected,
    #[error("inbound capacity exhausted during a blocked send")]
    Backpressure,
    #[error("unconsumed message at shutdown")]
    Unread,
}

impl From<WireError> for Error {
    fn from(error: WireError) -> Self {
        Self::Protocol(Box::new(error))
    }
}

// One masked frame header plus room for an automatic masked control reply.
const WRITE_RESERVE: usize = 14 + 6 + 125;

impl Config {
    pub fn validate(&self) -> Result<(), Error> {
        let now = Instant::now();
        if [
            self.connect_timeout,
            self.handshake_timeout,
            self.read_timeout,
            self.write_timeout,
            self.close_timeout,
        ]
        .iter()
        .any(|d| d.is_zero() || now.checked_add(*d).is_none())
        {
            return Err(Error::Configuration(
                "deadlines must be positive and representable",
            ));
        }
        if self.max_frame_bytes == 0
            || self.max_message_bytes == 0
            || self.max_write_bytes <= WRITE_RESERVE
            || self.max_read_ahead == 0
            || self.max_read_ahead > isize::MAX as usize / size_of::<(Message, InputBoundary)>()
            || self.max_frame_bytes > isize::MAX as usize - 14
            || self.max_write_bytes > isize::MAX as usize
            || self
                .max_message_bytes
                .checked_mul(self.max_read_ahead)
                .is_none_or(|n| n > isize::MAX as usize)
        {
            return Err(Error::Configuration("invalid buffer limits"));
        }
        Ok(())
    }

    fn framing(&self) -> WebSocketConfig {
        WebSocketConfig::default()
            .write_buffer_size(0)
            .max_write_buffer_size(self.max_write_bytes)
            .max_frame_size(Some(self.max_frame_bytes))
            .max_message_size(Some(self.max_message_bytes))
    }
}

// Mark reads below both TLS and the frame codec. A complete buffered
// message can be returned without another socket read. A partial message
// becomes available only when the read completing it has happened.
struct Input<S> {
    inner: S,
    reads: u64,
}

impl<S: AsyncRead + Unpin> AsyncRead for Input<S> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        let before = buf.filled().len();
        let result = Pin::new(&mut self.inner).poll_read(cx, buf);
        if buf.filled().len() != before {
            self.reads = self.reads.saturating_add(1);
        }
        result
    }
}
impl<S: AsyncWrite + Unpin> AsyncWrite for Input<S> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        Pin::new(&mut self.inner).poll_write(cx, buf)
    }
    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.inner).poll_flush(cx)
    }
    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.inner).poll_shutdown(cx)
    }
}

// TlsStream::poll_read can drain buffered plaintext and then read more
// from the socket. Keep already complete frames on their original side
// of the dispatch boundary without disabling coalescing for fresh reads.
struct FrameIo<S>(MaybeTlsStream<Input<S>>);

impl<S: AsyncRead + AsyncWrite + Unpin> AsyncRead for FrameIo<S> {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        let stream = &mut self.get_mut().0;
        let MaybeTlsStream::Rustls(tls) = stream else {
            return Pin::new(stream).poll_read(cx, buf);
        };
        if buf.remaining() == 0 {
            return Poll::Ready(Ok(()));
        }
        // A pending plaintext chunk suppresses wants_read. Limit poll_read
        // to that chunk so it cannot also consume new socket input. Use
        // poll_read throughout to preserve tokio-rustls deferred errors.
        if tls.get_ref().1.wants_read() {
            return Pin::new(tls).poll_read(cx, buf);
        }
        let limit = match tls.get_mut().1.reader().into_first_chunk() {
            Ok(chunk) if !chunk.is_empty() => chunk.len().min(buf.remaining()),
            _ => return Pin::new(tls).poll_read(cx, buf),
        };
        let mut bounded = ReadBuf::new(buf.initialize_unfilled_to(limit));
        std::task::ready!(Pin::new(tls).poll_read(cx, &mut bounded))?;
        let n = bounded.filled().len();
        buf.advance(n);
        Poll::Ready(Ok(()))
    }
}

impl<S: AsyncRead + AsyncWrite + Unpin> AsyncWrite for FrameIo<S> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        Pin::new(&mut self.0).poll_write(cx, buf)
    }
    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.0).poll_flush(cx)
    }
    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.0).poll_shutdown(cx)
    }
}

/// One owner. No worker, implicit retry or runtime creation.
pub struct Connection {
    session: Option<Session<TcpStream>>,
    config: Config,
}

/// Successful input reads on one physical connection. Compare only on
/// the same connection and discard all boundaries when it is retired.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct InputBoundary(u64);

struct Session<S> {
    wire: WebSocketStream<FrameIo<S>>,
    dispatch: InputBoundary,
    last: InputBoundary,
    pending: VecDeque<(Message, InputBoundary)>,
}

impl<S: AsyncRead + AsyncWrite + Unpin> Session<S> {
    async fn send(
        slot: &mut Option<Self>,
        config: &Config,
        message: Message,
    ) -> Result<(), SendError<Error>> {
        Self::send_observed(slot, config, message, || {}).await
    }

    async fn send_observed(
        slot: &mut Option<Self>,
        config: &Config,
        message: Message,
        closed: impl FnMut(),
    ) -> Result<(), SendError<Error>> {
        let rejected = |source| SendError {
            outcome: Transmission::NotSent,
            source,
        };
        if matches!(message, Message::Frame(_) | Message::Close(_))
            || (matches!(message, Message::Ping(_) | Message::Pong(_)) && message.len() > 125)
            || message.len() > config.max_write_bytes - WRITE_RESERVE
        {
            return Err(rejected(Error::Rejected));
        }
        // A cancelled receive may still owe the peer a Close reply.
        if slot
            .as_ref()
            .and_then(|s| s.pending.front())
            .is_some_and(|(message, _)| message.is_close())
        {
            return Err(rejected(Error::Closed));
        }
        // Ownership moves into the future. Cancellation or failure drops the
        // physical socket, so a later operation cannot flush uncertain bytes.
        let mut session = slot.take().ok_or_else(|| rejected(Error::Closed))?;
        timeout(
            config.write_timeout,
            session.transmit(message, config.max_read_ahead, closed),
        )
        .await
        .unwrap_or(Err(Error::Timeout("write")))
        .map_err(|source| SendError {
            outcome: Transmission::Uncertain,
            source,
        })?;
        *slot = Some(session);
        Ok(())
    }

    fn input_boundary(&self) -> InputBoundary {
        InputBoundary(self.wire.get_ref().0.get_ref().reads)
    }

    fn mark_input(&mut self) {
        self.dispatch = self.input_boundary();
    }

    // Drive both directions when the socket stops accepting writes. A peer can
    // be waiting for our read before it starts draining its own receive buffer.
    async fn transmit(
        &mut self,
        message: Message,
        limit: usize,
        mut closed: impl FnMut(),
    ) -> Result<(), Error> {
        self.wire.feed(message).await?;
        let mut peer_closed = false;
        poll_fn(|cx| {
            loop {
                if let Poll::Ready(result) = Pin::new(&mut self.wire).poll_flush(cx) {
                    result?;
                    return Poll::Ready(if peer_closed {
                        Err(Error::Closed)
                    } else {
                        Ok(())
                    });
                }
                if peer_closed {
                    return Poll::Pending;
                }
                match Pin::new(&mut self.wire).poll_next(cx) {
                    Poll::Pending => return Poll::Pending,
                    Poll::Ready(None) => return Poll::Ready(Err(Error::Closed)),
                    // Flush the automatic Close reply under the same deadline.
                    Poll::Ready(Some(Ok(Message::Close(_)))) => {
                        closed();
                        peer_closed = true;
                    }
                    Poll::Ready(Some(Err(e))) => return Poll::Ready(Err(e.into())),
                    Poll::Ready(Some(Ok(message))) => {
                        if self.pending.len() == limit {
                            return Poll::Ready(Err(Error::Backpressure));
                        }
                        self.pending.push_back((message, self.input_boundary()));
                    }
                }
            }
        })
        .await
    }

    async fn next(&mut self) -> Result<Message, Error> {
        self.next_observed(|_| {}).await
    }

    async fn next_observed(&mut self, control: impl FnOnce(&Message)) -> Result<Message, Error> {
        if self.pending.is_empty() {
            let message = self.wire.next().await.ok_or(Error::Closed)??;
            self.last = self.input_boundary();
            if !matches!(message, Message::Ping(_) | Message::Close(_)) {
                return Ok(message);
            }
            // Keep the control event in the session across cancellation while
            // Tungstenite flushes its automatic reply. Partial frames already
            // live in the codec.
            self.pending.push_back((message, self.last));
        }
        if matches!(
            self.pending.front(),
            Some((Message::Ping(_) | Message::Close(_), _))
        ) {
            control(&self.pending[0].0);
            self.wire.flush().await?;
        }
        let (message, receipt) = self.pending.pop_front().ok_or(Error::Closed)?;
        self.last = receipt;
        Ok(message)
    }
}

impl Connection {
    /// Snapshot input immediately before dispatch. Retain one snapshot
    /// per outstanding request. Later sends cannot change earlier snapshots.
    pub fn input_boundary(&self) -> InputBoundary {
        self.session
            .as_ref()
            .map_or(InputBoundary(u64::MAX), Session::input_boundary)
    }

    /// Whether the last message completed from input already available at
    /// this boundary on the same connection. Sample after successful receive.
    pub fn received_before(&self, boundary: InputBoundary) -> bool {
        self.session.as_ref().is_none_or(|s| s.last <= boundary)
    }

    /// Capture the input boundary immediately before a correlated send.
    /// Other writes leave it intact, including while a reply is queued.
    pub fn mark_input(&mut self) {
        if let Some(session) = self.session.as_mut() {
            session.mark_input();
        }
    }

    /// Did the last delivered message complete from bytes read before
    /// the latest input mark? Sample immediately after receive.
    pub fn received_before_send(&self) -> bool {
        self.session.as_ref().is_some_and(|s| s.last <= s.dispatch)
    }

    /// Complete messages queued during blocked sends (excludes codec bytes).
    pub fn buffered_messages(&self) -> usize {
        self.session
            .as_ref()
            .map_or(0, |session| session.pending.len())
    }

    /// Notify the owner before flushing a Close encountered during write-side reads.
    pub async fn send_observed(
        &mut self,
        message: Message,
        closed: impl FnMut(),
    ) -> Result<(), SendError<Error>> {
        Session::send_observed(&mut self.session, &self.config, message, closed).await
    }

    /// Observe a queued Ping or Close before its automatic reply may block.
    /// A cancelled read can report the same queued control again.
    pub async fn receive_observed(
        &mut self,
        control: impl FnOnce(&Message),
    ) -> Result<Message, Error> {
        let session = self.session.as_mut().ok_or(Error::Closed)?;
        let result = timeout(self.config.read_timeout, session.next_observed(control))
            .await
            .unwrap_or(Err(Error::Timeout("read")));
        if !matches!(&result, Ok(message) if !message.is_close()) {
            self.session = None;
        }
        result
    }

    /// Enable one static X- extension flag during upgrade. A fixed value of
    /// "1" keeps user content and credentials out of the request.
    pub async fn connect_with_flag(
        endpoint: &str,
        config: Config,
        extension: Option<&'static str>,
    ) -> Result<Self, Error> {
        config.validate()?;
        let mut request = endpoint
            .into_client_request()
            .map_err(|_| Error::Endpoint)?;
        if let Some(flag) = extension {
            use tokio_tungstenite::tungstenite::http::{HeaderName, HeaderValue};
            let name = HeaderName::from_bytes(flag.as_bytes())
                .map_err(|_| Error::Configuration("invalid extension header"))?;
            if !name.as_str().starts_with("x-") {
                return Err(Error::Configuration("expected extension header"));
            }
            request
                .headers_mut()
                .insert(name, HeaderValue::from_static("1"));
        }
        let uri = request.uri();
        let authority = uri.authority().ok_or(Error::Endpoint)?;
        let host = authority
            .host()
            .trim_start_matches('[')
            .trim_end_matches(']');
        let tls = match uri.scheme_str() {
            Some("wss") => true,
            Some("ws") if host.parse::<IpAddr>().is_ok_and(|a| a.is_loopback()) => false,
            _ => return Err(Error::Endpoint),
        };
        let port = uri.port_u16().unwrap_or(if tls { 443 } else { 80 });
        if port == 0
            || authority.as_str().contains('@')
            || endpoint.contains('#')
            || (authority.as_str() != authority.host() && uri.port_u16().is_none())
        {
            return Err(Error::Endpoint);
        }
        let name = ServerName::try_from(host.to_owned()).map_err(|_| Error::Endpoint)?;
        let connector = if tls {
            if config.roots.is_empty() {
                return Err(Error::Configuration("empty root store"));
            }
            let tls = ClientConfig::builder_with_provider(Arc::new(
                rustls::crypto::aws_lc_rs::default_provider(),
            ))
            .with_safe_default_protocol_versions()
            .map_err(|_| Error::Configuration("invalid TLS provider"))?
            .with_root_certificates(config.roots.clone())
            .with_no_client_auth();
            Some(TlsConnector::from(Arc::new(tls)))
        } else {
            None
        };
        let stream = timeout(config.connect_timeout, TcpStream::connect((host, port)))
            .await
            .map_err(|_| Error::Timeout("connect"))?
            .map_err(Error::Tcp)?;
        stream.set_nodelay(config.nodelay).map_err(Error::Tcp)?;
        let wire = timeout(config.handshake_timeout, async {
            let stream = Input {
                inner: stream,
                reads: 0,
            };
            let stream = match connector {
                Some(tls) => {
                    MaybeTlsStream::Rustls(tls.connect(name, stream).await.map_err(Error::Tls)?)
                }
                None => MaybeTlsStream::Plain(stream),
            };
            let (wire, _) =
                client_async_with_config(request, FrameIo(stream), Some(config.framing())).await?;
            Ok::<_, Error>(wire)
        })
        .await
        .map_err(|_| Error::Timeout("handshake"))??;
        Ok(Self {
            session: Some(Session {
                wire,
                pending: VecDeque::new(),
                dispatch: InputBoundary(0),
                last: InputBoundary(0),
            }),
            config,
        })
    }
}

impl WebSocket for Connection {
    type Config = Config;
    type Error = Error;
    type Inbound<'a> = Message;
    type Outbound<'a> = Message;

    async fn connect(endpoint: &str, config: Config) -> Result<Self, Error> {
        Self::connect_with_flag(endpoint, config, None).await
    }

    async fn send(&mut self, message: Self::Outbound<'_>) -> Result<(), SendError<Error>> {
        Session::send(&mut self.session, &self.config, message).await
    }

    async fn receive(&mut self) -> Result<Message, Error> {
        self.receive_observed(|_| {}).await
    }

    async fn close(mut self) -> Result<(), Error> {
        let Some(mut session) = self.session.take() else {
            return Ok(());
        };
        if session
            .pending
            .front()
            .is_some_and(|(message, _)| message.is_close())
        {
            return timeout(self.config.close_timeout, session.wire.flush())
                .await
                .map_err(|_| Error::Timeout("close"))?
                .map_err(Error::from);
        }
        if !session.pending.is_empty() {
            return Err(Error::Unread);
        }
        timeout(self.config.close_timeout, async {
            session.wire.close(None).await?;
            loop {
                match session.next().await? {
                    Message::Close(_) => return Ok(()),
                    Message::Ping(_) | Message::Pong(_) => (),
                    _ => return Err(Error::Unread),
                }
            }
        })
        .await
        .map_err(|_| Error::Timeout("close"))?
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt, DuplexStream, duplex};
    use tokio_tungstenite::tungstenite::protocol::Role;

    async fn tls_pipe() -> (
        FrameIo<DuplexStream>,
        tokio_rustls::server::TlsStream<DuplexStream>,
    ) {
        use rustls::{ServerConfig, pki_types::PrivatePkcs8KeyDer};
        use tokio_rustls::TlsAcceptor;
        let identity = rcgen::generate_simple_self_signed(vec!["localhost".to_owned()]).unwrap();
        let cert = identity.cert.der().clone();
        let key = PrivatePkcs8KeyDer::from(identity.signing_key.serialize_der());
        let mut roots = RootCertStore::empty();
        roots.add(cert.clone()).unwrap();
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let server = ServerConfig::builder_with_provider(provider.clone())
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![cert], key.into())
            .unwrap();
        let client = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_root_certificates(roots)
            .with_no_client_auth();
        let (io, peer) = duplex(65536);
        let name = ServerName::try_from("localhost").unwrap();
        let acceptor = TlsAcceptor::from(Arc::new(server));
        let connector = TlsConnector::from(Arc::new(client));
        let (client, peer) = tokio::join!(
            connector.connect(
                name,
                Input {
                    inner: io,
                    reads: 0
                }
            ),
            acceptor.accept(peer)
        );
        (
            FrameIo(MaybeTlsStream::Rustls(client.unwrap())),
            peer.unwrap(),
        )
    }

    #[tokio::test]
    async fn tls_buffered_frame_keeps_its_original_receipt() {
        use tokio_tungstenite::tungstenite::handshake::derive_accept_key;
        timeout(Duration::from_secs(5), async {
            let (client, mut peer) = tls_pipe().await;
            let config = Config::default();
            let handshake =
                client_async_with_config("wss://localhost/", client, Some(config.framing()));
            let welcome = async {
                let mut request = vec![];
                while !request.ends_with(b"\r\n\r\n") {
                    request.push(peer.read_u8().await.unwrap());
                }
                let key = std::str::from_utf8(&request)
                    .unwrap()
                    .lines()
                    .find_map(|s| s.strip_prefix("Sec-WebSocket-Key: "))
                    .unwrap();
                let accept = derive_accept_key(key.as_bytes());
                let mut block = format!(
                    "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n\
                     Connection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
                )
                .into_bytes();
                // End one ordinary data frame at the upgrade reader's 4096-byte boundary.
                let payload = 4096 - block.len() - 4;
                block.extend([0x82, 126]);
                block.extend_from_slice(&(payload as u16).to_be_bytes());
                block.resize(4096, b'x');
                block.extend_from_slice(b"\x81\x03old\x81\x03n");
                peer.write_all(&block).await.unwrap();
                peer.flush().await.unwrap();
                payload
            };
            let (wire, payload) = tokio::join!(handshake, welcome);
            let mut session = Session {
                wire: wire.unwrap().0,
                pending: VecDeque::new(),
                dispatch: InputBoundary(0),
                last: InputBoundary(0),
            };
            assert_eq!(
                session.next().await.unwrap(),
                Message::binary(vec![b'x'; payload])
            );
            let MaybeTlsStream::Rustls(tls) = &mut session.wire.get_mut().0 else {
                unreachable!()
            };
            // Inspect the plaintext without consuming it. No assumption about TCP segmentation.
            assert_eq!(
                tls.get_mut().1.reader().into_first_chunk().unwrap(),
                b"\x81\x03old\x81\x03n"
            );
            let boundary = session.input_boundary();
            session
                .transmit(Message::text("tick"), config.max_read_ahead, || {})
                .await
                .unwrap();
            // Only the second frame still needs bytes after dispatch.
            peer.write_all(b"ew").await.unwrap();
            peer.flush().await.unwrap();
            assert_eq!(session.next().await.unwrap(), Message::text("old"));
            let old = session.last;
            assert_eq!(session.next().await.unwrap(), Message::text("new"));
            assert!(session.last > boundary);
            assert!(
                old <= boundary,
                "dispatch {boundary:?}, old {old:?}, new {:?}",
                session.last
            );
        })
        .await
        .unwrap()
    }

    #[tokio::test]
    async fn tls_deferred_error_precedes_buffered_plaintext() {
        timeout(Duration::from_secs(5), async {
            let (mut client, mut peer) = tls_pipe().await;
            let mut out = [0; 8192];
            // Drain handshake traffic, then fill one 4096-byte rustls read
            // with a TLS 1.3 record (22 bytes of record overhead).
            assert!(futures_util::poll!(Box::pin(client.read(&mut out))).is_pending());
            peer.write_all(&[1; 4074]).await.unwrap();
            peer.flush().await.unwrap();
            peer.write_all(b"later").await.unwrap();
            peer.flush().await.unwrap();
            // The second read contains a valid record followed by an invalid one.
            peer.get_mut().0.write_all(&[0; 8]).await.unwrap();
            let n = client.read(&mut out).await.unwrap();
            assert_eq!(n, 4074);
            let MaybeTlsStream::Rustls(tls) = &mut client.0 else {
                unreachable!()
            };
            assert_eq!(
                tls.get_mut().1.reader().into_first_chunk().unwrap(),
                b"later"
            );
            assert_eq!(
                client.read(&mut out).await.unwrap_err().kind(),
                std::io::ErrorKind::InvalidData
            );
        })
        .await
        .unwrap()
    }

    #[tokio::test]
    async fn tls_read_ahead_preserves_independent_receipts_and_cancellation() {
        timeout(Duration::from_secs(5), async {
            let (client, mut peer) = tls_pipe().await;
            let config = Config::default();
            let wire =
                WebSocketStream::from_raw_socket(client, Role::Client, Some(config.framing()))
                    .await;
            let mut slot = Some(Session {
                wire,
                pending: VecDeque::new(),
                dispatch: InputBoundary(0),
                last: InputBoundary(0),
            });
            // A cancelled read retains a fragmented message and a partial continuation.
            peer.write_all(b"\x01\x02ab\x80\x02c").await.unwrap();
            peer.flush().await.unwrap();
            let session = slot.as_mut().unwrap();
            assert!(futures_util::poll!(Box::pin(session.next())).is_pending());
            let first = session.input_boundary();
            // The outgoing frame exceeds the pipe and cannot finish until the peer drains it.
            let large = Message::binary(vec![42; 128 * 1024]);
            let mut send = Box::pin(Session::send(&mut slot, &config, large.clone()));
            assert!(futures_util::poll!(send.as_mut()).is_pending());
            peer.write_all(b"d\x81\x03two").await.unwrap();
            peer.flush().await.unwrap();
            assert!(futures_util::poll!(send.as_mut()).is_pending());
            let mut reader = WebSocketStream::from_raw_socket(peer, Role::Server, None).await;
            let (sent, received) = tokio::join!(send, reader.next());
            sent.unwrap();
            assert_eq!(received.unwrap().unwrap(), large);
            let session = slot.as_mut().unwrap();
            assert_eq!(session.pending.len(), 2);
            let second = session.input_boundary();
            Session::send(&mut slot, &config, Message::text("next"))
                .await
                .unwrap();
            let session = slot.as_mut().unwrap();
            for text in ["abcd", "two"] {
                assert_eq!(session.next().await.unwrap(), Message::text(text));
                assert!(first < session.last && session.last <= second);
            }
            reader.send(Message::text("fresh")).await.unwrap();
            assert_eq!(session.next().await.unwrap(), Message::text("fresh"));
            assert!(session.last > second);
            let mut send = Box::pin(Session::send(&mut slot, &config, large));
            assert!(futures_util::poll!(send.as_mut()).is_pending());
            drop(send);
            assert!(slot.is_none());
        })
        .await
        .unwrap()
    }

    // Fixed-capacity pipes force partial frames and blocked sends without
    // relying on machine-specific kernel TCP buffer sizes or sleep timing.
    async fn pipe() -> (Option<Session<DuplexStream>>, DuplexStream) {
        pipe_with_capacity(16).await
    }

    async fn pipe_with_capacity(capacity: usize) -> (Option<Session<DuplexStream>>, DuplexStream) {
        let (client, peer) = duplex(capacity);
        let wire = WebSocketStream::from_raw_socket(
            FrameIo(MaybeTlsStream::Plain(Input {
                inner: client,
                reads: 0,
            })),
            Role::Client,
            Some(Config::default().framing()),
        )
        .await;
        (
            Some(Session {
                wire,
                pending: VecDeque::new(),
                dispatch: InputBoundary(0),
                last: InputBoundary(0),
            }),
            peer,
        )
    }

    fn outgoing() -> Message {
        Message::binary(vec![42; 128])
    }

    #[tokio::test]
    async fn dispatch_separates_codec_and_blocked_flush_replies() {
        for stale in 0..=2 {
            let (mut slot, mut peer) = pipe_with_capacity(64).await;
            let config = Config::default();
            let fill = Message::text("x".repeat(58));
            Session::send(&mut slot, &config, fill.clone())
                .await
                .unwrap();
            let mut input = b"\x81\x01x".to_vec();
            for _ in 0..stale {
                input.extend_from_slice(b"\x81\x04pong");
            }
            peer.write_all(&input).await.unwrap();
            let session = slot.as_mut().unwrap();
            assert_eq!(session.next().await.unwrap(), Message::text("x"));
            assert_eq!(session.wire.get_ref().0.get_ref().reads, 1);
            assert!(session.pending.is_empty());
            session.mark_input();
            let mut send = Box::pin(Session::send(&mut slot, &config, Message::text("ping")));
            assert!(futures_util::poll!(send.as_mut()).is_pending());
            // The probe has entered the sink but flushing is blocked by fill.
            peer.write_all(b"\x81\x04pong").await.unwrap();
            assert!(futures_util::poll!(send.as_mut()).is_pending());
            let mut reader = WebSocketStream::from_raw_socket(peer, Role::Server, None).await;
            assert_eq!(reader.next().await.unwrap().unwrap(), fill);
            send.await.unwrap();
            assert_eq!(reader.next().await.unwrap().unwrap(), Message::text("ping"));
            let session = slot.as_mut().unwrap();
            assert_eq!(session.pending.len(), stale + 1);
            let subscription = session.input_boundary();
            // An unrelated subscription write cannot reclassify the reply.
            Session::send(&mut slot, &config, Message::text("subscribe"))
                .await
                .unwrap();
            let session = slot.as_mut().unwrap();
            assert_eq!(session.wire.get_ref().0.get_ref().reads, 2);
            for i in 0..=stale {
                assert_eq!(session.next().await.unwrap(), Message::text("pong"));
                assert_eq!(session.last <= session.dispatch, i < stale);
                assert!(session.last <= subscription);
            }
        }
    }

    #[tokio::test]
    async fn read_ahead_during_first_send_cannot_confirm_second_request() {
        let (mut slot, mut peer) = pipe_with_capacity(64).await;
        let config = Config::default();
        let first = slot.as_ref().unwrap().input_boundary();
        let mut send = Box::pin(Session::send(&mut slot, &config, outgoing()));
        assert!(futures_util::poll!(send.as_mut()).is_pending());
        peer.write_all(b"\x81\x04ack1\x81\x04ack2").await.unwrap();
        assert!(futures_util::poll!(send.as_mut()).is_pending());
        let mut reader = WebSocketStream::from_raw_socket(peer, Role::Server, None).await;
        let (result, message) = tokio::join!(send, reader.next());
        result.unwrap();
        assert_eq!(message.unwrap().unwrap(), outgoing());
        let session = slot.as_ref().unwrap();
        assert_eq!(session.pending.len(), 2);
        let second = session.input_boundary();
        Session::send(&mut slot, &config, Message::text("second"))
            .await
            .unwrap();
        let session = slot.as_mut().unwrap();
        assert_eq!(session.next().await.unwrap(), Message::text("ack1"));
        assert!(session.last > first);
        assert_eq!(session.next().await.unwrap(), Message::text("ack2"));
        assert!(session.last <= second);
    }

    #[tokio::test]
    async fn fragmented_response_is_received_on_completion() {
        let (mut slot, mut peer) = pipe().await;
        peer.write_all(b"\x81\x01x\x01\x02po\x80\x02n")
            .await
            .unwrap();
        assert_eq!(
            slot.as_mut().unwrap().next().await.unwrap(),
            Message::text("x")
        );
        slot.as_mut().unwrap().mark_input();
        Session::send(&mut slot, &Config::default(), Message::text("ping"))
            .await
            .unwrap();
        peer.write_all(b"g").await.unwrap();
        let session = slot.as_mut().unwrap();
        assert_eq!(session.next().await.unwrap(), Message::text("pong"));
        assert!(session.last > session.dispatch);
    }

    #[tokio::test]
    async fn interrupted_receive_preserves_partial_frame() {
        let (mut slot, mut peer) = pipe().await;
        let session = slot.as_mut().unwrap();
        peer.write_all(b"\x81\x02a").await.unwrap();
        let mut read = Box::pin(session.next());
        assert!(futures_util::poll!(read.as_mut()).is_pending());
        drop(read);
        peer.write_all(b"b").await.unwrap();
        assert_eq!(session.next().await.unwrap(), Message::text("ab"));
    }

    #[tokio::test(start_paused = true)]
    async fn pending_close_reply_obeys_read_bound() {
        let (mut slot, mut peer) = pipe().await;
        let config = Config::default();
        Session::send(&mut slot, &config, Message::text("0123456789"))
            .await
            .unwrap();
        peer.write_all(b"\x88\x00").await.unwrap();
        let session = slot.as_mut().unwrap();
        let observed = std::cell::Cell::new(false);
        let start = tokio::time::Instant::now();
        let read = session.next_observed(|message| observed.set(message.is_close()));
        assert!(timeout(config.read_timeout, read).await.is_err());
        assert!(observed.get());
        assert_eq!(start.elapsed(), config.read_timeout);
        assert!(session.pending.front().unwrap().0.is_close());
    }

    #[tokio::test]
    async fn interrupted_control_flush_retains_event_and_reply() {
        for close in [false, true] {
            let (mut slot, mut peer) = pipe().await;
            let config = Config::default();
            // Masked header and payload exactly fill the return path.
            let fill = Message::text("0123456789");
            Session::send(&mut slot, &config, fill.clone())
                .await
                .unwrap();
            peer.write_all(if close { b"\x88\x00" } else { b"\x89\x00" })
                .await
                .unwrap();
            let observed = std::cell::Cell::new(None);
            let mut read = Box::pin(
                slot.as_mut()
                    .unwrap()
                    .next_observed(|m| observed.set(Some(m.is_close()))),
            );
            assert!(futures_util::poll!(read.as_mut()).is_pending());
            drop(read);
            assert_eq!(observed.get(), Some(close));
            if close {
                let error = Session::send(&mut slot, &config, outgoing())
                    .await
                    .unwrap_err();
                assert_eq!(error.outcome, Transmission::NotSent);
                assert!(matches!(error.source, Error::Closed));
            }
            let mut reader = WebSocketStream::from_raw_socket(peer, Role::Server, None).await;
            assert_eq!(reader.next().await.unwrap().unwrap(), fill);
            let event = slot.as_mut().unwrap().next().await.unwrap();
            let reply = reader.next().await.unwrap().unwrap();
            if close {
                assert!(event.is_close() && reply.is_close());
            } else {
                assert!(event.is_ping() && reply.is_pong());
            }
        }
    }

    #[tokio::test]
    async fn stalled_write_services_ping_and_queues_ordered_data() {
        let (mut slot, mut peer) = pipe().await;
        peer.write_all(b"\x89\x01?\x81\x01x").await.unwrap();
        let server = async {
            let mut reader = WebSocketStream::from_raw_socket(peer, Role::Server, None).await;
            assert_eq!(reader.next().await.unwrap().unwrap(), outgoing());
            assert_eq!(
                reader.next().await.unwrap().unwrap(),
                Message::Pong(b"?".as_slice().into())
            );
        };
        let client = async {
            Session::send(&mut slot, &Config::default(), outgoing())
                .await
                .unwrap();
            let session = slot.as_mut().unwrap();
            assert_eq!(session.pending.len(), 2);
            assert!(session.next().await.unwrap().is_ping());
            assert_eq!(session.next().await.unwrap(), Message::text("x"));
        };
        timeout(Duration::from_secs(2), async {
            tokio::join!(biased; client,server);
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn close_during_stalled_write_flushes_reply_before_invalidation() {
        let (mut slot, mut peer) = pipe().await;
        peer.write_all(b"\x88\x00").await.unwrap();
        let observed = std::cell::Cell::new(false);
        let server = async {
            assert!(observed.get());
            let mut reader = WebSocketStream::from_raw_socket(peer, Role::Server, None).await;
            assert_eq!(reader.next().await.unwrap().unwrap(), outgoing());
            assert!(reader.next().await.unwrap().unwrap().is_close());
        };
        let client = async {
            let err = Session::send_observed(&mut slot, &Config::default(), outgoing(), || {
                observed.set(true)
            })
            .await
            .unwrap_err();
            assert_eq!(err.outcome, Transmission::Uncertain);
            assert!(matches!(err.source, Error::Closed));
            assert!(slot.is_none());
        };
        timeout(Duration::from_secs(2), async {
            tokio::join!(biased; client,server);
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn bounded_read_ahead_aborts_under_pressure() {
        let (mut slot, mut peer) = pipe().await;
        peer.write_all(b"\x81\x01a\x81\x01b").await.unwrap();
        let config = Config {
            max_read_ahead: 1,
            ..Config::default()
        };
        let error = Session::send(&mut slot, &config, outgoing())
            .await
            .unwrap_err();
        assert_eq!(error.outcome, Transmission::Uncertain);
        assert!(matches!(error.source, Error::Backpressure));
        assert!(slot.is_none());
    }

    #[tokio::test(start_paused = true)]
    async fn acknowledgment_expiry_during_heartbeat_backpressure() {
        use marketforge_exchanges::{Catalog, Encoding, Exchange, Market};
        use marketforge_heartbeat::{Active, Bitget as Probe, Error as HeartbeatError};
        use marketforge_sdk::{
            heartbeat::Heartbeat,
            subscription::{Acknowledgments, Requests},
        };
        use marketforge_subscription::{Bitget, Config as PlanConfig, Plan, Selection, State};
        use tokio::time::{Instant, timeout_at};

        let at = Duration::from_secs;
        let catalog = Catalog::load().unwrap();
        let mut plan = Plan::<Bitget, 1>::new(
            &catalog,
            Market::Spot,
            [Selection::new("publicTrade", "BTCUSDT")],
            PlanConfig {
                ack_timeout: at(4),
                ..PlanConfig::default()
            },
        )
        .unwrap();
        let rule = catalog
            .websocket(
                Exchange::Bitget,
                Market::Spot,
                "publicTrade",
                Encoding::Json,
                None,
                None,
            )
            .unwrap()
            .endpoint
            .protocol
            .heartbeat;
        let mut heart = Active::<Probe>::new(rule, at(0), at(30), at(5)).unwrap();

        let config = Config::default();
        let start = Instant::now();
        tokio::time::advance(at(28)).await;
        let request = plan.begin(0, start.elapsed(), 0).unwrap().to_owned();
        // One short masked subscription frame (six header bytes) and only
        // the first two bytes of the application ping fit before the peer reads.
        assert!(request.len() < 126);
        let subscription_len = request.len() + 6;
        let (mut slot, mut peer) = pipe_with_capacity(subscription_len + 2).await;
        Session::send(&mut slot, &config, Message::text(request))
            .await
            .unwrap();
        assert_eq!(plan.deadline(), Some(at(32)));

        let due = heart.deadline().unwrap();
        assert_eq!(due, at(30));
        assert!(
            timeout_at(start + due, slot.as_mut().unwrap().next())
                .await
                .is_err()
        );
        let ping = heart.poll(start.elapsed(), 0).unwrap().unwrap();
        assert_eq!(ping, "ping");
        let mut send = Box::pin(Session::send(
            &mut slot,
            &config,
            Message::text(ping.into_owned()),
        ));
        assert!(futures_util::poll!(send.as_mut()).is_pending());

        // Borrow the same blocked send through the earlier wakeup.
        let wake = plan.deadline().unwrap().min(heart.deadline().unwrap());
        assert_eq!(wake, at(32));
        assert!(timeout_at(start + wake, &mut send).await.is_err());
        plan.expire(start.elapsed());
        assert_eq!(plan.state(0), Some(State::TimedOut));
        assert_eq!(heart.poll(start.elapsed(), 0), Ok(None));
        let expiry = heart.deadline().unwrap();
        assert_eq!(expiry, at(35));
        assert!(timeout_at(start + expiry, &mut send).await.is_err());
        assert_eq!(
            heart.poll(start.elapsed(), 0),
            Err(HeartbeatError::Send(Transmission::Uncertain))
        );
        drop(send);
        assert!(slot.is_none());
        let mut received = Vec::new();
        peer.read_to_end(&mut received).await.unwrap();
        assert_eq!(&received[subscription_len..], &[0x81, 0x84]);
        assert_eq!(plan.state(0), Some(State::TimedOut));
    }

    #[tokio::test(start_paused = true)]
    async fn timeout_and_cancellation_drop_uncertain_writes_without_replay() {
        for cancel in [true, false] {
            let (mut slot, mut peer) = pipe().await;
            let config = Config::default();
            let mut send = Box::pin(Session::send(&mut slot, &config, outgoing()));
            assert!(futures_util::poll!(send.as_mut()).is_pending());
            if cancel {
                drop(send);
            } else {
                let error = send.await.unwrap_err();
                assert_eq!(error.outcome, Transmission::Uncertain);
                assert!(matches!(error.source, Error::Timeout("write")));
            }
            assert!(slot.is_none());
            let mut received = Vec::new();
            peer.read_to_end(&mut received).await.unwrap();
            assert_eq!(received.len(), 16);
            assert_eq!(
                Session::send(&mut slot, &config, outgoing())
                    .await
                    .unwrap_err()
                    .outcome,
                Transmission::NotSent
            );
        }
    }
}
