use std::{future::Future, time::Duration};

use marketforge_http::{Cause, Client, Config, Request, Response, Version};
use marketforge_sdk::{Transmission, http::HttpTransport};
use rustls::{RootCertStore, ServerConfig, pki_types::PrivatePkcs8KeyDer};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    sync::oneshot,
    time::timeout,
};
use tokio_rustls::TlsAcceptor;

async fn bounded(case: impl Future<Output = ()>) {
    timeout(Duration::from_secs(5), case)
        .await
        .expect("test deadline");
}

async fn peer() -> (TcpListener, String) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let uri = format!(
        "http://{}/a/../b%2Fc?x=2&x=%31",
        listener.local_addr().unwrap()
    );
    (listener, uri)
}

async fn head(stream: &mut (impl AsyncRead + Unpin)) -> String {
    let mut bytes = vec![];
    while !bytes.ends_with(b"\r\n\r\n") {
        assert!(bytes.len() < 4096);
        bytes.push(stream.read_u8().await.unwrap());
    }
    String::from_utf8(bytes).unwrap()
}

fn get(uri: &str) -> Request<Vec<u8>> {
    Request::get(uri).body(Vec::new()).unwrap()
}

const OK: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok";

/// Shared case for implementations exposing the same HTTP request/response types.
async fn round_trip<T>(client: &mut T)
where
    T: HttpTransport<Request = Request<Vec<u8>>, Response = Response<Vec<u8>>>,
    T::Error: std::fmt::Debug,
{
    let (listener, uri) = peer().await;
    let server = async {
        let (mut stream, _) = listener.accept().await.unwrap();
        let request = head(&mut stream).await;
        assert!(request.starts_with("POST /a/../b%2Fc?x=2&x=%31 HTTP/1.1\r\n"));
        assert!(request.contains("x-client: Value\r\n"));
        assert!(request.contains(&format!("host: {}\r\n", listener.local_addr().unwrap())));
        assert!(!request.contains("accept-encoding"));
        let mut bytes = [0; 3];
        stream.read_exact(&mut bytes).await.unwrap();
        assert_eq!(bytes, [0, 0xff, 1]);
        stream.write_all(b"HTTP/1.1 307 Temporary Redirect\r\nLocation: /wrong\r\nContent-Encoding: gzip\r\nContent-Length: 3\r\nX-A: 1\r\nX-A: 2\r\n\r\n\x1f\x8b\x00").await.unwrap();
        assert!(
            head(&mut stream)
                .await
                .starts_with("GET /a/../b%2Fc?x=2&x=%31 HTTP/1.1")
        );
        stream.write_all(b"HTTP/1.1 503 Busy\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nno\r\n1\r\n!\r\n0\r\n\r\n").await.unwrap();
    };
    let requests = async {
        let req = Request::post(&uri)
            .header("x-client", "Value")
            .body(vec![0, 255, 1])
            .unwrap();
        let first = client.execute(req).await.unwrap();
        assert_eq!(first.status(), 307);
        assert_eq!(first.headers()["content-encoding"], "gzip");
        assert_eq!(first.headers()["location"], "/wrong");
        assert_eq!(first.headers().get_all("x-a").iter().count(), 2);
        assert_eq!(first.body(), &[0x1f, 0x8b, 0x00]);
        let second = client.execute(get(&uri)).await.unwrap();
        assert_eq!(second.status(), 503);
        assert_eq!(second.body(), b"no!");
        assert_eq!(client.failed_transmission(), None);
    };
    tokio::join!(server, requests);
}

#[tokio::test]
async fn exact_bytes_status_and_reuse_without_redirect_or_transform() {
    let mut client = Client::new(Config::default()).unwrap();
    bounded(round_trip(&mut client)).await;
}

#[tokio::test]
async fn malformed_or_unsupported_requests_are_never_transmitted() {
    let mut client = Client::new(Config {
        max_request_bytes: 2,
        ..Config::default()
    })
    .unwrap();
    let (listener, uri) = peer().await;
    let mut wrong_version = get(&uri);
    *wrong_version.version_mut() = Version::HTTP_2;
    for request in [
        get("http://example.invalid/"),
        get("http://user@127.0.0.1/"),
        get("https://127.0.0.1:99999/"),
        get("/relative"),
        wrong_version,
        Request::get(&uri)
            .header("Host", "other")
            .body(vec![])
            .unwrap(),
        Request::get(&uri)
            .header("Transfer-Encoding", "chunked")
            .body(vec![])
            .unwrap(),
        Request::get(&uri)
            .header("content-length", "1")
            .body(vec![])
            .unwrap(),
        Request::post(&uri).body(vec![0; 3]).unwrap(),
    ] {
        let failure = client.execute(request).await.unwrap_err();
        assert!(matches!(failure.cause, Cause::Endpoint | Cause::Request));
        assert_eq!(failure.transmission, Transmission::NotSent);
    }
    assert!(matches!(
        futures_poll_accept(&listener),
        std::task::Poll::Pending
    ));
}

