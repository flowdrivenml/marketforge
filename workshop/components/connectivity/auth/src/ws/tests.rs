use super::*;
use crate::ws::HEARTBEAT;
use crate::{
    Environment::{self, *},
    sample::*,
};
use base64::prelude::*;
use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::{WebSocketStream, accept_async};

type Peer = WebSocketStream<TcpStream>;

async fn read(peer: &mut Peer) -> Value {
    let frame = peer.next().await.unwrap().unwrap();
    serde_json::from_str(frame.to_text().unwrap()).unwrap()
}

async fn connect(
    client: &mut Client<'_>,
    budget: &mut Budget,
    env: Environment,
    credentials: &Credentials<'_>,
) -> (u64, Peer, Value) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    client.peer = Some(listener.local_addr().unwrap());
    let time = clock(env);
    let (result, mut peer) = tokio::join!(client.connect(budget, credentials, &time), async {
        let (socket, _) = listener.accept().await.unwrap();
        accept_async(socket).await.unwrap()
    });
    let generation = result.unwrap();
    let login = read(&mut peer).await;
    (generation, peer, login)
}

async fn respond<'a>(
    client: &'a mut Client<'_>,
    generation: u64,
    peer: &mut Peer,
    text: &str,
) -> Result<Event<'a>, Error> {
    peer.send(Message::text(text.to_owned())).await.unwrap();
    client.receive(generation).await
}

const AUTH: &str = r#"{"op":"auth","success":true}"#;
const LOGIN: &str = r#"{"event":"login","code":"0","connId":"socket"}"#;

#[test]
fn login_matches_python_hmac_vectors_with_venue_specific_timestamp_units() {
    let bybit = Client::new(scope(BybitDemo), Service::Private).unwrap();
    assert_eq!(
        bybit.login(&hmac(BybitDemo), TIME).unwrap(),
        json!({"op":"auth","args":["marker-key",1700000005123_u64,"b89bec43227c3bb87a7b13400b3eb8825d485274da541ab5835cd5a164c999ac"]})
    );
    let okx = Client::new(scope(OkxDemo), Service::Private).unwrap();
    assert_eq!(
        okx.login(&hmac(OkxDemo), TIME).unwrap(),
        json!({"op":"login","args":[{"apiKey":"marker-key","passphrase":"marker-pass","timestamp":"1700000000","sign":"6FqqNr2CfA3h2pHPXZR9DkZAyEkt9vJ2LKW+fXBnLxQ="}]})
    );
    assert!(log::STATIC_MAX_LEVEL <= log::LevelFilter::Info);
}

#[tokio::test]
async fn bybit_wire_authentication_readiness_rejection_and_generation_fencing() {
    let mut budget = Budget::default();
    let mut client = Client::new(scope(BybitDemo), Service::Private).unwrap();
    let (g, mut peer, login) = connect(&mut client, &mut budget, BybitDemo, &hmac(BybitDemo)).await;
    assert_eq!(login["op"], "auth");
    assert_eq!(login["args"][0], "marker-key");
    let expires = login["args"][1].as_u64().unwrap();
    assert!((TIME + 5000..TIME + 30000 + 5000).contains(&expires));
    let tag = ring::hmac::sign(
        &ring::hmac::Key::new(ring::hmac::HMAC_SHA256, b"marker-secret"),
        format!("GET/realtime{expires}").as_bytes(),
    );
    assert_eq!(
        login["args"][2],
        tag.as_ref()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    );
    assert_eq!(
        client.subscribe(g, Channel::Orders).await,
        Err(Error::Pending.into())
    );
    assert_eq!(
        respond(&mut client, g, &mut peer, AUTH).await,
        Ok(Event::Authenticated)
    );
    assert_eq!(client.subscribe(g, Channel::Orders).await, Ok(1));
    assert_eq!(
        read(&mut peer).await,
        json!({"op":"subscribe","args":["order"],"req_id":"1"})
    );
    assert_eq!(
        respond(
            &mut client,
            g,
            &mut peer,
            r#"{"op":"subscribe","success":true,"req_id":"1"}"#
        )
        .await,
        Ok(Event::Ready(Channel::Orders))
    );
    assert_eq!(client.subscribe(g, Channel::Balance).await, Ok(2));
    read(&mut peer).await;
    assert_eq!(
        respond(
            &mut client,
            g,
            &mut peer,
            r#"{"op":"subscribe","success":false,"req_id":"2"}"#
        )
        .await,
        Ok(Event::Rejected(Channel::Balance))
    );
    assert!(client.ready(g, Channel::Orders));
    assert!(!client.ready(g, Channel::Balance));
    let raw = r#"{"topic":"order","data":[{"name":"marker"}]}"#;
    let event = respond(&mut client, g, &mut peer, raw).await.unwrap();
    assert_eq!(
        event,
        Event::Private {
            channel: Channel::Orders,
            payload: raw
        }
    );
    assert!(!format!("{event:?}").contains("marker"));
    peer.close(None).await.unwrap();
    assert_eq!(client.receive(g).await, Err(Error::Disconnected));
    assert!(!client.ready(g, Channel::Orders));
    assert_eq!(
        client
            .connect(&mut budget, &hmac(BybitDemo), &clock(BybitDemo))
            .await,
        Err(Error::Quota.into())
    );
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(2)).await;
    tokio::time::resume();
    let (next, mut next_peer, _) =
        connect(&mut client, &mut budget, BybitDemo, &hmac(BybitDemo)).await;
    assert_eq!(next, g + 1);
    assert_eq!(client.receive(g).await, Err(Error::Generation));
    assert_eq!(
        client.subscribe(next, Channel::Balance).await,
        Err(Error::Pending.into())
    );
    assert_eq!(
        respond(&mut client, next, &mut next_peer, AUTH).await,
        Ok(Event::Authenticated)
    );
    assert!(!client.ready(next, Channel::Orders));
}

#[tokio::test]
async fn okx_wire_and_channel_quota_revocation() {
    let mut client = Client::new(scope(OkxDemo), Service::Private).unwrap();
    let (g, mut peer, login) =
        connect(&mut client, &mut Budget::default(), OkxDemo, &hmac(OkxDemo)).await;
    let args = &login["args"][0];
    assert_eq!(args["apiKey"], "marker-key");
    assert_eq!(args["passphrase"], "marker-pass");
    let time = args["timestamp"].as_str().unwrap();
    ring::hmac::verify(
        &ring::hmac::Key::new(ring::hmac::HMAC_SHA256, b"marker-secret"),
        format!("{time}GET/users/self/verify").as_bytes(),
        &BASE64_STANDARD
            .decode(args["sign"].as_str().unwrap())
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        respond(&mut client, g, &mut peer, LOGIN).await,
        Ok(Event::Authenticated)
    );
    client.subscribe(g, Channel::Orders).await.unwrap();
    assert_eq!(
        read(&mut peer).await,
        json!({"op":"subscribe","id":"1","args":[{"channel":"orders","instType":"ANY"}]})
    );
    assert_eq!(
        respond(
            &mut client,
            g,
            &mut peer,
            r#"{"event":"subscribe","id":"1","arg":{"channel":"orders","instType":"ANY"}}"#
        )
        .await,
        Ok(Event::Ready(Channel::Orders))
    );
    assert_eq!(
        respond(
            &mut client,
            g,
            &mut peer,
            r#"{"event":"channel-conn-count-error","channel":"orders","connCount":"30"}"#
        )
        .await,
        Ok(Event::Rejected(Channel::Orders))
    );
    assert!(!client.ready(g, Channel::Orders));
    client.subscribe(g, Channel::Executions).await.unwrap();
    assert_eq!(
        read(&mut peer).await,
        json!({"op":"subscribe","id":"2","args":[{"channel":"fills"}]})
    );
    assert_eq!(
        respond(
            &mut client,
            g,
            &mut peer,
            r#"{"event":"error","id":"2","code":"64003"}"#
        )
        .await,
        Ok(Event::Rejected(Channel::Executions))
    );
}

#[tokio::test]
async fn trade_login_only_accepts_native_shape_and_checks_rsa() {
    let (credentials, public) = rsa();
    let mut client = Client::new(scope(BybitTestnet), Service::Trade).unwrap();
    let (g, mut peer, auth) = connect(
        &mut client,
        &mut Budget::default(),
        BybitTestnet,
        &credentials,
    )
    .await;
    let expires = auth["args"][1].as_u64().unwrap();
    verify_rsa(
        &public,
        format!("GET/realtime{expires}").as_bytes(),
        auth["args"][2].as_str().unwrap(),
    );
    assert_eq!(
        respond(
            &mut client,
            g,
            &mut peer,
            r#"{"op":"auth","retCode":0,"retMsg":"OK"}"#
        )
        .await,
        Ok(Event::Authenticated)
    );
    assert_eq!(
        client.subscribe(g, Channel::Balance).await,
        Err(Error::Unsupported.into())
    );
}

