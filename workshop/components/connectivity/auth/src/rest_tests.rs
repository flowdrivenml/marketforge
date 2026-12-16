use super::*;
use crate::{Environment::*, sample::*};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

async fn setup(env: Environment) -> (Client<'static>, TcpListener) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut client = Client::new(scope(env)).unwrap();
    client.peer = Some(listener.local_addr().unwrap());
    (client, listener)
}

async fn read_request(socket: &mut TcpStream, body_len: usize) -> String {
    let mut bytes = Vec::new();
    while !bytes.ends_with(b"\r\n\r\n") {
        bytes.push(socket.read_u8().await.unwrap());
        assert!(bytes.len() < 8192);
    }
    let head = bytes.len();
    bytes.resize(head + body_len, 0);
    socket.read_exact(&mut bytes[head..]).await.unwrap();
    String::from_utf8(bytes).unwrap()
}

async fn peer(listener: &TcpListener, body_len: usize, status: u16, response: &str) -> String {
    let (mut socket, _) = listener.accept().await.unwrap();
    let wire = read_request(&mut socket, body_len).await;
    let reply = format!(
        "HTTP/1.1 {status} local\r\nX-Bapi-Limit-Status: 9\r\nLocation: http://{}\r\nContent-Length: {}\r\n\r\n{response}",
        listener.local_addr().unwrap(),
        response.len()
    );
    socket.write_all(reply.as_bytes()).await.unwrap();
    wire
}

fn header<'a>(request: &'a str, name: &str) -> &'a str {
    request
        .lines()
        .find_map(|s| s.strip_prefix(name)?.strip_prefix(": "))
        .unwrap()
}

async fn probe(
    env: Environment,
    p: Probe<'_>,
    body_len: usize,
    credentials: &Credentials<'_>,
) -> String {
    let (mut client, listener) = setup(env).await;
    let mut budget = Budget::default();
    tokio::time::pause();
    let time = clock(env);
    // Pin time through signing only. Real socket I/O uses ordinary Tokio time.
    let (result, wire) = tokio::join!(
        biased;
        client.execute(&mut budget,credentials,&time,p),
        async {
            tokio::time::resume();
            peer(&listener,body_len,200,"marker-reply").await
        }
    );
    let reply = result.unwrap();
    assert_eq!(reply.status, 200);
    assert_eq!(reply.remaining, Some(9));
    assert_eq!(reply.scope, scope(env));
    assert_eq!(reply.request_id, 1);
    assert!(!format!("{reply:?}").contains("marker"));
    wire
}

const QUERY: &str = "accountType=UNIFIED&coin=ETH%2CBTC";
const BODY: &[u8] = br#"{"x": "a\tb"}"#;

#[tokio::test]
async fn bybit_wire_matches_pinned_python_hmac_vectors_and_exact_bytes() {
    for env in [BybitDemo, BybitTestnet] {
        let wire = probe(env, Probe::Balance(QUERY), 0, &hmac(env)).await;
        assert!(wire.starts_with(
            "GET /v5/account/wallet-balance?accountType=UNIFIED&coin=ETH%2CBTC HTTP/1.1\r\n"
        ));
        assert_eq!(header(&wire, "x-bapi-api-key"), "marker-key");
        assert_eq!(header(&wire, "x-bapi-sign-type"), "2");
        assert_eq!(header(&wire, "x-bapi-timestamp"), "1700000000123");
        assert_eq!(header(&wire, "x-bapi-recv-window"), "5000");
        assert_eq!(
            header(&wire, "x-bapi-sign"),
            "11909da43495ecb639ac3e1e693ba8ca5c4f00abe1ac7d283d8e412331a61231"
        );
        let post = probe(env, Probe::LocalPost(BODY), BODY.len(), &hmac(env)).await;
        assert!(post.as_bytes().ends_with(BODY));
        assert_eq!(
            header(&post, "x-bapi-sign"),
            "86876aba54cee2d562920827ea48f98834c78af5ecfa4c24b8a07f2e60b6769b"
        );
    }
}