fn futures_poll_accept(
    listener: &TcpListener,
) -> std::task::Poll<std::io::Result<(TcpStream, std::net::SocketAddr)>> {
    listener.poll_accept(&mut std::task::Context::from_waker(std::task::Waker::noop()))
}

#[test]
fn rejects_unbounded_or_impossible_settings() {
    for cfg in [
        Config {
            connect_timeout: Duration::ZERO,
            ..Config::default()
        },
        Config {
            request_timeout: Duration::MAX,
            ..Config::default()
        },
        Config {
            reuse_for: Some(Duration::ZERO),
            ..Config::default()
        },
        Config {
            max_response_bytes: 0,
            ..Config::default()
        },
    ] {
        assert!(matches!(Client::new(cfg), Err(Cause::Config)));
    }
}

#[tokio::test]
async fn size_and_framing_failures_retire_the_socket_without_replay() {
    bounded(async {
        for (wire, capacity) in [
            (&b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\n"[..], true),
            (b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nab\r\n1\r\nc\r\n0\r\n\r\n", true),
            (b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\na", false),
            (b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\na", false),
            (b"", false),
        ] {
            let (listener, uri) = peer().await;
            let serve = async {
                let (mut first, _) = listener.accept().await.unwrap();
                assert!(head(&mut first).await.starts_with("POST "));
                assert_eq!(first.read_u8().await.unwrap(), 1);
                first.write_all(wire).await.unwrap();
                if capacity {
                    assert_eq!(first.read(&mut [0]).await.unwrap(), 0);
                }
                drop(first);
                let (mut second, _) = listener.accept().await.unwrap();
                assert!(head(&mut second).await.starts_with("GET "));
                second.write_all(OK).await.unwrap();
            };
            let run = async {
                let mut client = Client::new(Config {
                    max_response_bytes: 2,
                    ..Config::default()
                }).unwrap();
                let request = Request::post(&uri).body(vec![1]).unwrap();
                let error = client.execute(request).await.unwrap_err();
                if capacity {
                    assert!(matches!(error.cause, Cause::Capacity), "{error:?}");
                } else {
                    assert!(matches!(error.cause, Cause::Protocol(_)), "{error:?}");
                }
                assert_eq!(error.transmission, Transmission::Uncertain);
                assert_eq!(client.execute(get(&uri)).await.unwrap().body(), b"ok");
            };
            tokio::join!(serve, run);
            assert!(futures_poll_accept(&listener).is_pending());
        }
    }).await;
}

#[tokio::test]
async fn cancellation_and_deadline_close_active_socket_and_expose_uncertainty() {
    bounded(async {
        for cancel in [true, false] {
            let (listener, uri) = peer().await;
            let (started, sent) = oneshot::channel();
            let server = async {
                let (mut stream, _) = listener.accept().await.unwrap();
                head(&mut stream).await;
                stream
                    .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\na")
                    .await
                    .unwrap();
                started.send(()).unwrap();
                // Cancellation may reset the connection if body bytes are still unread.
                match stream.read(&mut [0]).await {
                    Ok(n) => assert_eq!(n, 0),
                    Err(error) => assert_eq!(error.kind(), std::io::ErrorKind::ConnectionReset),
                }
                let (mut stream, _) = listener.accept().await.unwrap();
                head(&mut stream).await;
                stream.write_all(OK).await.unwrap();
            };
            let run = async {
                let mut client = Client::new(Config {
                    request_timeout: Duration::from_millis(500),
                    ..Config::default()
                })
                .unwrap();
                if cancel {
                    tokio::select! {
                        _ = sent => {},
                        result = client.execute(get(&uri)) => panic!("unexpected {result:?}"),
                    }
                } else {
                    let failure = client.execute(get(&uri)).await.unwrap_err();
                    assert!(matches!(failure.cause, Cause::Timeout));
                }
                assert_eq!(client.failed_transmission(), Some(Transmission::Uncertain));
                assert_eq!(client.execute(get(&uri)).await.unwrap().body(), b"ok");
            };
            tokio::join!(server, run);
        }
    })
    .await;
}

#[tokio::test]
async fn https_identity_and_root_validation() {
    bounded(async {
        for (name, trusted, valid) in [
            ("127.0.0.1", true, true),
            ("127.0.0.1", false, false),
            ("wrong.invalid", true, false),
        ] {
            let key = rcgen::generate_simple_self_signed(vec![name.into()]).unwrap();
            let cert = key.cert.der().clone();
            let server = ServerConfig::builder_with_provider(
                rustls::crypto::aws_lc_rs::default_provider().into(),
            )
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(
                vec![cert.clone()],
                PrivatePkcs8KeyDer::from(key.signing_key.serialize_der()).into(),
            )
            .unwrap();
            let (listener, uri) = peer().await;
            let serve = async {
                let (stream, _) = listener.accept().await.unwrap();
                let connection = TlsAcceptor::from(std::sync::Arc::new(server))
                    .accept(stream)
                    .await;
                if valid {
                    let mut stream = connection.unwrap();
                    assert!(head(&mut stream).await.starts_with("GET "));
                    stream.write_all(OK).await.unwrap();
                    stream.shutdown().await.unwrap();
                } else {
                    assert!(connection.is_err());
                }
            };
            let fetch = async {
                let mut client = if trusted {
                    let mut roots = RootCertStore::empty();
                    roots.add(cert).unwrap();
                    Client::with_roots(Config::default(), roots).unwrap()
                } else {
                    Client::new(Config::default()).unwrap()
                };
                let result = client.execute(get(&uri.replace("http:", "https:"))).await;
                if valid {
                    assert_eq!(result.unwrap().body(), b"ok");
                } else {
                    let failure = result.unwrap_err();
                    assert!(matches!(failure.cause, Cause::Tls(_)));
                    assert_eq!(failure.transmission, Transmission::NotSent);
                }
            };
            tokio::join!(serve, fetch);
        }
    })
    .await;
}

#[tokio::test]
async fn new_socket_after_no_reuse_idle_expiry_or_peer_close() {
    bounded(async {
        for reuse_for in [None, Some(Duration::from_secs(1))] {
            let (listener, uri) = peer().await;
            let serve = async {
                let (mut first, _) = listener.accept().await.unwrap();
                head(&mut first).await;
                first.write_all(OK).await.unwrap();
                assert_eq!(first.read(&mut [0]).await.unwrap(), 0);
                let (mut second, _) = listener.accept().await.unwrap();
                head(&mut second).await;
                second
                    .write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\nok")
                    .await
                    .unwrap();
                drop(second);
                let (mut last, _) = listener.accept().await.unwrap();
                head(&mut last).await;
                last.write_all(OK).await.unwrap();
            };
            let run = async {
                let mut client = Client::new(Config {
                    reuse_for,
                    ..Config::default()
                })
                .unwrap();
                assert_eq!(client.execute(get(&uri)).await.unwrap().body(), b"ok");
                if let Some(ttl) = reuse_for {
                    tokio::time::pause();
                    tokio::time::advance(ttl).await;
                    tokio::time::resume();
                }
                for _ in 0..2 {
                    assert_eq!(client.execute(get(&uri)).await.unwrap().body(), b"ok");
                }
            };
            tokio::join!(serve, run);
        }
    })
    .await;
}

#[tokio::test]
async fn tls_timeout_and_cancel_before_handshake_do_not_transmit_http() {
    bounded(async {
        for cancel in [false, true] {
            let (listener, uri) = peer().await;
            let (tx, rx) = oneshot::channel();
            let serve = async {
                let (mut stream, _) = listener.accept().await.unwrap();
                assert_eq!(stream.read_u8().await.unwrap(), 22); // TLS handshake record
                tx.send(()).unwrap();
                let mut rest = Vec::new();
                stream.read_to_end(&mut rest).await.unwrap();
            };
            let run = async {
                let mut client = Client::new(Config {
                    connect_timeout: Duration::from_millis(500),
                    ..Config::default()
                })
                .unwrap();
                let request = get(&uri.replace("http:", "https:"));
                if cancel {
                    tokio::select! {
                        _ = rx => {},
                        result = client.execute(request) => panic!("unexpected {result:?}"),
                    }
                } else {
                    let failure = client.execute(request).await.unwrap_err();
                    assert!(matches!(failure.cause, Cause::ConnectTimeout));
                    assert_eq!(failure.transmission, Transmission::NotSent);
                }
                assert_eq!(client.failed_transmission(), Some(Transmission::NotSent));
            };
            tokio::join!(serve, run);
        }
    })
    .await;
}
