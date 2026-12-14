use std::{sync::Arc, time::Duration};

use futures_util::{SinkExt, StreamExt};
use marketforge_sdk::{Transmission, websocket::WebSocket};
use marketforge_websocket::{Config, Connection, Error, Message};
use rustls::{RootCertStore, ServerConfig, pki_types::PrivatePkcs8KeyDer};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    time::timeout,
};
use tokio_rustls::TlsAcceptor;
use tokio_tungstenite::{accept_async, tungstenite::Error as WireError};

const LIMIT: Duration = Duration::from_secs(5);

async fn peer() -> (TcpListener, String) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endpoint = format!("ws://{}/market", listener.local_addr().unwrap());
    (listener, endpoint)
}

async fn accept(listener: &TcpListener) -> TcpStream {
    listener.accept().await.unwrap().0
}

// Shared behavioral case. Backends can adapt their configuration and message
// representation without changing the scripted peer or expected payloads.
async fn ordered<C>(config: C::Config)
where
    C: WebSocket,
    C::Error: std::fmt::Debug,
    for<'a> C::Outbound<'a>: From<Message>,
    for<'a> C::Inbound<'a>: Into<Message>,
{
    let (listener, url) = peer().await;
    let server = async {
        let mut ws = accept_async(accept(&listener).await).await.unwrap();
        assert_eq!(ws.next().await.unwrap().unwrap(), Message::text("hello"));
        assert_eq!(
            ws.next().await.unwrap().unwrap(),
            Message::binary([1u8, 2, 3].as_slice())
        );
        // FIN=0 text, Ping, continuation and binary data. Force partial writes.
        for byte in b"\x01\x02ab\x89\x01?\x80\x02cd\x82\x02\x00\xff" {
            ws.get_mut().write_all(&[*byte]).await.unwrap();
        }
        assert_eq!(
            ws.next().await.unwrap().unwrap(),
            Message::Pong(b"?".as_slice().into())
        );
        ws.close(None).await.unwrap();
        assert!(ws.next().await.unwrap().unwrap().is_close());
    };
    let client = async {
        let mut ws = C::connect(&url, config).await.unwrap();
        ws.send(Message::text("hello").into()).await.unwrap();
        ws.send(Message::binary([1u8, 2, 3].as_slice()).into())
            .await
            .unwrap();
        let mut next = async || -> Message { ws.receive().await.unwrap().into() };
        assert_eq!(next().await, Message::Ping(b"?".as_slice().into()));
        assert_eq!(next().await, Message::text("abcd"));
        assert_eq!(next().await, Message::binary(b"\x00\xff".as_slice()));
        assert!(next().await.is_close());
        assert!(ws.receive().await.is_err());
    };
    tokio::join!(server, client);
}

#[tokio::test]
async fn ordered_fragments_and_controls() {
    timeout(LIMIT, ordered::<Connection>(Config::default()))
        .await
        .unwrap();
}

#[tokio::test]
async fn invalid_settings_and_insecure_destinations_fail_before_io() {
    for dest in [
        "ws://example.invalid/",
        "http://127.0.0.1/",
        "ws://127.0.0.1:0/",
        "ws://127.0.0.1:99999/",
        "wss://user@127.0.0.1/",
    ] {
        assert!(matches!(
            Connection::connect(dest, Config::default()).await,
            Err(Error::Endpoint)
        ));
    }
    let invalid = [
        Config {
            read_timeout: Duration::MAX,
            ..Config::default()
        },
        Config {
            max_message_bytes: 1,
            max_read_ahead: isize::MAX as usize,
            ..Config::default()
        },
        Config {
            max_read_ahead: 0,
            ..Config::default()
        },
        Config {
            max_frame_bytes: 0,
            ..Config::default()
        },
        Config {
            max_message_bytes: usize::MAX,
            ..Config::default()
        },
        Config {
            max_write_bytes: 1,
            ..Config::default()
        },
        Config {
            close_timeout: Duration::ZERO,
            ..Config::default()
        },
        Config {
            roots: RootCertStore::empty(),
            ..Config::default()
        },
    ];
    for cfg in invalid {
        assert!(matches!(
            Connection::connect("wss://127.0.0.1/", cfg).await,
            Err(Error::Configuration(_))
        ));
    }
}