#[tokio::test]
async fn okx_wire_matches_pinned_python_hmac_vectors_with_simulation() {
    for (p, len, sig) in [
        (
            Probe::Balance("ccy=ETH%2CBTC"),
            0,
            "wqdyzqghq3XnWTCOM74GizdwdPUZHcQEFBqXGhSJ6AA=",
        ),
        (
            Probe::Balance(""),
            0,
            "B7gzBSXFIcOx3FqxOps0KZ/0qgIYWgEY1HmcJuZ9ags=",
        ),
        (
            Probe::PositionGraph(BODY),
            BODY.len(),
            "cK401MlFPHaKAWsLuBflKRSAQLRXxIYSxGCv4ylzJ/c=",
        ),
    ] {
        let wire = probe(OkxDemo, p, len, &hmac(OkxDemo)).await;
        assert_eq!(header(&wire, "x-simulated-trading"), "1");
        assert_eq!(header(&wire, "ok-access-key"), "marker-key");
        assert_eq!(header(&wire, "ok-access-passphrase"), "marker-pass");
        assert_eq!(
            header(&wire, "ok-access-timestamp"),
            "2023-11-14T22:13:20.123Z"
        );
        assert_eq!(header(&wire, "ok-access-sign"), sig);
        if len > 0 {
            assert!(wire.starts_with("POST /api/v5/account/position-builder-graph HTTP/1.1"));
            assert!(wire.as_bytes().ends_with(BODY));
        }
    }
    assert!(!format!("{:?}", sensitive("marker").unwrap()).contains("marker"));
}

#[tokio::test]
async fn rsa_wire_has_independently_verifiable_signature() {
    let (credentials, public) = rsa();
    let request = probe(BybitTestnet, Probe::Balance(QUERY), 0, &credentials).await;
    verify_rsa(
        &public,
        b"1700000000123marker-key5000accountType=UNIFIED&coin=ETH%2CBTC",
        header(&request, "x-bapi-sign"),
    );
    let post = probe(
        BybitTestnet,
        Probe::LocalPost(BODY),
        BODY.len(),
        &credentials,
    )
    .await;
    verify_rsa(
        &public,
        br#"1700000000123marker-key5000{"x": "a\tb"}"#,
        header(&post, "x-bapi-sign"),
    );
}

#[tokio::test]
async fn time_probes_are_unsigned_bounded_and_environment_specific() {
    for (env, body, path) in [
        (
            BybitDemo,
            r#"{"retCode":0,"time":1700000000123}"#,
            "/v5/market/time",
        ),
        (
            OkxDemo,
            r#"{"code":"0","data":[{"ts":"1700000000123"}]}"#,
            "/api/v5/public/time",
        ),
    ] {
        let (mut client, listener) = setup(env).await;
        let mut budget = Budget::default();
        let (result, wire) = tokio::join!(
            client.synchronize(&mut budget),
            peer(&listener, 0, 200, body)
        );
        let sample = result.unwrap();
        assert_eq!(sample.server_ms, TIME);
        assert!(wire.starts_with(&format!("GET {path} ")));
        assert!(!wire.contains("marker"));
        assert_eq!(
            client.synchronize(&mut budget).await.unwrap_err(),
            Error::Quota
        );
    }
}

