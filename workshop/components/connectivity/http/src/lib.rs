//! Bounded HTTP/1.1 over TLS, with cleartext restricted to literal loopback addresses.
use std::{net::IpAddr, sync::Arc, time::Duration};

use http_body_util::{BodyExt, Full};
use hyper::{
    Method, Uri,
    body::{Body, Bytes},
    client::conn::http1,
    header::{self, HeaderValue},
    http::uri::{Authority, Scheme},
};
pub use hyper::{Request, Response, Version};
use hyper_util::rt::TokioIo;
use marketforge_sdk::{Transmission, http::HttpTransport};
use rustls::{ClientConfig, RootCertStore, pki_types::ServerName};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    net::TcpStream,
    time::{Instant, timeout},
};
use tokio_rustls::{TlsConnector, client::TlsStream};

/// Reuse at most one connection. Set `reuse_for` to None for a fresh socket per request.
#[derive(Debug, Clone)]
pub struct Config {
    pub connect_timeout: Duration,
    pub request_timeout: Duration,
    pub reuse_for: Option<Duration>,
    pub max_response_bytes: usize,
    pub max_request_bytes: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            connect_timeout: Duration::from_secs(5),
            request_timeout: Duration::from_secs(15),
            reuse_for: Some(Duration::from_secs(30)),
            max_response_bytes: 8 * 1024 * 1024,
            max_request_bytes: 1024 * 1024,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Cause {
    #[error("invalid HTTP client settings")]
    Config,
    #[error("invalid or unsupported HTTP/1.1 request")]
    Request,
    #[error("HTTP endpoint must be HTTPS or literal loopback HTTP")]
    Endpoint,
    #[error("HTTP connect deadline exceeded")]
    ConnectTimeout,
    #[error("HTTP operation deadline exceeded")]
    Timeout,
    #[error("TCP connection failed")]
    Tcp(#[source] std::io::Error),
    #[error("TLS negotiation failed")]
    Tls(#[source] std::io::Error),
    #[error("HTTP exchange failed")]
    Protocol(#[from] hyper::Error),
    #[error("response body exceeds capacity")]
    Capacity,
}

#[derive(Debug, thiserror::Error)]
#[error("{cause} (transmission {transmission:?})")]
pub struct Failure {
    pub transmission: Transmission,
    #[source]
    pub cause: Cause,
}

#[derive(PartialEq)]
struct Origin {
    scheme: Scheme,
    authority: Authority,
}

impl Origin {
    fn host(&self) -> &str {
        let host = self.authority.host();
        host.strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .unwrap_or(host)
    }

    fn prepare(request: &mut Request<Vec<u8>>, max_bytes: usize) -> Result<Self, Cause> {
        let uri = request.uri();
        let scheme = uri.scheme().cloned().ok_or(Cause::Endpoint)?;
        let authority = uri.authority().cloned().ok_or(Cause::Endpoint)?;
        let origin = Self { scheme, authority };
        let authority = &origin.authority;
        if authority.as_str().contains('@')
            || authority.port_u16() == Some(0)
            || (authority.port_u16().is_none() && authority.as_str() != authority.host())
            || ServerName::try_from(origin.host()).is_err()
            || !(origin.scheme == Scheme::HTTPS
                || (origin.scheme == Scheme::HTTP
                    && origin
                        .host()
                        .parse::<IpAddr>()
                        .is_ok_and(|ip| ip.is_loopback())))
        {
            return Err(Cause::Endpoint);
        }
        let headers = request.headers();
        if request.version() != Version::HTTP_11
            || request.method() == Method::CONNECT
            || request.body().len() > max_bytes
            || [
                header::TRANSFER_ENCODING,
                header::UPGRADE,
                header::TRAILER,
                header::EXPECT,
            ]
            .iter()
            .any(|name| headers.contains_key(name))
            || headers.get_all(header::HOST).iter().count() > 1
            || headers.get(header::HOST).is_some_and(|host| {
                !host
                    .as_bytes()
                    .eq_ignore_ascii_case(authority.as_str().as_bytes())
            })
            || headers.get_all(header::CONTENT_LENGTH).iter().count() > 1
            || headers
                .get(header::CONTENT_LENGTH)
                .is_some_and(|size| size != request.body().len().to_string().as_str())
        {
            return Err(Cause::Request);
        }
        // Hyper's low-level client sends the URI exactly as given. Use origin form
        // without URL parsing, dot-segment removal or query re-encoding.
        let path = uri.path_and_query().cloned().ok_or(Cause::Request)?;
        *request.uri_mut() = Uri::builder()
            .path_and_query(path)
            .build()
            .map_err(|_| Cause::Request)?;
        if !request.headers().contains_key(header::HOST) {
            let host = HeaderValue::from_str(authority.as_str()).map_err(|_| Cause::Endpoint)?;
            request.headers_mut().insert(header::HOST, host);
        }
        Ok(origin)
    }
}

type Outgoing = Full<Bytes>;

struct Session<S: AsyncRead + AsyncWrite> {
    sender: http1::SendRequest<Outgoing>,
    driver: http1::Connection<TokioIo<S>, Outgoing>,
}

enum Socket {
    Plain(Session<TcpStream>),
    Secure(Session<Box<TlsStream<TcpStream>>>),
}

struct Idle {
    origin: Origin,
    socket: Socket,
    since: Instant,
}

/// The caller drives all socket I/O. There is no detached task or pending request queue.
pub struct Client {
    config: Config,
    tls: TlsConnector,
    idle: Option<Idle>,
    failed: Option<Transmission>,
}

impl Client {
    pub fn new(config: Config) -> Result<Self, Cause> {
        Self::with_roots(
            config,
            RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned()),
        )
    }

    /// Use a specific trust store while retaining mandatory certificate and host checks.
    pub fn with_roots(config: Config, roots: RootCertStore) -> Result<Self, Cause> {
        let invalid = |d: Duration| d.is_zero() || Instant::now().checked_add(d).is_none();
        if invalid(config.connect_timeout)
            || invalid(config.request_timeout)
            || config.reuse_for.is_some_and(invalid)
            || config.max_response_bytes == 0
            || config.max_request_bytes == 0
            || roots.is_empty()
        {
            return Err(Cause::Config);
        }
        let tls = ClientConfig::builder_with_provider(
            rustls::crypto::aws_lc_rs::default_provider().into(),
        )
        .with_safe_default_protocol_versions()
        .map_err(|_| Cause::Config)?
        .with_root_certificates(roots)
        .with_no_client_auth();
        Ok(Self {
            config,
            tls: TlsConnector::from(Arc::new(tls)),
            idle: None,
            failed: None,
        })
    }

    async fn connect(&self, origin: &Origin) -> Result<Socket, Cause> {
        let secure = origin.scheme == Scheme::HTTPS;
        let port = origin
            .authority
            .port_u16()
            .unwrap_or(if secure { 443 } else { 80 });
        let stream = TcpStream::connect((origin.host(), port))
            .await
            .map_err(Cause::Tcp)?;
        if secure {
            let name = ServerName::try_from(origin.host())
                .map_err(|_| Cause::Endpoint)?
                .to_owned();
            let tls = self.tls.connect(name, stream).await.map_err(Cause::Tls)?;
            Ok(Socket::Secure(Session::open(Box::new(tls)).await?))
        } else {
            Ok(Socket::Plain(Session::open(stream).await?))
        }
    }

    /// Mark connection readiness and first nonempty body data. Observers must not block.
    pub async fn execute_observed(
        &mut self,
        request: Request<Vec<u8>>,
        ready: impl FnOnce(),
        first_data: impl FnOnce(),
    ) -> Result<Response<Vec<u8>>, Failure> {
        self.execute_observed_status(request, ready, |_| {}, first_data)
            .await
    }

    /// Report status as soon as the response head arrives, including when
    /// the body later exceeds capacity, is interrupted or cannot be read.
    /// No observer may block or take ownership of the response.
    pub async fn execute_observed_status(
        &mut self,
        request: Request<Vec<u8>>,
        ready: impl FnOnce(),
        status: impl FnOnce(u16),
        first_data: impl FnOnce(),
    ) -> Result<Response<Vec<u8>>, Failure> {
        // The state must survive cancellation even when the future itself is dropped.
        self.failed = Some(Transmission::NotSent);
        let result = timeout(
            self.config.request_timeout,
            self.exchange(request, ready, status, first_data),
        )
        .await
        .unwrap_or(Err(Cause::Timeout));
        match result {
            Ok(response) => {
                self.failed = None;
                Ok(response)
            }
            Err(cause) => Err(Failure {
                cause,
                transmission: self.failed.unwrap_or(Transmission::Uncertain),
            }),
        }
    }

    async fn exchange(
        &mut self,
        mut request: Request<Vec<u8>>,
        ready: impl FnOnce(),
        status: impl FnOnce(u16),
        first_data: impl FnOnce(),
    ) -> Result<Response<Vec<u8>>, Cause> {
        let origin = Origin::prepare(&mut request, self.config.max_request_bytes)?;
        // Lease by value. Any error or cancellation drops both sender and driver.
        let mut socket = match self.idle.take() {
            Some(idle)
                if idle.origin == origin
                    && self
                        .config
                        .reuse_for
                        .is_some_and(|ttl| idle.since.elapsed() < ttl) =>
            {
                idle.socket
            }
            _ => timeout(self.config.connect_timeout, self.connect(&origin))
                .await
                .map_err(|_| Cause::ConnectTimeout)??,
        };
        let request = request.map(|body| Full::new(Bytes::from(body)));
        let limit = self.config.max_response_bytes;
        let on_ready = || {
            ready();
            self.failed = Some(Transmission::Uncertain);
        };
        let (response, reusable) = match &mut socket {
            Socket::Plain(s) => s.send(request, limit, on_ready, status, first_data).await?,
            Socket::Secure(s) => s.send(request, limit, on_ready, status, first_data).await?,
        };
        if reusable && self.config.reuse_for.is_some() {
            self.idle = Some(Idle {
                origin,
                socket,
                since: Instant::now(),
            });
        }
        Ok(response)
    }
}

impl HttpTransport for Client {
    type Request = Request<Vec<u8>>;
    type Response = Response<Vec<u8>>;
    type Error = Failure;

    async fn execute(&mut self, request: Self::Request) -> Result<Self::Response, Failure> {
        self.execute_observed(request, || {}, || {}).await
    }

    fn failed_transmission(&self) -> Option<Transmission> {
        self.failed
    }
}

impl<S: AsyncRead + AsyncWrite + Unpin> Session<S> {
    async fn open(stream: S) -> Result<Self, Cause> {
        let (sender, driver) = http1::Builder::new()
            .max_buf_size(64 * 1024)
            .max_header_size(32 * 1024)
            .handshake(TokioIo::new(stream))
            .await?;
        Ok(Self { sender, driver })
    }

    async fn send(
        &mut self,
        request: Request<Outgoing>,
        limit: usize,
        ready: impl FnOnce(),
        status: impl FnOnce(u16),
        first_data: impl FnOnce(),
    ) -> Result<(Response<Vec<u8>>, bool), Cause> {
        let response = {
            let exchange = async {
                self.sender.ready().await?;
                ready();
                let response = self.sender.send_request(request).await?;
                status(response.status().as_u16());
                bounded(response, limit, first_data).await
            };
            tokio::pin!(exchange);
            // A valid close-delimited response may finish in the same poll as the driver.
            tokio::select! {
                result = &mut exchange => result?,
                closed = &mut self.driver => {
                    closed?;
                    return Ok((exchange.await?, false));
                }
            }
        };
        Ok((response, !self.sender.is_closed()))
    }
}

async fn bounded(
    response: Response<hyper::body::Incoming>,
    limit: usize,
    first_data: impl FnOnce(),
) -> Result<Response<Vec<u8>>, Cause> {
    let (mut parts, mut incoming) = response.into_parts();
    let declared = incoming.size_hint().exact();
    if declared.is_some_and(|size| size > limit as u64) {
        return Err(Cause::Capacity);
    }
    let mut body = Vec::new();
    let mut observe = Some(first_data);
    while let Some(frame) = incoming.frame().await {
        let frame = frame?;
        match frame.into_data() {
            Ok(bytes) => {
                if bytes.len() > limit - body.len() {
                    return Err(Cause::Capacity);
                }
                if !bytes.is_empty()
                    && let Some(callback) = observe.take()
                {
                    callback();
                }
                body.try_reserve(bytes.len()).map_err(|_| Cause::Capacity)?;
                body.extend_from_slice(&bytes);
            }
            Err(frame) => {
                if let Ok(trailers) = frame.into_trailers() {
                    parts.extensions.insert(trailers);
                }
            }
        }
    }
    Ok(Response::from_parts(parts, body))
}