#[tokio::test]
async fn tls_validates_issuer_and_endpoint() {
    timeout(LIMIT, async {
        for (name, trust, success) in [
            ("127.0.0.1", true, true),
            ("127.0.0.1", false, false),
            ("wrong.invalid", true, false),
        ] {
            let pair = rcgen::generate_simple_self_signed(vec![name.to_owned()]).unwrap();
            let cert = pair.cert.der().clone();
            let key = PrivatePkcs8KeyDer::from(pair.signing_key.serialize_der());
            let mut cfg = Config::default();
            if trust {
                cfg.roots.add(cert.clone()).unwrap();
            }
            let tls = ServerConfig::builder_with_provider(Arc::new(
                rustls::crypto::aws_lc_rs::default_provider(),
            ))
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![cert], key.into())
            .unwrap();
            let (listener, url) = peer().await;
            let server = async {
                let stream = TlsAcceptor::from(Arc::new(tls))
                    .accept(accept(&listener).await)
                    .await;
                if success {
                    let mut ws = accept_async(stream.unwrap()).await.unwrap();
                    assert!(ws.next().await.unwrap().unwrap().is_close());
                    ws.flush().await.unwrap();
                } else {
                    assert!(stream.is_err());
                }
            };
            let client = async {
                let result = Connection::connect(&url.replacen("ws:", "wss:", 1), cfg).await;
                if success {
                    result.unwrap().close().await.unwrap();
                } else {
                    assert!(matches!(result, Err(Error::Tls(_))));
                }
            };
            tokio::join!(server, client);
        }
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn size_limits_reject_complete_and_fragmented_input() {
    timeout(LIMIT,async {
        for wire in [b"\x82\x04abcd".as_slice(), b"\x02\x03abc\x80\x03def"] {
            let (listener,url) = peer().await;
            let server = async {
                let mut ws = accept_async(accept(&listener).await).await.unwrap();
                ws.get_mut().write_all(wire).await.unwrap();
            };
            let client = async {
                let cfg = Config{max_frame_bytes:3,max_message_bytes:5,..Config::default()};
                let mut ws = Connection::connect(&url,cfg).await.unwrap();
                assert!(matches!(ws.receive().await,Err(Error::Protocol(e)) if matches!(*e, WireError::Capacity(_))));
                assert!(matches!(ws.receive().await,Err(Error::Closed)));
            };
            tokio::join!(server,client);
        }
    }).await.unwrap();
}

#[tokio::test]
async fn rejected_output_never_reaches_peer_and_does_not_invalidate() {
    timeout(LIMIT, async {
        let (listener, url) = peer().await;
        let server = async {
            let mut ws = accept_async(accept(&listener).await).await.unwrap();
            assert_eq!(ws.next().await.unwrap().unwrap(), Message::text("ok"));
            assert!(ws.next().await.unwrap().unwrap().is_close());
            ws.flush().await.unwrap();
        };
        let client = async {
            let mut ws = Connection::connect(
                &url,
                Config {
                    max_write_bytes: 256,
                    ..Config::default()
                },
            )
            .await
            .unwrap();
            for message in [
                Message::binary(vec![0; 257]),
                Message::Ping(vec![0; 126].into()),
                Message::Close(None),
            ] {
                let error = ws.send(message).await.unwrap_err();
                assert_eq!(error.outcome, Transmission::NotSent);
                assert!(matches!(error.source, Error::Rejected));
            }
            ws.send(Message::text("ok")).await.unwrap();
            ws.close().await.unwrap();
        };
        tokio::join!(server, client);
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn failed_upgrade_and_abrupt_loss() {
    timeout(LIMIT, async {
        let (listener, url) = peer().await;
        let server = async {
            let mut tcp = accept(&listener).await;
            tcp.read_u8().await.unwrap();
            tcp.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n")
                .await
                .unwrap();
            drop(tcp);
            drop(accept_async(accept(&listener).await).await.unwrap());
        };
        let client = async {
            assert!(matches!(
                Connection::connect(&url, Config::default()).await,
                Err(Error::Protocol(_))
            ));
            let mut ws = Connection::connect(&url, Config::default()).await.unwrap();
            assert!(matches!(ws.receive().await, Err(Error::Protocol(_))));
            assert_eq!(
                ws.send(Message::text("x")).await.unwrap_err().outcome,
                Transmission::NotSent
            );
        };
        tokio::join!(server, client);
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn idle_receive_can_yield_to_send_and_resume_in_order() {
    timeout(LIMIT, async {
        let (listener, url) = peer().await;
        let server = async {
            let mut ws = accept_async(accept(&listener).await).await.unwrap();
            assert_eq!(ws.next().await.unwrap().unwrap(), Message::text("request"));
            ws.send(Message::text("first")).await.unwrap();
            ws.send(Message::text("second")).await.unwrap();
            assert!(ws.next().await.unwrap().unwrap().is_close());
            ws.flush().await.unwrap();
        };
        let client = async {
            let mut ws = Connection::connect(&url, Config::default()).await.unwrap();
            let mut read = Box::pin(ws.receive());
            assert!(futures_util::poll!(read.as_mut()).is_pending());
            drop(read);
            ws.send(Message::text("request")).await.unwrap();
            assert_eq!(ws.receive().await.unwrap(), Message::text("first"));
            assert_eq!(ws.receive().await.unwrap(), Message::text("second"));
            ws.close().await.unwrap();
        };
        tokio::join!(server, client);
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn operation_deadlines_release_socket() {
    timeout(LIMIT, async {
        for action in ["read", "close", "handshake"] {
            let (listener, url) = peer().await;
            let server = async {
                let tcp = accept(&listener).await;
                let mut stream = if action == "handshake" {
                    tcp
                } else {
                    accept_async(tcp).await.unwrap().into_inner()
                };
                let mut sent = vec![];
                stream.read_to_end(&mut sent).await.unwrap();
                assert_eq!(sent.is_empty(), action == "read");
            };
            let client = async {
                let deadline = Duration::from_millis(75);
                let mut config = Config {
                    read_timeout: deadline,
                    close_timeout: deadline,
                    ..Config::default()
                };
                if action == "handshake" {
                    config.handshake_timeout = deadline;
                    assert!(matches!(
                        Connection::connect(&url, config).await,
                        Err(Error::Timeout("handshake"))
                    ));
                    return;
                }
                let mut ws = Connection::connect(&url, config).await.unwrap();
                match action {
                    "read" => assert!(matches!(ws.receive().await, Err(Error::Timeout("read")))),
                    _ => {
                        assert!(matches!(ws.close().await, Err(Error::Timeout("close"))));
                        return;
                    }
                }
                assert!(matches!(ws.receive().await, Err(Error::Closed)));
            };
            tokio::join!(server, client);
        }
    })
    .await
    .unwrap();
}