#[tokio::test]
async fn local_admission_rejects_bad_scope_unsafe_targets_and_malformed_bodies() {
    let (mut client, listener) = setup(OkxDemo).await;
    let mut budget = Budget::default();
    let time = clock(OkxDemo);
    let wrong = client
        .execute(&mut budget, &hmac(BybitDemo), &time, Probe::Balance(""))
        .await
        .unwrap_err();
    assert_eq!(wrong, Error::Credential.into());
    for bad in [
        Probe::Balance("a=b#detour"),
        Probe::Balance("x\r\nmarker"),
        Probe::PositionGraph(b"bad"),
    ] {
        assert_eq!(
            client
                .execute(&mut budget, &hmac(OkxDemo), &time, bad)
                .await
                .unwrap_err(),
            Error::InvalidRequest.into()
        );
    }
    assert_eq!(client.request_id(), 0);
    assert!(
        tokio::time::timeout(Duration::from_millis(5), listener.accept())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn redirect_and_refusal_are_never_replayed_or_followed() {
    for status in [302, 401, 403, 429] {
        let (mut client, listener) = setup(BybitDemo).await;
        let mut budget = Budget::default();
        let credentials = hmac(BybitDemo);
        let time = clock(BybitDemo);
        let (result, _) = tokio::join!(
            client.execute(&mut budget, &credentials, &time, Probe::Balance("")),
            peer(&listener, 0, status, "marker-secret")
        );
        if status == 302 {
            assert_eq!(result.unwrap_err().cause, Error::Unsupported);
        } else {
            assert_eq!(result.unwrap().status, status);
        }
        let failure = client
            .execute(&mut budget, &credentials, &time, Probe::Balance(""))
            .await
            .unwrap_err();
        assert_eq!(failure, Error::Quota.into());
        assert!(
            tokio::time::timeout(Duration::from_millis(5), listener.accept())
                .await
                .is_err()
        );
    }
}

#[tokio::test]
async fn cancelled_and_expired_operations_remain_uncertain() {
    let (mut client, listener) = setup(BybitDemo).await;
    let mut budget = Budget::default();
    let credentials = hmac(BybitDemo);
    let time = clock(BybitDemo);
    let _peer = tokio::select! {
        result=client.execute(&mut budget,&credentials,&time,Probe::Balance(""))=>panic!("unexpected {result:?}"),
        socket=async {let (mut s,_)=listener.accept().await.unwrap();read_request(&mut s,0).await;s}=>socket,
    };
    assert_eq!(client.failed_transmission(), Some(Transmission::Uncertain));
    let (mut client, listener) = setup(BybitDemo).await;
    let settings = Config {
        max_request_bytes: 16 << 20,
        ..Config::default()
    };
    client.transport = marketforge_http::Client::new(settings).unwrap();
    let request = client
        .request("/local/probe", "POST")
        .body(vec![0; 16 << 20])
        .unwrap();
    let (result, _) = tokio::join!(client.exchange(&mut budget, request), async {
        let (mut socket, _) = listener.accept().await.unwrap();
        socket.read_u8().await.unwrap();
        tokio::time::pause();
        tokio::time::advance(Duration::from_secs(16)).await;
        socket
    });
    assert_eq!(
        result.unwrap_err(),
        Failure {
            cause: Error::Timeout,
            transmission: Transmission::Uncertain
        }
    );
}

#[tokio::test]
async fn wrong_key_misses_the_reference_and_large_responses_fail_closed() {
    let bad = Credentials::hmac(scope(BybitDemo), "marker-key", b"incorrect", None).unwrap();
    let wire = probe(BybitDemo, Probe::Balance(QUERY), 0, &bad).await;
    assert_ne!(
        header(&wire, "x-bapi-sign"),
        "11909da43495ecb639ac3e1e693ba8ca5c4f00abe1ac7d283d8e412331a61231"
    );

    let (mut client, listener) = setup(OkxDemo).await;
    client.transport = marketforge_http::Client::new(Config {
        max_response_bytes: 8,
        ..Config::default()
    })
    .unwrap();
    let mut budget = Budget::default();
    let credentials = hmac(OkxDemo);
    let time = clock(OkxDemo);
    let (response, _) = tokio::join!(
        client.execute(&mut budget, &credentials, &time, Probe::Balance("")),
        peer(&listener, 0, 200, "marker-pass")
    );
    let error = response.unwrap_err();
    assert_eq!(
        error,
        Failure {
            cause: Error::Backpressure,
            transmission: Transmission::Uncertain
        }
    );
    assert!(!format!("{error} {error:?}").contains("marker"));
}

#[tokio::test]
async fn quota_holds_survive_oversized_refusal_bodies() {
    for (status, seconds) in [(403, 600), (429, 60)] {
        let (mut client, listener) = setup(BybitDemo).await;
        client.transport = marketforge_http::Client::new(Config {
            max_response_bytes: 8,
            ..Config::default()
        })
        .unwrap();
        let mut budget = Budget::default();
        let credentials = hmac(BybitDemo);
        let time = clock(BybitDemo);
        let start = Instant::now();
        let (result, _) = tokio::join!(
            client.execute(&mut budget, &credentials, &time, Probe::Balance("")),
            peer(&listener, 0, status, "oversized refusal")
        );
        assert_eq!(result.unwrap_err().cause, Error::Backpressure);
        assert!(budget.rest.unwrap() >= start + Duration::from_secs(seconds));
        tokio::time::pause();
        tokio::time::advance(Duration::from_secs(2)).await;
        assert_eq!(
            client.synchronize(&mut budget).await.unwrap_err(),
            Error::Quota
        );
        assert_eq!(client.failed_transmission(), Some(Transmission::NotSent));
        assert_eq!(client.request_id(), 1);
        tokio::time::resume();
    }
}

#[tokio::test]
async fn invalid_post_json_never_consumes_quota_or_starts_transport() {
    let (mut client, listener) = setup(OkxDemo).await;
    let mut budget = Budget::default();
    let time = clock(OkxDemo);
    let credentials = hmac(OkxDemo);
    for body in [
        b"{\"key\":[{\"nested\":\"\xff\"}]}".as_slice(),
        b"{\"\x80\":0}",
        b"{\"x\":\"\x02\"}",
        br#"{"x":[1,]}"#,
        br#"{"x":"\q"}"#,
        b"{}{}",
        b"",
    ] {
        tokio::select! {
            result=client.execute(&mut budget,&credentials,&time,Probe::PositionGraph(body)) => {
                assert_eq!(result.unwrap_err(), Error::InvalidRequest.into());
            }
            _=listener.accept()=>panic!("invalid POST reached the peer"),
        }
        assert_eq!(budget.rest, None);
        assert_eq!(client.request_id(), 0);
        assert_eq!(client.failed_transmission(), Some(Transmission::NotSent));
    }
}

#[tokio::test]
async fn signed_post_preserves_unicode_whitespace_and_number_spelling() {
    let body = " { \"s\":\"€\", \"n\":1.2300e+4 }\n".as_bytes();
    let wire = probe(
        OkxDemo,
        Probe::PositionGraph(body),
        body.len(),
        &hmac(OkxDemo),
    )
    .await;
    assert!(wire.as_bytes().ends_with(body));
    let mut expected =
        b"2023-11-14T22:13:20.123ZPOST/api/v5/account/position-builder-graph".to_vec();
    expected.extend_from_slice(body);
    ring::hmac::verify(
        &ring::hmac::Key::new(ring::hmac::HMAC_SHA256, b"marker-secret"),
        &expected,
        &base64::Engine::decode(
            &base64::engine::general_purpose::STANDARD,
            header(&wire, "ok-access-sign"),
        )
        .unwrap(),
    )
    .unwrap();
}

#[cfg(feature = "orders")]
#[tokio::test]
async fn g03_order_signatures_cover_exact_closed_routes() {
    use base64::prelude::*;
    for env in [BybitDemo, BybitTestnet, OkxDemo] {
        for batch in [false, true] {
            for index in 0..3 {
                let p = operation(env, false, batch, index);
                let (path, body) = expected(env, false, batch, index);
                let body = body.to_string();
                let wire = probe(env, Probe::Order(&p), body.len(), &hmac(env)).await;
                assert!(wire.starts_with(&format!("POST {path} HTTP/1.1\r\n")));
                assert!(wire.ends_with(&body));
                let key = ring::hmac::Key::new(ring::hmac::HMAC_SHA256, b"marker-secret");
                if env == OkxDemo {
                    assert_eq!(header(&wire, "x-simulated-trading"), "1");
                    let tag = ring::hmac::sign(
                        &key,
                        format!("2023-11-14T22:13:20.123ZPOST{path}{body}").as_bytes(),
                    );
                    assert_eq!(header(&wire, "ok-access-sign"), BASE64_STANDARD.encode(tag));
                } else {
                    let tag = ring::hmac::sign(
                        &key,
                        format!("1700000000123marker-key5000{body}").as_bytes(),
                    );
                    assert_eq!(
                        header(&wire, "x-bapi-sign"),
                        tag.as_ref()
                            .iter()
                            .map(|b| format!("{b:02x}"))
                            .collect::<String>()
                    );
                }
            }
        }
    }
}

#[cfg(feature = "orders")]
#[tokio::test]
async fn g03_order_failure_boundaries_and_no_replay() {
    let p = operation(OkxDemo, false, false, 0);
    let (mut client, listener) = setup(OkxDemo).await;
    let mut budget = Budget::default();
    let key = hmac(OkxDemo);
    let time = clock(OkxDemo);
    for wrong in [
        operation(BybitTestnet, false, false, 0),
        operation(OkxDemo, true, false, 0),
    ] {
        assert!(matches!(
            client.order(&mut budget, &key, &time, &wrong).await,
            Err(Failure {
                transmission: Transmission::NotSent,
                ..
            })
        ));
    }
    assert_eq!(client.request_id(), 0);
    assert!(budget.orders.is_empty() && budget.rest.is_none());
    let (result, wire) = tokio::join!(
        client.order(&mut budget, &key, &time, &p),
        peer(
            &listener,
            p.bytes().len(),
            429,
            r#"{"code":"0","data":[{"ordId":"42","clOrdId":"L1","sCode":"0"}]}"#
        )
    );
    let (reply, report) = result.unwrap();
    assert_eq!(reply.status, 429);
    assert_eq!(report.items[0].outcome, crate::orders::Outcome::Unresolved);
    assert!(wire.ends_with(std::str::from_utf8(p.bytes()).unwrap()));
    assert!(matches!(
        client.order(&mut budget, &key, &time, &p).await,
        Err(Failure {
            cause: Error::Quota,
            ..
        })
    ));
    assert_eq!(client.request_id(), 1);
    for cancel in [false, true] {
        let (mut client, listener) = setup(OkxDemo).await;
        let mut budget = Budget::default();
        let receive = async {
            let (mut socket, _) = listener.accept().await.unwrap();
            let request = read_request(&mut socket, p.bytes().len()).await;
            assert!(request.starts_with("POST /api/v5/trade/order "));
            socket
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\n{")
                .await
                .unwrap();
        };
        if cancel {
            tokio::select! {_=client.order(&mut budget,&key,&time,&p)=>panic!(),_=receive=>{}}
            assert_eq!(client.failed_transmission(), Some(Transmission::Uncertain));
        } else {
            let (r, ()) = tokio::join!(client.order(&mut budget, &key, &time, &p), receive);
            assert!(matches!(
                r,
                Err(Failure {
                    transmission: Transmission::Uncertain,
                    ..
                })
            ));
        }
        assert_eq!(client.request_id(), 1);
        assert!(
            tokio::time::timeout(Duration::from_millis(20), listener.accept())
                .await
                .is_err()
        );
    }
}

#[cfg(feature = "orders")]
#[tokio::test]
async fn g03_exhausted_operation_budget_leaves_rest_slot_untouched() {
    let p = operation(OkxDemo, false, false, 0);
    let (mut client, _) = setup(OkxDemo).await;
    let mut budget = Budget::default();
    for _ in 0..60 {
        budget.reserve_order(&p).unwrap();
    }
    assert!(matches!(
        client
            .order(&mut budget, &hmac(OkxDemo), &clock(OkxDemo), &p)
            .await,
        Err(Failure {
            cause: Error::Quota,
            transmission: Transmission::NotSent
        })
    ));
    assert!(budget.rest.is_none());
    assert_eq!(client.request_id(), 0);
}

#[tokio::test]
async fn cancelled_refusal_reserves_shared_cooldown_through_exact_expiry() {
    for (status, seconds) in [(403, 600), (429, 60)] {
        let (mut client, listener) = setup(BybitDemo).await;
        let (tx, rx) = tokio::sync::oneshot::channel();
        client.observed = Some(tx);
        let mut budget = Budget::default();
        let credentials = hmac(BybitDemo);
        let time = clock(BybitDemo);
        let observed = tokio::select! {
            result=client.execute(&mut budget,&credentials,&time,Probe::Balance(""))=>panic!("{result:?}"),
            time=async {
                let (mut socket,_)=listener.accept().await.unwrap();
                read_request(&mut socket,0).await;
                socket.write_all(format!("HTTP/1.1 {status} refused\r\nContent-Length: 1\r\n\r\n").as_bytes()).await.unwrap();
                rx.await.unwrap()
            }=>time,
        };
        assert_eq!(client.failed_transmission(), Some(Transmission::Uncertain));
        assert_eq!(client.request_id(), 1);
        let until = observed + Duration::from_secs(seconds);
        assert_eq!(budget.rest, Some(until));
        tokio::time::pause();
        let step = Duration::from_millis(1);
        tokio::time::advance(until - Instant::now() - step).await;
        let mut another = Client::new(scope(BybitDemo)).unwrap();
        another.peer = client.peer;
        let fresh = clock(BybitDemo);
        let failure = another
            .execute(&mut budget, &credentials, &fresh, Probe::Balance(""))
            .await
            .unwrap_err();
        assert_eq!(failure, Error::Quota.into());
        assert_eq!(another.request_id(), 0);
        tokio::time::advance(step).await;
        assert_eq!(Instant::now(), until);
        let (result, _) = tokio::join! {
            biased;
            another.execute(&mut budget,&credentials,&fresh,Probe::Balance("")),
            async {tokio::time::resume();peer(&listener,0,200,"ok").await}
        };
        assert_eq!(result.unwrap().status, 200);
        assert_eq!(another.request_id(), 1);
    }
}

#[cfg(feature = "orders")]
#[tokio::test]
async fn g04_rest_mixed_and_timeout_items() {
    tokio::time::timeout(Duration::from_secs(60), rest_lifecycle_matrix())
        .await
        .unwrap();
}

#[cfg(feature = "orders")]
async fn rest_lifecycle_matrix() {
    use marketforge_execution::lifecycle::Decision::*;
    for env in [BybitDemo, BybitTestnet, OkxDemo] {
        let (mut client, listener) = setup(env).await;
        let mut budget = Budget::default();
        let key = hmac(env);
        let mut scope = marketforge_execution::lifecycle::Scope::default();
        let (batch, mut slots) = tracked::place(&mut scope, env, 1, false, true);
        let (single, mut solo) = tracked::place(&mut scope, env, 1, false, false);
        let okx = env == OkxDemo;
        let mixed = if okx {
            r#"{"code":"2","data":[{"clOrdId":"B2","sCode":"51000"},{"clOrdId":"B1","ordId":"42","sCode":"0"}]}"#
        } else {
            r#"{"retCode":0,"result":{"list":[{"orderLinkId":"B2"},{"orderLinkId":"B1","orderId":"42"}]},"retExtInfo":{"list":[{"code":10001},{"code":0}]}}"#
        };
        let success = if okx {
            r#"{"code":"0","data":[{"clOrdId":"L1","ordId":"44","sCode":"0"}]}"#
        } else {
            r#"{"retCode":0,"result":{"orderLinkId":"L1","orderId":"44"}}"#
        };
        let ambiguous = if okx {
            r#"{"code":"1","data":[{"clOrdId":"L1","sCode":"51412","sMsg":"timeout"}]}"#
        } else {
            r#"{"retCode":170007,"result":{"orderLinkId":"L1"}}"#
        };
        let mut count = 0;
        for step in 0..4 {
            if step != 0 {
                tokio::time::pause();
                tokio::time::advance(Duration::from_secs(5)).await;
                tokio::time::resume();
            }
            let follow;
            let (p, body, items) = match step {
                0 => (&batch, mixed, &mut slots),
                1 => (&single, success, &mut solo),
                _ => {
                    follow = solo[0].follow(false, step - 1);
                    (
                        &follow,
                        if step == 2 { success } else { ambiguous },
                        &mut solo,
                    )
                }
            };
            let time = clock(env);
            let (result, wire) = tokio::join!(client.order(&mut budget, &key, &time, p), async {
                let (mut socket, _) = listener.accept().await.unwrap();
                let wire = read_request(&mut socket, p.bytes().len()).await;
                socket.write_all(format!("HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",body.len()).as_bytes()).await.unwrap();
                wire
            });
            assert_eq!(wire.matches("POST ").count(), 1);
            count += 1;
            let (reply, report) = result.unwrap();
            assert_eq!(reply.request_id, count);
            let id = reply.request_id.to_string();
            for (i, item) in items.iter_mut().enumerate() {
                item.written(&id);
                item.record(
                    &id,
                    &report,
                    match (step, i) {
                        (0, 1) => Rejected,
                        (3, _) => Unresolved,
                        _ => Acknowledged,
                    },
                );
            }
        }
        assert_eq!(count, 4);
        assert!(
            tokio::time::timeout(Duration::from_millis(20), listener.accept())
                .await
                .is_err()
        );
    }
}

#[cfg(feature = "orders")]
#[tokio::test]
async fn g04_rest_lost_reply_without_bound_request() {
    use marketforge_execution::lifecycle::SendState;
    tokio::time::timeout(Duration::from_secs(8), async {
        let env = OkxDemo;
        let (mut client, listener) = setup(env).await;
        let mut budget = Budget::default();
        let key = hmac(env);
        let (p, mut ledgers) = tracked::place(&mut Default::default(), env, 1, false, false);
        let time = clock(env);
        let (mut socket, wire) = tokio::select! {
            _=client.order(&mut budget,&key,&time,&p)=>panic!(),
            visible=async{
                let (mut socket,_)=listener.accept().await.unwrap();
                let wire=read_request(&mut socket,p.bytes().len()).await;
                (socket,wire)
            }=>visible
        };
        assert_eq!(wire.matches("POST ").count(), 1);
        assert!(wire.ends_with(std::str::from_utf8(p.bytes()).unwrap()));
        assert_eq!(client.failed_transmission(), Some(Transmission::Uncertain));
        let item = &mut ledgers[0];
        item.tracker
            .transmit(item.attempt, SendState::Uncertain)
            .unwrap();
        item.tracker.disconnect(item.owner).unwrap();
        let state = item.tracker.action(item.attempt).unwrap();
        assert_eq!(state.request, None);
        assert_eq!(state.reply, None);
        assert!(state.needs_lookup());
        assert_eq!(socket.read(&mut [0]).await.unwrap(), 0);
        assert!(
            tokio::time::timeout(Duration::from_millis(20), listener.accept())
                .await
                .is_err()
        );
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn mixed_time_envelopes_never_authorize_a_clock() {
    for env in [BybitDemo, BybitTestnet, OkxDemo] {
        let (mut client, listener) = setup(env).await;
        let mut budget = Budget::default();
        let body =
            r#"{"code":"0","data":[{"ts":"1700000000123"}],"retCode":0,"time":1700000000123}"#;
        let (result, _) = tokio::join!(
            client.synchronize(&mut budget),
            peer(&listener, 0, 200, body)
        );
        assert_eq!(result.unwrap_err(), Error::Clock);
    }
}

#[cfg(feature = "orders")]
#[tokio::test]
async fn crossed_order_preflight_preserves_both_budgets() {
    let (mut client, _listener) = setup(BybitTestnet).await;
    let mut budget = Budget::default();
    for (env, ws, time, error) in [
        (BybitDemo, false, BybitTestnet, Error::InvalidRequest),
        (OkxDemo, false, BybitTestnet, Error::InvalidRequest),
        (BybitTestnet, true, BybitTestnet, Error::InvalidRequest),
        (BybitTestnet, false, BybitDemo, Error::Clock),
    ] {
        let p = operation(env, ws, false, 2);
        let result = client
            .order(&mut budget, &hmac(BybitTestnet), &clock(time), &p)
            .await;
        assert_eq!(result.err(), Some(error.into()));
        assert!(budget.orders.is_empty() && budget.rest.is_none());
        assert_eq!(client.request_id(), 0);
    }
}

#[tokio::test]
async fn foreign_time_fields_do_not_establish_a_clock() {
    for (env, body) in [
        (
            OkxDemo,
            r#"{"code":"0","data":[{"ts":"1700000000123"}],"result":{}}"#,
        ),
        (
            BybitDemo,
            r#"{"retCode":0,"time":1700000000123,"inTime":"1"}"#,
        ),
        (
            BybitTestnet,
            r#"{"retCode":0,"time":1700000000123,"outTime":"2"}"#,
        ),
    ] {
        let (mut client, listener) = setup(env).await;
        let mut budget = Budget::default();
        let (result, _) = tokio::join!(
            client.synchronize(&mut budget),
            peer(&listener, 0, 200, body)
        );
        assert_eq!(result.unwrap_err(), Error::Clock);
    }
}