#[tokio::test]
async fn refused_login_and_mismatched_environment_never_disclose_or_replay() {
    let mut client = Client::new(scope(BybitTestnet), Service::Private).unwrap();
    let mut budget = Budget::default();
    assert_eq!(
        client
            .connect(&mut budget, &hmac(BybitDemo), &clock(BybitTestnet))
            .await,
        Err(Error::Credential.into())
    );
    let (g, mut peer, _) =
        connect(&mut client, &mut budget, BybitTestnet, &hmac(BybitTestnet)).await;
    let error = respond(
        &mut client,
        g,
        &mut peer,
        r#"{"op":"auth","success":false,"ret_msg":"marker-secret"}"#,
    )
    .await
    .unwrap_err();
    assert_eq!(error, Error::Rejected);
    assert!(!format!("{error} {error:?}").contains("marker"));
    assert_eq!(
        client.subscribe(g, Channel::Orders).await,
        Err(Error::Disconnected.into())
    );
}

#[tokio::test]
async fn cancellation_does_not_restart_ack_and_pong_deadlines() {
    for env in [BybitDemo, OkxDemo] {
        let mut client = Client::new(scope(env), Service::Private).unwrap();
        let (g, mut peer, _) = connect(&mut client, &mut Budget::default(), env, &hmac(env)).await;
        assert_eq!(
            respond(
                &mut client,
                g,
                &mut peer,
                if env == OkxDemo { LOGIN } else { AUTH }
            )
            .await,
            Ok(Event::Authenticated)
        );
        tokio::time::pause();
        tokio::time::advance(HEARTBEAT).await;
        tokio::select! {
            _=client.receive(g)=>panic!("missing pong"),
            msg=peer.next()=>assert_eq!(msg.unwrap().unwrap().to_text().unwrap(),if env==OkxDemo {"ping"} else {r#"{"op":"ping"}"#}),
        }
        tokio::time::advance(ACK).await;
        assert_eq!(client.receive(g).await, Err(Error::Timeout));
        tokio::time::resume();
    }
    let mut client = Client::new(scope(BybitDemo), Service::Private).unwrap();
    let (g, mut peer, _) = connect(
        &mut client,
        &mut Budget::default(),
        BybitDemo,
        &hmac(BybitDemo),
    )
    .await;
    peer.send(Message::Ping(vec![1].into())).await.unwrap();
    tokio::select! {
        _=client.receive(g)=>panic!("missing auth"),
        msg=peer.next()=>assert!(msg.unwrap().unwrap().is_pong()),
    }
    tokio::time::pause();
    tokio::time::advance(ACK).await;
    assert_eq!(client.receive(g).await, Err(Error::Timeout));
}

#[tokio::test]
async fn cancellation_during_blocked_write_retires_socket_and_fences_readiness() {
    let mut client = Client::new(scope(BybitDemo), Service::Private).unwrap();
    let (g, mut peer, _) = connect(
        &mut client,
        &mut Budget::default(),
        BybitDemo,
        &hmac(BybitDemo),
    )
    .await;
    respond(&mut client, g, &mut peer, AUTH).await.unwrap();
    client.subscribe(g, Channel::Balance).await.unwrap();
    read(&mut peer).await;
    respond(
        &mut client,
        g,
        &mut peer,
        r#"{"op":"subscribe","success":true,"req_id":"1"}"#,
    )
    .await
    .unwrap();
    assert!(client.ready(g, Channel::Balance));
    // Keep the receiver idle and fill even large OS send buffers. Drop the
    // first pending B01 send, without relying on a sleep or timer.
    let bytes = Message::binary(vec![0; 3 << 20]);
    for _ in 0..32 {
        if futures_util::FutureExt::now_or_never(client.send(Request::Ack, bytes.clone())).is_none()
        {
            break;
        }
    }
    assert_eq!(client.failed_transmission(), Some(Transmission::Uncertain));
    assert!(!client.ready(g, Channel::Balance));
    assert_eq!(client.receive(g).await, Err(Error::Disconnected));
}

#[test]
fn correlation_ignores_retired_generations_and_rejects_mismatched_replies() {
    let mut session = Session::new(scope(OkxDemo));
    let g = session.begin_login().unwrap();
    session.accept(g, LOGIN).unwrap();
    session.disconnect();
    let next = session.begin_login().unwrap();
    assert_eq!(session.accept(g, LOGIN), Err(Error::Generation));
    assert_eq!(session.accept(next, LOGIN), Ok(Event::Authenticated));
    session.begin_subscription(next, Channel::Orders).unwrap();
    assert_eq!(
        session.accept(
            next,
            r#"{"id":"1","event":"subscribe","arg":{"channel":"account"}}"#
        ),
        Err(Error::Correlation)
    );
    assert!(!session.ready(Channel::Orders));
    let g = session.begin_login().unwrap();
    session.accept(g, LOGIN).unwrap();
    session.begin_subscription(g, Channel::Orders).unwrap();
    assert_eq!(
        session.accept(
            g,
            r#"{"id":"2","event":"subscribe","arg":{"channel":"orders","instType":"ANY"}}"#
        ),
        Err(Error::Correlation)
    );
    assert!(!session.ready(Channel::Orders));
}

#[test]
fn rejected_requests_consume_the_connection_budget() {
    let mut session = Session::new(scope(OkxDemo));
    let g = session.begin_login().unwrap();
    session.accept(g, LOGIN).unwrap();
    for i in 1..=479 {
        assert_eq!(session.begin_subscription(g, Channel::Balance), Ok(i));
        assert_eq!(
            session.accept(
                g,
                &format!(r#"{{"id":"{i}","event":"error","code":"60012"}}"#)
            ),
            Ok(Event::Rejected(Channel::Balance))
        );
    }
    assert_eq!(
        session.begin_subscription(g, Channel::Balance),
        Err(Error::Quota)
    );
}

#[tokio::test]
async fn authenticated_session_pong_survives_transport_controls() {
    for env in [OkxDemo, BybitDemo] {
        let mut client = Client::new(scope(env), Service::Private).unwrap();
        let (g, mut peer, _) = connect(&mut client, &mut Budget::default(), env, &hmac(env)).await;
        respond(
            &mut client,
            g,
            &mut peer,
            if env == OkxDemo { LOGIN } else { AUTH },
        )
        .await
        .unwrap();
        let first = client.state.ping_due;
        for cycle in 0..3 {
            let due = first + HEARTBEAT * cycle;
            assert_eq!(client.state.deadline(), Some(due));
            tokio::time::pause();
            tokio::time::advance(due - Instant::now()).await;
            tokio::time::resume();
            let (result, ()) = tokio::join!(client.receive(g), async {
                let ping = peer.next().await.unwrap().unwrap();
                assert!(ping.is_text());
                peer.send(Message::Pong(vec![7].into())).await.unwrap();
                peer.send(Message::text(if env == OkxDemo {
                    "pong"
                } else {
                    r#"{"op":"pong","args":["1700000000123"]}"#
                }))
                .await
                .unwrap();
            });
            assert_eq!(result, Ok(Event::Heartbeat));
            assert_eq!(client.state.pong_due, None);
        }
    }
}

#[test]
fn okx_success_requires_the_entire_requested_argument() {
    for (channel, arg) in [
        (Channel::Balance, r#"{"channel":"account","ccy":"BTC"}"#),
        (Channel::Balance, r#"{"channel":"account","ccy":null}"#),
        (Channel::Balance, r#"{"channel":"account","instType":null}"#),
        (
            Channel::Balance,
            r#"{"channel":"account","extraParams":{"updateInterval":"0"}}"#,
        ),
        (
            Channel::Executions,
            r#"{"channel":"fills","instId":"BTC-USDT"}"#,
        ),
        (
            Channel::Orders,
            r#"{"channel":"orders","instType":"ANY","instId":"BTC-USDT"}"#,
        ),
        (
            Channel::Orders,
            r#"{"channel":"orders","instType":"ANY","instFamily":"BTC-USD"}"#,
        ),
        (
            Channel::Orders,
            r#"{"channel":"orders","instType":"SWAP","instType":"ANY"}"#,
        ),
        (Channel::Orders, r#"{"channel":"orders","instType":"SWAP"}"#),
        (Channel::Orders, r#"{"channel":"orders"}"#),
        (
            Channel::Positions,
            r#"{"channel":"positions","instType":"ANY","uly":"ETH-USD"}"#,
        ),
        (
            Channel::Positions,
            r#"{"channel":"positions","instType":"ANY","unknown":false}"#,
        ),
        (Channel::Positions, r#"["positions","ANY"]"#),
    ] {
        let mut session = Session::new(scope(OkxDemo));
        let g = session.begin_login().unwrap();
        session.accept(g, LOGIN).unwrap();
        let id = session.begin_subscription(g, channel).unwrap();
        let ack = format!(r#"{{"id":"{id}","event":"subscribe","arg":{arg}}}"#);
        assert!(
            matches!(
                session.accept(g, &ack),
                Err(Error::Correlation | Error::Protocol)
            ),
            "{arg}"
        );
        assert!(!session.ready(channel));
    }
}

#[test]
fn okx_exact_scope_ignores_retired_ack_and_preserves_private_metadata() {
    for (channel, arg) in [
        (Channel::Balance, r#"{"channel":"account"}"#),
        (Channel::Executions, r#"{"channel":"fills"}"#),
        (Channel::Orders, r#"{"instType":"ANY","channel":"orders"}"#),
        (
            Channel::Positions,
            r#"{"channel":"positions","instType":"ANY"}"#,
        ),
    ] {
        let mut session = Session::new(scope(OkxDemo));
        let old = session.begin_login().unwrap();
        session.accept(old, LOGIN).unwrap();
        let id = session.begin_subscription(old, channel).unwrap();
        session.disconnect();
        let g = session.begin_login().unwrap();
        session.accept(g, LOGIN).unwrap();
        assert_eq!(session.begin_subscription(g, channel), Ok(id));
        let ack = format!(r#"{{"id":"{id}","event":"subscribe","connId":"peer","arg":{arg}}}"#);
        assert_eq!(session.accept(old, &ack), Err(Error::Generation));
        assert!(!session.ready(channel));
        assert_eq!(session.accept(g, &ack), Ok(Event::Ready(channel)));
        let private = format!(
            r#"{{"arg":{{"channel":"{}","uid":"42","instId":"ETH-USDT","instType":"SPOT","ccy":"ETH"}},"data":[{{}}]}}"#,
            channel.name(true)
        );
        assert_eq!(
            session.accept(g, &private),
            Ok(Event::Private {
                channel,
                payload: &private
            })
        );
        let private = format!(
            r#"{{"arg":{{"channel":"{}","instType":null,"u\u0069d":"42"}},"data":[]}}"#,
            channel.name(true)
        );
        assert_eq!(
            session.accept(g, &private),
            Ok(Event::Private {
                channel,
                payload: &private
            })
        );
        assert!(session.ready(channel));
    }
}

#[tokio::test]
async fn cancelled_close_revokes_readiness() {
    let mut client = Client::new(scope(BybitDemo), Service::Private).unwrap();
    let (g, mut peer, _) = connect(
        &mut client,
        &mut Budget::default(),
        BybitDemo,
        &hmac(BybitDemo),
    )
    .await;
    respond(&mut client, g, &mut peer, AUTH).await.unwrap();
    client.subscribe(g, Channel::Balance).await.unwrap();
    read(&mut peer).await;
    respond(
        &mut client,
        g,
        &mut peer,
        r#"{"op":"subscribe","success":true,"req_id":"1"}"#,
    )
    .await
    .unwrap();
    assert!(client.ready(g, Channel::Balance));
    client.hold_close = true;
    peer.send(Message::Close(None)).await.unwrap();
    tokio::time::timeout(Duration::from_secs(2), async {
        while !client.observed_close {
            assert!(futures_util::FutureExt::now_or_never(client.receive(g)).is_none());
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    assert!(!client.ready(g, Channel::Balance));
    assert_eq!(client.receive(g).await, Err(Error::Disconnected));
}

#[tokio::test]
async fn late_poll_cannot_extend_heartbeat_window() {
    for env in [BybitDemo, OkxDemo] {
        for subscribe in [false, true] {
            let mut client = Client::new(scope(env), Service::Private).unwrap();
            let (g, mut peer, _) =
                connect(&mut client, &mut Budget::default(), env, &hmac(env)).await;
            respond(
                &mut client,
                g,
                &mut peer,
                if env == OkxDemo { LOGIN } else { AUTH },
            )
            .await
            .unwrap();
            tokio::time::pause();
            tokio::time::advance(HEARTBEAT + ACK).await;
            if subscribe {
                assert_eq!(
                    client
                        .subscribe(g, Channel::Balance)
                        .await
                        .unwrap_err()
                        .cause,
                    Error::Timeout
                );
            } else {
                assert_eq!(
                    futures_util::FutureExt::now_or_never(client.receive(g)),
                    Some(Err(Error::Timeout))
                );
            }
            tokio::time::resume();
        }
    }
}

#[tokio::test]
async fn subscription_services_due_ping() {
    let mut client = Client::new(scope(OkxDemo), Service::Private).unwrap();
    let (g, mut peer, _) =
        connect(&mut client, &mut Budget::default(), OkxDemo, &hmac(OkxDemo)).await;
    respond(&mut client, g, &mut peer, LOGIN).await.unwrap();
    tokio::time::pause();
    tokio::time::advance(HEARTBEAT + Duration::from_secs(2)).await;
    client.subscribe(g, Channel::Balance).await.unwrap();
    assert_eq!(
        peer.next().await.unwrap().unwrap().to_text().unwrap(),
        "ping"
    );
    read(&mut peer).await;
    tokio::time::advance(Duration::from_secs(3)).await;
    assert_eq!(client.receive(g).await, Err(Error::Timeout));
}

#[test]
fn positional_login_is_not_authentication() {
    for (env, service, head) in [
        (BybitDemo, Service::Private, r#""auth",null,true,null,null"#),
        (BybitTestnet, Service::Trade, r#""auth",null,null,0,null"#),
        (OkxDemo, Service::Private, r#"null,"login",null,null,"0""#),
    ] {
        let mut session = Session::new(scope(env));
        session.service = service;
        let g = session.begin_login().unwrap();
        let data = format!(" [{head},null,null,null,null,null,null,null]");
        assert_eq!(session.accept(g, &data), Err(Error::Protocol));
        assert!(!session.ready(Channel::Balance));
    }
}

#[test]
fn positional_subscription_and_data_are_not_events() {
    for env in [BybitDemo, BybitTestnet, OkxDemo] {
        let okx = env == OkxDemo;
        let ack = if okx {
            r#"{"id":"1","event":"subscribe","arg":{"channel":"account"}}"#
        } else {
            r#"{"op":"subscribe","success":true,"req_id":"1"}"#
        };
        let array_ack = if okx {
            r#"[null,"subscribe",null,null,null,null,null,"1",null,null,{"channel":"account"},null]"#
        } else {
            r#"["subscribe",null,true,null,null,"1",null,null,null,null,null,null]"#
        };
        let array_push = if okx {
            r#"[null,null,null,null,null,null,null,null,null,null,{"channel":"account"},[]]"#
        } else {
            r#"[null,null,null,null,null,null,null,null,"wallet",null,null,[]]"#
        };
        for payload in [
            array_ack,
            array_push,
            r#"{"event":"subscribe","id":"1","arg":["account"]}"#,
            r#"{"arg":["account"],"data":[]}"#,
        ] {
            if !okx && payload.starts_with('{') {
                continue;
            }
            let mut session = Session::new(scope(env));
            let g = session.begin_login().unwrap();
            session.accept(g, if okx { LOGIN } else { AUTH }).unwrap();
            session.begin_subscription(g, Channel::Balance).unwrap();
            if payload == array_push || payload.contains("data") {
                assert_eq!(session.accept(g, ack), Ok(Event::Ready(Channel::Balance)));
                let push = if okx {
                    r#"{"arg":{"channel":"account"},"data":[]}"#
                } else {
                    r#"{"topic":"wallet","data":[]}"#
                };
                assert!(matches!(session.accept(g, push), Ok(Event::Private { .. })));
            }
            assert_eq!(session.accept(g, payload), Err(Error::Protocol));
            assert!(!session.ready(Channel::Balance));
        }
    }
}

#[tokio::test]
async fn cancelled_preflight_ping_does_not_send_subscription() {
    let mut client = Client::new(scope(OkxDemo), Service::Private).unwrap();
    let (g, mut peer, _) =
        connect(&mut client, &mut Budget::default(), OkxDemo, &hmac(OkxDemo)).await;
    respond(&mut client, g, &mut peer, LOGIN).await.unwrap();
    client.hold_ping = true;
    tokio::time::pause();
    tokio::time::advance(HEARTBEAT).await;
    tokio::select! {
        result = client.subscribe(g, Channel::Balance) => panic!("{result:?}"),
        msg = peer.next() => assert_eq!(msg.unwrap().unwrap().to_text().unwrap(),"ping"),
    }
    assert_eq!(client.failed_transmission(), Some(Transmission::NotSent));
    assert_eq!(client.state.request, 0);
    assert_eq!(client.receive(g).await, Err(Error::Disconnected));
}

#[tokio::test(start_paused = true)]
async fn standalone_heartbeat_cycles_are_scheduled_and_fenced() {
    for (env, login, ping, pong) in [
        (BybitDemo, AUTH, r#"{"op":"ping"}"#, r#"{"op":"pong"}"#),
        (OkxDemo, LOGIN, "ping", "pong"),
    ] {
        let mut session = Session::new(scope(env));
        let g = session.begin_login().unwrap();
        session.accept(g, login).unwrap();
        let start = Instant::now();
        for cycle in 1..=3 {
            let due = start + HEARTBEAT * cycle;
            assert_eq!(session.deadline(), Some(due));
            tokio::time::advance(due - Instant::now() + Duration::from_secs(2)).await;
            assert_eq!(session.heartbeat(g - 1), Err(Error::Generation));
            assert_eq!(session.heartbeat(g), Ok(Some(ping)));
            assert_eq!(session.deadline(), Some(due + ACK));
            assert_eq!(session.heartbeat(g), Ok(None));
            assert_eq!(session.accept(g - 1, pong), Err(Error::Generation));
            assert_eq!(session.accept(g, pong), Ok(Event::Heartbeat));
        }
        assert_eq!(session.accept(g, pong), Err(Error::Correlation));
        assert_eq!(session.deadline(), None);
        let g = session.begin_login().unwrap();
        session.accept(g, login).unwrap();
        tokio::time::advance(HEARTBEAT).await;
        assert_eq!(session.heartbeat(g), Ok(Some(ping)));
        tokio::time::advance(ACK).await;
        assert_eq!(session.accept(g, pong), Err(Error::Timeout));
        assert_eq!(session.heartbeat(g), Err(Error::Disconnected));
    }
}

#[cfg(feature = "orders")]
#[tokio::test]
async fn g03_socket_orders_use_authenticated_owners_and_disjoint_ids() {
    use crate::orders::Outcome;
    for env in [BybitTestnet, OkxDemo] {
        let okx = env == OkxDemo;
        let mut client = Client::new(
            scope(env),
            if okx {
                Service::Private
            } else {
                Service::Trade
            },
        )
        .unwrap();
        let mut budget = Budget::default();
        let (g, mut peer, _) = connect(&mut client, &mut budget, env, &hmac(env)).await;
        assert_eq!(
            respond(
                &mut client,
                g,
                &mut peer,
                if okx {
                    LOGIN
                } else {
                    r#"{"op":"auth","retCode":0}"#
                }
            )
            .await,
            Ok(Event::Authenticated)
        );
        for batch in [false, true] {
            for index in 0..3 {
                let n = client
                    .order(
                        g,
                        &mut budget,
                        &clock(env),
                        operation(env, true, batch, index),
                    )
                    .await
                    .unwrap();
                let wire = read(&mut peer).await;
                let (op, args) = expected(env, true, batch, index);
                assert_eq!(wire["op"], op);
                assert_eq!(wire["args"], args);
                let id = format!("o{n}");
                assert_eq!(wire[if okx { "id" } else { "reqId" }], id);
                let response = if okx {
                    let mut data = vec![json!({"ordId":"42","clOrdId":"L1","sCode":"0"})];
                    if batch {
                        data.push(json!({"ordId":"43","clOrdId":"L2","sCode":"0"}))
                    }
                    json!({"op":op,"id":id,"code":"0","data":data})
                } else if batch {
                    json!({"op":op,"reqId":id,"retCode":0,"data":{"list":[{"orderId":"42","orderLinkId":"L1"},{"orderId":"43","orderLinkId":"L2"}]},"retExtInfo":{"list":[{"code":0},{"code":0}]}})
                } else {
                    json!({"op":op,"reqId":id,"retCode":0,"data":{"orderId":"42","orderLinkId":"L1"}})
                };
                let Event::Order { request, report } =
                    respond(&mut client, g, &mut peer, &response.to_string())
                        .await
                        .unwrap()
                else {
                    panic!()
                };
                assert_eq!(request, n);
                assert!(
                    report
                        .items
                        .iter()
                        .all(|i| i.outcome == Outcome::Acknowledged)
                );
            }
        }
    }
}

#[cfg(feature = "orders")]
#[tokio::test]
async fn g03_independent_owners_interleave_and_retire_late_replies() {
    let mut budget = Budget::default();
    let mut a = Client::new(scope(OkxDemo), Service::Private).unwrap();
    let mut b = Client::new(scope(OkxDemo), Service::Private).unwrap();
    let mut other = Budget::default();
    let (g, mut pa, _) = connect(&mut a, &mut budget, OkxDemo, &hmac(OkxDemo)).await;
    let (h, mut pb, _) = connect(&mut b, &mut other, OkxDemo, &hmac(OkxDemo)).await;
    assert_eq!(g, h);
    for (client, peer) in [(&mut a, &mut pa), (&mut b, &mut pb)] {
        respond(client, g, peer, LOGIN).await.unwrap();
        client.subscribe(g, Channel::Orders).await.unwrap();
        assert_eq!(read(peer).await["id"], "1");
        assert_eq!(
            client
                .order(
                    g,
                    &mut budget,
                    &clock(OkxDemo),
                    operation(OkxDemo, true, false, 2)
                )
                .await,
            Ok(1)
        );
        assert_eq!(read(peer).await["id"], "o1");
        assert!(!client.ready(g, Channel::Orders));
    }
    let reply = r#"{"id":"o1","op":"cancel-order","code":"0","data":[{"ordId":"42","clOrdId":"L1","sCode":"0"}]}"#;
    assert_eq!(
        respond(
            &mut a,
            g,
            &mut pa,
            r#"{"event":"subscribe","id":"1","arg":{"channel":"orders","instType":"ANY"}}"#
        )
        .await,
        Ok(Event::Ready(Channel::Orders))
    );
    assert!(matches!(
        respond(
            &mut a,
            g,
            &mut pa,
            r#"{"arg":{"channel":"orders","instType":"ANY"},"data":[]}"#
        )
        .await,
        Ok(Event::Private { .. })
    ));
    assert!(matches!(
        respond(&mut a, g, &mut pa, reply).await,
        Ok(Event::Order { request: 1, .. })
    ));
    assert!(!b.ready(h, Channel::Orders));
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(4)).await;
    assert_eq!(b.receive(h).await, Err(Error::Timeout));
    tokio::time::resume();
    let (next, mut peer, _) = connect(&mut b, &mut other, OkxDemo, &hmac(OkxDemo)).await;
    assert!(next > h);
    respond(&mut b, next, &mut peer, LOGIN).await.unwrap();
    assert_eq!(
        b.order(
            next,
            &mut budget,
            &clock(OkxDemo),
            operation(OkxDemo, true, false, 2)
        )
        .await,
        Ok(2)
    );
    assert_eq!(read(&mut peer).await["id"], "o2");
    assert_eq!(b.receive(h).await, Err(Error::Generation));
    assert_eq!(
        respond(&mut b, next, &mut peer, reply).await,
        Err(Error::Protocol)
    );
}

#[cfg(feature = "orders")]
#[tokio::test]
async fn g03_cancel_order_during_preflight_and_after_peer_observation() {
    for preflight in [true, false] {
        let mut client = Client::new(scope(OkxDemo), Service::Private).unwrap();
        let mut budget = Budget::default();
        let (g, mut peer, _) = connect(&mut client, &mut budget, OkxDemo, &hmac(OkxDemo)).await;
        respond(&mut client, g, &mut peer, LOGIN).await.unwrap();
        tokio::time::pause();
        if preflight {
            tokio::time::advance(HEARTBEAT).await;
        }
        client.hold_ping = preflight;
        client.hold_order = !preflight;
        let time = clock(OkxDemo);
        tokio::select! {
        _=client.order(g,&mut budget,&time,operation(OkxDemo,true,false,0))=>panic!(),
        msg=peer.next()=>{
        let frame=msg.unwrap().unwrap();
        if preflight{assert_eq!(frame.to_text().unwrap(),"ping")}
        else{assert!(frame.to_text().unwrap().contains("\"op\":\"order\""))}
        }}
        assert_eq!(
            client.failed_transmission(),
            Some(if preflight {
                Transmission::NotSent
            } else {
                Transmission::Uncertain
            })
        );
        assert_eq!(budget.orders.len(), usize::from(!preflight));
        assert_eq!(client.receive(g).await, Err(Error::Disconnected));
        tokio::time::resume();
    }
}

#[tokio::test]
async fn contradictory_subscription_cannot_grant_readiness() {
    let bad = r#"{"op":"subscribe","req_id":"1","success":true,"retCode":10001}"#;
    let mut client = Client::new(scope(BybitDemo), Service::Private).unwrap();
    let (g, mut peer, _) = connect(
        &mut client,
        &mut Budget::default(),
        BybitDemo,
        &hmac(BybitDemo),
    )
    .await;
    respond(&mut client, g, &mut peer, AUTH).await.unwrap();
    client.subscribe(g, Channel::Orders).await.unwrap();
    assert_eq!(read(&mut peer).await["req_id"], "1");
    assert_eq!(
        respond(&mut client, g, &mut peer, bad).await,
        Err(Error::Protocol)
    );
    assert!(!client.state.ready(Channel::Orders));
    let mut state = Session::new(scope(BybitDemo));
    let g = state.begin_login().unwrap();
    state.accept(g, AUTH).unwrap();
    state.begin_subscription(g, Channel::Orders).unwrap();
    assert_eq!(state.accept(g, bad), Err(Error::Protocol));
    assert!(!state.ready(Channel::Orders));
}

#[tokio::test]
async fn anonymous_probes_require_consistent_service_specific_pongs() {
    for (service, login, payload, valid) in [
        (
            Service::Private,
            AUTH,
            r#"{"op":"pong","req_id":null}"#,
            false,
        ),
        (
            Service::Private,
            AUTH,
            r#"{"op":"pong","success":null}"#,
            false,
        ),
        (
            Service::Private,
            AUTH,
            r#"{"op":"pong","id":"wrong"}"#,
            false,
        ),
        (
            Service::Private,
            AUTH,
            r#"{"op":"pong","reqId":"wrong"}"#,
            false,
        ),
        (
            Service::Trade,
            r#"{"op":"auth","retCode":0}"#,
            r#"{"op":"pong","retCode":10001}"#,
            false,
        ),
        (
            Service::Private,
            AUTH,
            r#"{"op":"pong","req_id":"other"}"#,
            false,
        ),
        (
            Service::Private,
            AUTH,
            r#"{"op":"pong","success":false}"#,
            false,
        ),
        (
            Service::Private,
            AUTH,
            r#"{"op":"pong","retCode":10001}"#,
            false,
        ),
        (
            Service::Private,
            AUTH,
            r#"{"op":"pong","req_id":"","success":true}"#,
            true,
        ),
        (
            Service::Trade,
            r#"{"op":"auth","retCode":0}"#,
            r#"{"op":"pong","retCode":0,"success":false}"#,
            false,
        ),
        (
            Service::Trade,
            r#"{"op":"auth","retCode":0}"#,
            r#"{"op":"pong","retCode":0,"req_id":"other"}"#,
            false,
        ),
        (
            Service::Trade,
            r#"{"op":"auth","retCode":0}"#,
            r#"{"op":"pong","retCode":0}"#,
            true,
        ),
        (
            Service::Trade,
            r#"{"op":"auth","retCode":0,"retMsg":"OK","connId":"peer"}"#,
            r#"{"op":"pong","retCode":0,"data":["1711002002529"],"connId":"peer"}"#,
            true,
        ),
        (
            Service::Trade,
            r#"{"op":"auth","retCode":0,"retMsg":"OK","connId":"peer"}"#,
            r#"{"op":"pong","retCode":0,"data":["abc"],"connId":"peer"}"#,
            false,
        ),
        (
            Service::Trade,
            r#"{"op":"auth","retCode":0,"retMsg":"OK","connId":"peer"}"#,
            r#"{"op":"pong","retCode":0,"data":[],"connId":"peer"}"#,
            false,
        ),
        (
            Service::Trade,
            r#"{"op":"auth","retCode":0,"retMsg":"OK","connId":"peer"}"#,
            r#"{"op":"pong","retCode":0,"data":[{}],"connId":"peer"}"#,
            false,
        ),
        (
            Service::Trade,
            r#"{"op":"auth","retCode":0,"retMsg":"OK","connId":"peer"}"#,
            r#"{"op":"pong","retCode":0,"data":[123],"connId":"peer"}"#,
            false,
        ),
        (
            Service::Trade,
            r#"{"op":"auth","retCode":0,"retMsg":"OK","connId":"peer"}"#,
            r#"{"op":"pong","retCode":0,"data":["1","2"],"connId":"peer"}"#,
            false,
        ),
        (
            Service::Trade,
            r#"{"op":"auth","retCode":0,"retMsg":"OK","connId":"peer"}"#,
            r#"{"op":"pong","retCode":0,"data":null,"connId":"peer"}"#,
            false,
        ),
    ] {
        let env = BybitTestnet;
        let mut state = Session::new(scope(env));
        state.service = service;
        let g = state.begin_login().unwrap();
        state.accept(g, login).unwrap();
        let mut client = Client::new(scope(env), service).unwrap();
        let (generation, mut peer, _) =
            connect(&mut client, &mut Budget::default(), env, &hmac(env)).await;
        respond(&mut client, generation, &mut peer, login)
            .await
            .unwrap();
        tokio::time::pause();
        tokio::time::advance(HEARTBEAT).await;
        tokio::time::resume();
        assert!(state.heartbeat(g).unwrap().is_some());
        let expected = if valid {
            Ok(Event::Heartbeat)
        } else {
            Err(Error::Protocol)
        };
        assert_eq!(state.accept(g, payload), expected);
        let (actual, ()) = tokio::join!(client.receive(generation), async {
            assert_eq!(read(&mut peer).await, json!({"op":"ping"}));
            peer.send(Message::text(payload)).await.unwrap();
        });
        assert_eq!(actual, expected);
        assert_eq!(state.deadline().is_some(), valid);
        assert_eq!(client.state.deadline().is_some(), valid);
    }
}

#[tokio::test]
async fn okx_push_cannot_double_as_control() {
    for (subscribe, bad) in [
        (
            false,
            r#"{"event":"login","code":"0","arg":{"channel":"orders"},"data":[{}]}"#,
        ),
        (
            true,
            r#"{"event":"subscribe","id":"1","arg":{"channel":"orders","instType":"ANY"},"data":[{}]}"#,
        ),
    ] {
        let mut state = Session::new(scope(OkxDemo));
        let generation = state.begin_login().unwrap();
        let mut client = Client::new(scope(OkxDemo), Service::Private).unwrap();
        let (g, mut peer, _) =
            connect(&mut client, &mut Budget::default(), OkxDemo, &hmac(OkxDemo)).await;
        if subscribe {
            state.accept(generation, LOGIN).unwrap();
            state
                .begin_subscription(generation, Channel::Orders)
                .unwrap();
            respond(&mut client, g, &mut peer, LOGIN).await.unwrap();
            client.subscribe(g, Channel::Orders).await.unwrap();
            assert_eq!(read(&mut peer).await["id"], "1");
        }
        assert_eq!(state.accept(generation, bad), Err(Error::Protocol));
        assert_eq!(
            respond(&mut client, g, &mut peer, bad).await,
            Err(Error::Protocol)
        );
        assert!(!state.ready(Channel::Orders));
        assert!(!client.state.ready(Channel::Orders));
    }
}

#[tokio::test]
async fn revision_private_push_separation() {
    for (env, login, ack, bad) in [
        (
            OkxDemo,
            LOGIN,
            r#"{"event":"subscribe","id":"1","arg":{"channel":"orders","instType":"ANY"}}"#,
            r#"{"arg":{"channel":"orders"},"data":[],"id":"o1","code":"1"}"#,
        ),
        (
            BybitDemo,
            AUTH,
            r#"{"op":"subscribe","req_id":"1","success":true}"#,
            r#"{"topic":"order","data":[],"req_id":"1","success":false}"#,
        ),
    ] {
        let mut c = Client::new(scope(env), Service::Private).unwrap();
        let (g, mut peer, _) = connect(&mut c, &mut Budget::default(), env, &hmac(env)).await;
        respond(&mut c, g, &mut peer, login).await.unwrap();
        c.subscribe(g, Channel::Orders).await.unwrap();
        read(&mut peer).await;
        respond(&mut c, g, &mut peer, ack).await.unwrap();
        assert!(c.ready(g, Channel::Orders));
        let good = if env == OkxDemo {
            r#"{"arg":{"channel":"orders","instId":"X"},"data":[{"code":"1"}]}"#
        } else {
            r#"{"topic":"order","id":"update","data":[{"success":false}]}"#
        };
        assert!(matches!(
            respond(&mut c, g, &mut peer, good).await,
            Ok(Event::Private { .. })
        ));
        assert_eq!(
            respond(&mut c, g, &mut peer, bad).await,
            Err(Error::Protocol)
        );
        assert!(!c.ready(g, Channel::Orders));
        let mut state = Session::new(scope(env));
        let generation = state.begin_login().unwrap();
        state.accept(generation, login).unwrap();
        state
            .begin_subscription(generation, Channel::Orders)
            .unwrap();
        state.accept(generation, ack).unwrap();
        assert_eq!(state.accept(generation, bad), Err(Error::Protocol));
        for field in if env == OkxDemo {
            ["\"id\":\"o1\"", "\"code\":\"1\"", "\"event\":null"]
        } else {
            ["\"req_id\":\"1\"", "\"success\":false", "\"op\":null"]
        } {
            let mut s = Session::new(scope(env));
            let n = s.begin_login().unwrap();
            s.accept(n, login).unwrap();
            s.begin_subscription(n, Channel::Orders).unwrap();
            s.accept(n, ack).unwrap();
            let mixed = good.replacen('{', &format!("{{{field},"), 1);
            assert_eq!(s.accept(n, &mixed), Err(Error::Protocol));
            assert!(!s.ready(Channel::Orders));
        }
    }
}

#[cfg(feature = "orders")]
#[tokio::test]
async fn revision_expiry_before_receive() {
    for action in [
        "ready",
        "order",
        "subscribe",
        "receive",
        "heartbeat",
        "mixed",
        "channel",
        "push",
        "wrong",
        "connect",
    ] {
        let mut c = Client::new(scope(OkxDemo), Service::Private).unwrap();
        let mut budget = Budget::default();
        let (g, mut peer, _) = connect(&mut c, &mut budget, OkxDemo, &hmac(OkxDemo)).await;
        respond(&mut c, g, &mut peer, LOGIN).await.unwrap();
        c.subscribe(g, Channel::Orders).await.unwrap();
        read(&mut peer).await;
        respond(
            &mut c,
            g,
            &mut peer,
            r#"{"event":"subscribe","id":"1","arg":{"channel":"orders","instType":"ANY"}}"#,
        )
        .await
        .unwrap();
        let request = || operation(OkxDemo, true, false, 2);
        let unresolved = request().unresolved();
        c.order(g, &mut budget, &clock(OkxDemo), request())
            .await
            .unwrap();
        assert_eq!(read(&mut peer).await["id"], "o1");
        let charges = budget.orders.len();
        if matches!(action, "mixed" | "push" | "wrong" | "channel") {
            let mixed = r#"{"arg":{"channel":"orders"},"id":"o1","op":"cancel-order","code":"0","data":[{"ordId":"42","clOrdId":"L1","sCode":"0"}]}"#;
            let mixed = match action {
                "channel" => {
                    r#"{"channel":"orders","id":"o1","op":"cancel-order","code":"0","data":[{"ordId":"42","clOrdId":"L1","sCode":"0"}]}"#
                }
                "push" => r#"{"arg":{"channel":"orders"},"data":[],"id":"o1","code":"1"}"#,
                "wrong" => r#"{"arg":{"channel":"orders"},"data":[],"id":"o9","code":"1"}"#,
                _ => mixed,
            };
            assert_eq!(
                respond(&mut c, g, &mut peer, mixed).await,
                Err(Error::Protocol)
            );
        } else {
            tokio::time::pause();
            let until = c.order.as_ref().unwrap().1;
            tokio::time::advance(until - Instant::now() - Duration::from_nanos(1)).await;
            assert!(c.ready(g, Channel::Orders));
            assert_eq!(
                c.order(g, &mut budget, &clock(OkxDemo), request())
                    .await
                    .unwrap_err()
                    .cause,
                Error::Pending
            );
            tokio::time::advance(Duration::from_nanos(1)).await;
            assert_eq!(Instant::now(), until);
            assert_eq!(c.check(g + 1), Err(Error::Generation));
            assert!(c.active.is_some());
            match action {
                "connect" => assert_eq!(
                    c.connect(&mut budget, &hmac(OkxDemo), &clock(OkxDemo))
                        .await
                        .unwrap_err()
                        .cause,
                    Error::Timeout
                ),
                "heartbeat" => assert_eq!(c.heartbeat(g), Err(Error::Timeout)),
                "ready" => {
                    assert!(!c.ready(g, Channel::Orders));
                    assert_eq!(c.check(g), Err(Error::Timeout));
                }
                "order" => assert_eq!(
                    c.order(g, &mut budget, &clock(OkxDemo), request())
                        .await
                        .unwrap_err()
                        .cause,
                    Error::Timeout
                ),
                "subscribe" => assert_eq!(
                    c.subscribe(g, Channel::Balance).await.unwrap_err().cause,
                    Error::Timeout
                ),
                _ => assert_eq!(c.receive(g).await, Err(Error::Timeout)),
            }
            tokio::time::resume();
        }
        assert!(c.active.is_none() && c.report.is_none());
        if matches!(action, "order" | "subscribe" | "connect") {
            assert_eq!(c.failed_transmission(), Some(Transmission::NotSent));
        }
        assert_eq!(budget.orders.len(), charges);
        assert_eq!(c.serial, 1);
        assert_eq!(
            unresolved.items[0].outcome,
            crate::orders::Outcome::Unresolved
        );
        assert!(!matches!(
            tokio::time::timeout(Duration::from_secs(1), peer.next()).await,
            Ok(Some(Ok(_))) | Err(_)
        ));
    }
}

#[cfg(feature = "orders")]
#[tokio::test]
async fn trade_expiry_fences_queued_success() {
    let env = BybitTestnet;
    let mut c = Client::new(scope(env), Service::Trade).unwrap();
    let mut budget = Budget::default();
    let (g, mut peer, _) = connect(&mut c, &mut budget, env, &hmac(env)).await;
    respond(&mut c, g, &mut peer, r#"{"op":"auth","retCode":0}"#)
        .await
        .unwrap();
    let req = || operation(env, true, false, 2);
    c.order(g, &mut budget, &clock(env), req()).await.unwrap();
    assert_eq!(read(&mut peer).await["reqId"], "o1");
    peer.send(Message::text(r#"{"reqId":"o1","op":"order.cancel","retCode":0,"data":{"orderId":"42","orderLinkId":"L1"}}"#)).await.unwrap();
    tokio::time::pause();
    tokio::time::advance(c.order.as_ref().unwrap().1 - Instant::now()).await;
    assert_eq!(
        c.order(g, &mut budget, &clock(env), req())
            .await
            .unwrap_err()
            .cause,
        Error::Timeout
    );
    assert!(c.active.is_none() && c.report.is_none());
    assert_eq!(c.receive(g).await, Err(Error::Disconnected));
    assert_eq!(c.serial, 1);
}

// Review of b3bd69ea. Simulated peers only. Run with websocket and orders.
#[cfg(feature = "orders")]
async fn check_pre_dispatch(kind: &str) {
    use tokio::io::AsyncWriteExt;
    tokio::time::timeout(Duration::from_secs(8), async {
        let mut c = Client::new(scope(OkxDemo), Service::Private).unwrap();
        let mut budget = Budget::default();
        let (g, mut peer, _) = connect(&mut c, &mut budget, OkxDemo, &hmac(OkxDemo)).await;
        let second = match kind {
            "order" => concat!(
                r#"{"id":"o1","op":"cancel-order","code":"0","#,
                r#""data":[{"ordId":"42","clOrdId":"L1","sCode":"0"}]}"#
            ),
            "subscribe" => concat!(
                r#"{"event":"subscribe","id":"1","#,
                r#""arg":{"channel":"orders","instType":"ANY"}}"#
            ),
            _ => "pong",
        };
        let mut bytes = Vec::new();
        for t in [LOGIN, second] {
            assert!(t.len() < 126);
            bytes.extend_from_slice(&[0x81, t.len() as u8]);
            bytes.extend_from_slice(t.as_bytes());
        }
        peer.get_mut().write_all(&bytes).await.unwrap();
        assert_eq!(c.receive(g).await, Ok(Event::Authenticated));
        // Observe B01's read boundary independently of TCP segmentation.
        // Marking is diagnostic only. No pending state is injected.
        c.active.as_mut().unwrap().socket.mark_input();
        match kind {
            "order" => {
                c.order(
                    g,
                    &mut budget,
                    &clock(OkxDemo),
                    operation(OkxDemo, true, false, 2),
                )
                .await
                .unwrap();
                assert_eq!(read(&mut peer).await["id"], "o1");
            }
            "subscribe" => {
                c.subscribe(g, Channel::Orders).await.unwrap();
                assert_eq!(read(&mut peer).await["id"], "1");
            }
            _ => {
                tokio::time::pause();
                tokio::time::advance(c.state.ping_due - Instant::now()).await;
            }
        }

        let e = c.receive(g).await;
        let observed = match &e {
            Ok(Event::Order { report, .. }) => {
                format!("{e:?} outcome {:?}", report.items[0].outcome)
            }
            _ => format!("{e:?}"),
        };
        if e.is_ok() {
            let buffered = c.active.as_ref().unwrap().socket.received_before_send();
            assert!(buffered, "inconclusive trace: frame split across reads");
            panic!("{kind}: accepted a pre-dispatch frame as {observed}");
        }
        assert!(!c.ready(g, Channel::Orders));
    })
    .await
    .unwrap()
}

#[cfg(feature = "orders")]
#[tokio::test]
async fn audit_stale_order() {
    check_pre_dispatch("order").await
}

#[cfg(feature = "orders")]
#[tokio::test]
async fn audit_stale_heartbeat() {
    check_pre_dispatch("heartbeat").await
}

#[cfg(feature = "orders")]
#[tokio::test]
async fn audit_stale_subscribe() {
    check_pre_dispatch("subscribe").await
}

async fn check_mixed_ack(env: Environment, login: &str, ack: &str) {
    tokio::time::timeout(Duration::from_secs(8), async {
        let mut c = Client::new(scope(env), Service::Private).unwrap();
        let (g, mut peer, _) = connect(&mut c, &mut Budget::default(), env, &hmac(env)).await;
        respond(&mut c, g, &mut peer, login).await.unwrap();
        c.subscribe(g, Channel::Orders).await.unwrap();
        read(&mut peer).await;
        assert_eq!(
            respond(&mut c, g, &mut peer, ack).await,
            Err(Error::Protocol)
        );
        assert!(!c.ready(g, Channel::Orders));
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn audit_okx_null_data() {
    check_mixed_ack(
        OkxDemo,
        LOGIN,
        r#"{"event":"subscribe","id":"1","arg":{"channel":"orders","instType":"ANY"},"data":null}"#,
    )
    .await
}

#[tokio::test]
async fn audit_bybit_conflicting_selector() {
    check_mixed_ack(
        BybitDemo,
        AUTH,
        r#"{"op":"subscribe","req_id":"1","success":true,"arg":{"channel":"orders"},"data":[]}"#,
    )
    .await
}

// Exercise only the production dispatch boundaries, without diagnostic marks.
async fn coalesce(peer: &mut Peer, frames: &[&str]) {
    use tokio::io::AsyncWriteExt;
    let mut bytes = vec![];
    for frame in frames {
        assert!(frame.len() < 126);
        bytes.extend([0x81, frame.len() as u8]);
        bytes.extend(frame.as_bytes());
    }
    peer.get_mut().write_all(&bytes).await.unwrap();
}

#[tokio::test]
async fn stale_private_controls_without_marks() {
    for (env, login, ack, pong) in [
        (
            BybitDemo,
            AUTH,
            r#"{"op":"subscribe","req_id":"1","success":true}"#,
            r#"{"op":"pong","success":true}"#,
        ),
        (
            OkxDemo,
            LOGIN,
            r#"{"event":"subscribe","id":"1","arg":{"channel":"orders","instType":"ANY"}}"#,
            "pong",
        ),
    ] {
        for early in [ack, pong] {
            let mut c = Client::new(scope(env), Service::Private).unwrap();
            let (g, mut peer, _) = connect(&mut c, &mut Budget::default(), env, &hmac(env)).await;
            coalesce(&mut peer, &[login, early]).await;
            assert_eq!(c.receive(g).await, Ok(Event::Authenticated));
            if early == ack {
                c.subscribe(g, Channel::Orders).await.unwrap();
                read(&mut peer).await;
            } else {
                tokio::time::pause();
                tokio::time::advance(c.state.ping_due - Instant::now()).await;
            }
            assert_eq!(c.receive(g).await, Err(Error::Correlation));
            assert_eq!(c.receive(g).await, Err(Error::Disconnected));
            assert!(!c.ready(g, Channel::Orders));
            if early == pong {
                tokio::time::resume();
            }
        }
    }
}

#[cfg(feature = "orders")]
#[tokio::test]
async fn order_and_subscription_have_independent_boundaries() {
    let count = r#"{"event":"channel-conn-count","channel":"orders","connCount":"1"}"#;
    let ack = r#"{"event":"subscribe","id":"1","arg":{"channel":"orders","instType":"ANY"}}"#;
    let order = r#"{"id":"o1","op":"cancel-order","code":"0","data":[{"ordId":"42","clOrdId":"L1","sCode":"0"}]}"#;
    for order_first in [true, false] {
        let mut c = Client::new(scope(OkxDemo), Service::Private).unwrap();
        let mut budget = Budget::default();
        let (g, mut peer, _) = connect(&mut c, &mut budget, OkxDemo, &hmac(OkxDemo)).await;
        respond(&mut c, g, &mut peer, LOGIN).await.unwrap();
        for first in [true, false] {
            if first == order_first {
                c.order(
                    g,
                    &mut budget,
                    &clock(OkxDemo),
                    operation(OkxDemo, true, false, 2),
                )
                .await
                .unwrap();
                assert_eq!(read(&mut peer).await["id"], "o1");
            } else {
                c.subscribe(g, Channel::Orders).await.unwrap();
                assert_eq!(read(&mut peer).await["id"], "1");
            }
            if first {
                let frames = if order_first {
                    [count, order, ack]
                } else {
                    [count, ack, order]
                };
                coalesce(&mut peer, &frames).await;
                assert_eq!(c.receive(g).await, Ok(Event::Count));
            }
        }
        if order_first {
            assert!(matches!(
                c.receive(g).await,
                Ok(Event::Order { request: 1, .. })
            ));
        } else {
            assert_eq!(c.receive(g).await, Ok(Event::Ready(Channel::Orders)));
        }
        assert_eq!(c.receive(g).await, Err(Error::Correlation));
        assert_eq!(c.receive(g).await, Err(Error::Disconnected));
        assert!(!c.ready(g, Channel::Orders));
        assert!(c.report.is_none());
        assert_eq!(c.serial, 1);
        assert_eq!(c.failed_transmission(), None);
    }
}

#[cfg(feature = "orders")]
#[tokio::test]
async fn stale_trade_reply_without_marks() {
    let env = BybitTestnet;
    for code in [0, 10001] {
        let mut c = Client::new(scope(env), Service::Trade).unwrap();
        let mut budget = Budget::default();
        let (g, mut peer, _) = connect(&mut c, &mut budget, env, &hmac(env)).await;
        let reply = format!(
            r#"{{"reqId":"o1","op":"order.cancel","retCode":{code},"data":{{"orderId":"42","orderLinkId":"L1"}}}}"#
        );
        coalesce(&mut peer, &[r#"{"op":"auth","retCode":0}"#, &reply]).await;
        assert_eq!(c.receive(g).await, Ok(Event::Authenticated));
        c.order(g, &mut budget, &clock(env), operation(env, true, false, 2))
            .await
            .unwrap();
        assert_eq!(read(&mut peer).await["reqId"], "o1");
        assert_eq!(c.receive(g).await, Err(Error::Correlation));
        assert!(c.active.is_none() && c.report.is_none());
    }
}

#[tokio::test]
async fn private_controls_exclude_foreign_selectors() {
    for (env, login, ack) in [
        (
            BybitDemo,
            AUTH,
            r#"{"op":"subscribe","req_id":"1","success":true"#,
        ),
        (
            OkxDemo,
            LOGIN,
            r#"{"event":"subscribe","id":"1","arg":{"channel":"orders","instType":"ANY"}"#,
        ),
    ] {
        for extra in [
            r#""arg":{"channel":"orders"}"#,
            r#""data":null"#,
            r#""data":[]"#,
            r#""topic":"order""#,
            r#""channel":"orders""#,
            r#""data":null,"data":[]"#,
            r#""arg":0"#,
        ] {
            let payload = format!("{ack},{extra}}}");
            let mut state = Session::new(scope(env));
            let g = state.begin_login().unwrap();
            state.accept(g, login).unwrap();
            state.begin_subscription(g, Channel::Orders).unwrap();
            assert_eq!(state.accept(g, &payload), Err(Error::Protocol));
            assert!(!state.ready(Channel::Orders));
            check_mixed_ack(env, login, &payload).await;
        }
    }
}

#[tokio::test]
async fn login_count_and_pong_exclude_private_selectors() {
    for (env, prior, bad) in [
        (
            OkxDemo,
            None,
            r#"{"event":"login","code":"0","arg":{"channel":"orders"}}"#,
        ),
        (OkxDemo, None, r#"{"event":"login","code":"0","data":null}"#),
        (
            BybitDemo,
            None,
            r#"{"op":"auth","success":true,"arg":{"channel":"orders"}}"#,
        ),
        (BybitDemo, None, r#"{"op":"auth","success":true,"data":[]}"#),
        (
            OkxDemo,
            Some(LOGIN),
            r#"{"event":"channel-conn-count","channel":"orders","data":null}"#,
        ),
        (
            OkxDemo,
            Some(LOGIN),
            r#"{"event":"channel-conn-count-error","channel":"orders","id":"1"}"#,
        ),
        (
            BybitDemo,
            Some(AUTH),
            r#"{"op":"pong","success":true,"arg":{"channel":"orders"}}"#,
        ),
        (
            BybitDemo,
            Some(AUTH),
            r#"{"op":"pong","success":true,"data":[]}"#,
        ),
    ] {
        let mut state = Session::new(scope(env));
        let mut c = Client::new(scope(env), Service::Private).unwrap();
        let (g, mut peer, _) = connect(&mut c, &mut Budget::default(), env, &hmac(env)).await;
        let generation = state.begin_login().unwrap();
        if let Some(login) = prior {
            state.accept(generation, login).unwrap();
            respond(&mut c, g, &mut peer, login).await.unwrap();
            if env == BybitDemo {
                tokio::time::pause();
                tokio::time::advance(state.ping_due - Instant::now()).await;
                assert!(state.heartbeat(generation).unwrap().is_some());
                // Drive the real send to the peer before delivering the mixed frame.
                tokio::select! {
                    _=c.receive(g)=>panic!("missing pong"),
                    ping=read(&mut peer)=>assert_eq!(ping["op"],"ping")
                }
                tokio::time::resume();
            }
        }
        assert_eq!(state.accept(generation, bad), Err(Error::Protocol));
        assert_eq!(
            respond(&mut c, g, &mut peer, bad).await,
            Err(Error::Protocol)
        );
        assert!(c.active.is_none());
    }
}

async fn error_status(env: Environment, login: &str, payload: &str, contradictory: bool) {
    let mut state = Session::new(scope(env));
    let g = state.begin_login().unwrap();
    state.accept(g, login).unwrap();
    state.begin_subscription(g, Channel::Orders).unwrap();
    let mut c = Client::new(scope(env), Service::Private).unwrap();
    let (generation, mut peer, _) = connect(&mut c, &mut Budget::default(), env, &hmac(env)).await;
    respond(&mut c, generation, &mut peer, login).await.unwrap();
    c.subscribe(generation, Channel::Orders).await.unwrap();
    read(&mut peer).await;
    let expected = if contradictory {
        Err(Error::Protocol)
    } else {
        Ok(Event::Rejected(Channel::Orders))
    };
    assert_eq!(state.accept(g, payload), expected);
    assert_eq!(
        respond(&mut c, generation, &mut peer, payload).await,
        expected
    );
    assert_eq!(c.active.is_none(), contradictory);
    assert_eq!(state.deadline().is_none(), contradictory);
}

#[tokio::test]
async fn okx_error_status() {
    error_status(
        OkxDemo,
        LOGIN,
        r#"{"event":"error","id":"1","code":"60012"}"#,
        false,
    )
    .await;
    error_status(
        OkxDemo,
        LOGIN,
        r#"{"event":"error","id":"1","code":"0"}"#,
        true,
    )
    .await;
}
#[tokio::test]
async fn bybit_error_status() {
    error_status(
        BybitDemo,
        AUTH,
        r#"{"op":"error","req_id":"1","success":false}"#,
        false,
    )
    .await;
    error_status(
        BybitDemo,
        AUTH,
        r#"{"op":"error","req_id":"1","success":true}"#,
        true,
    )
    .await;
}

#[tokio::test]
async fn trade_login_excludes_data() {
    let env = BybitTestnet;
    let mut state = Session::new(scope(env));
    state.service = Service::Trade;
    let g = state.begin_login().unwrap();
    let mut c = Client::new(scope(env), Service::Trade).unwrap();
    let (generation, mut peer, _) = connect(&mut c, &mut Budget::default(), env, &hmac(env)).await;
    let payload = r#"{"op":"auth","retCode":0,"data":["1711002002529"]}"#;
    assert_eq!(state.accept(g, payload), Err(Error::Protocol));
    assert_eq!(
        respond(&mut c, generation, &mut peer, payload).await,
        Err(Error::Protocol)
    );
}

#[tokio::test]
async fn upgrade_leftover_cannot_authenticate_a_fresh_owner() {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio_tungstenite::tungstenite::handshake::derive_accept_key;
    tokio::time::timeout(Duration::from_secs(5), async {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mut client = Client::new(scope(OkxDemo), Service::Private).unwrap();
        client.peer = Some(listener.local_addr().unwrap());
        let server = async {
            let mut socket = BufReader::new(listener.accept().await.unwrap().0);
            let mut line = String::new();
            let mut key = None;
            loop {
                line.clear();
                assert_ne!(socket.read_line(&mut line).await.unwrap(), 0);
                if line == "\r\n" {
                    break;
                }
                if let Some(value) = line.strip_prefix("Sec-WebSocket-Key: ") {
                    key = Some(derive_accept_key(value.trim().as_bytes()));
                }
            }
            let response = format!(
                "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {}\r\n\r\n",
                key.unwrap()
            );
            let mut bytes = response.into_bytes();
            bytes.extend([0x81, LOGIN.len() as u8]);
            bytes.extend(LOGIN.as_bytes());
            socket.get_mut().write_all(&bytes).await.unwrap();
            let mut peer = WebSocketStream::from_raw_socket(
                socket.into_inner(),
                tokio_tungstenite::tungstenite::protocol::Role::Server,
                None,
            ).await;
            assert_eq!(read(&mut peer).await["op"], "login");
        };
        let owner = async {
            let g = client.connect(&mut Budget::default(), &hmac(OkxDemo), &clock(OkxDemo)).await.unwrap();
            assert_eq!(client.receive(g).await, Err(Error::Correlation));
            assert_eq!(client.receive(g).await, Err(Error::Disconnected));
            assert!(!client.ready(g, Channel::Orders));
        };
        tokio::join!(server, owner);
    }).await.unwrap();
}

#[tokio::test]
async fn buffered_ack_remains_fresh_across_later_probe() {
    let mut c = Client::new(scope(OkxDemo), Service::Private).unwrap();
    let (g, mut peer, _) = connect(&mut c, &mut Budget::default(), OkxDemo, &hmac(OkxDemo)).await;
    respond(&mut c, g, &mut peer, LOGIN).await.unwrap();
    // Start the subscription just before ping dispatch, within the ACK window.
    tokio::time::pause();
    tokio::time::advance(c.state.ping_due - Instant::now() - Duration::from_secs(1)).await;
    c.subscribe(g, Channel::Orders).await.unwrap();
    tokio::time::resume();
    read(&mut peer).await;
    coalesce(
        &mut peer,
        &[
            r#"{"event":"channel-conn-count","channel":"orders","connCount":"1"}"#,
            r#"{"event":"subscribe","id":"1","arg":{"channel":"orders","instType":"ANY"}}"#,
            "pong",
        ],
    )
    .await;
    assert_eq!(c.receive(g).await, Ok(Event::Count));
    tokio::time::pause();
    tokio::time::advance(c.state.ping_due - Instant::now()).await;
    assert_eq!(c.receive(g).await, Ok(Event::Ready(Channel::Orders)));
    assert_eq!(c.receive(g).await, Err(Error::Correlation));
    assert!(!c.ready(g, Channel::Orders));
}

#[cfg(feature = "orders")]
#[path = "lifecycle.rs"]
mod lifecycle;

#[cfg(feature = "orders")]
#[tokio::test]
async fn private_bybit_cannot_consume_trade_quota() {
    let env = BybitTestnet;
    let mut budget = Budget::default();
    let mut client = Client::new(scope(env), Service::Private).unwrap();
    let (g, mut peer, _) = connect(&mut client, &mut budget, env, &hmac(env)).await;
    assert_eq!(
        respond(&mut client, g, &mut peer, AUTH).await,
        Ok(Event::Authenticated)
    );
    let before = client.serial;
    assert_eq!(
        client
            .order(g, &mut budget, &clock(env), operation(env, true, false, 2))
            .await,
        Err(Error::Unsupported.into())
    );
    assert_eq!(client.serial, before);
    assert!(budget.orders.is_empty());
}
