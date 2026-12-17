use super::*;
use futures_util::FutureExt;
use marketforge_http::Response;
use marketforge_sdk::Transmission;

#[derive(Default)]
struct Quota {
    cooldown: bool,
    reservations: Vec<(Attempt, u64, u16)>,
    statuses: Vec<u16>,
    complete: Vec<u16>,
}

impl Budget for Quota {
    fn reserve(&mut self, cost: Cost<'_>) -> bool {
        assert_eq!(cost.instrument, SPOT);
        assert_eq!(cost.route.feed, Feed::BinanceHistorical);
        assert_eq!(cost.route.symbol, SPOT.symbol);
        assert_eq!(cost.route.market, Market::Spot);
        assert_eq!(cost.path, "/api/v3/historicalTrades");
        if self.cooldown {
            return false;
        }
        self.reservations
            .push((cost.attempt, cost.from_id, cost.limit));
        true
    }

    fn status(&mut self, cost: Cost<'_>, status: u16) {
        assert_eq!(
            self.reservations.last(),
            Some(&(cost.attempt, cost.from_id, cost.limit))
        );
        self.statuses.push(status);
        self.cooldown = matches!(status, 418 | 429);
    }

    fn response(&mut self, cost: Cost<'_>, response: &Response<Vec<u8>>) {
        assert_eq!(
            self.reservations.last(),
            Some(&(cost.attempt, cost.from_id, cost.limit))
        );
        self.complete.push(response.status().as_u16());
    }
}

fn native_response(body: &str) -> String {
    format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
}

async fn read(
    recovery: &mut Recovery<'static>,
    quota: &mut Quota,
    wire: String,
) -> Result<NativePage<'static>> {
    let (listener, _) = peer().await;
    let addr = listener.local_addr().unwrap();
    let script = async {
        let (mut socket, _) = listener.accept().await.unwrap();
        assert_eq!(
            head(&mut socket).await.lines().next(),
            Some("GET /api/v3/historicalTrades?symbol=BTCUSDT&fromId=1&limit=4 HTTP/1.1")
        );
        socket.write_all(wire.as_bytes()).await.unwrap();
    };
    let result = timeout(Duration::from_secs(3), async {
        let mut source = stream::pending();
        tokio::join!(script, recovery.read_native(addr, 1, &mut source, quota)).1
    })
    .await
    .unwrap();
    assert!(listener.accept().now_or_never().is_none());
    result
}

#[tokio::test]
async fn native_page_preserves_wire_order_without_inventing_a_continuation() {
    let f = fixture();
    let mut recovery = suspended(Unordered, &f, "c", LIMITS);
    let mut quota = Quota::default();
    let before = (recovery.baseline(), recovery.suspension());
    let mut last = f.rows["a"].rest();
    last["id"] = json!(u64::MAX);
    let full = json!([
        f.rows["c"].rest(),
        f.rows["a"].rest(),
        f.rows["c"].rest(),
        last
    ]);
    for (wire, ids) in [
        (native_response("[]"), vec![]),
        (
            "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n1\r\n[\r\n1\r\n]\r\n0\r\n\r\n"
                .into(),
            vec![],
        ),
        (
            native_response(&json!([f.rows["c"].rest()]).to_string()),
            vec![103],
        ),
        (
            response(&full.to_string(), true),
            vec![103, 101, 103, u64::MAX],
        ),
    ] {
        let page = read(&mut recovery, &mut quota, wire).await.unwrap();
        assert_eq!(page.request.attempt.generation, 3);
        assert_eq!(
            page.request.attempt.number as usize,
            quota.reservations.len()
        );
        assert_eq!(page.request.from_id, 1);
        assert_eq!(page.request.instrument, SPOT);
        assert_eq!(page.pagination, Pagination::Unproven);
        assert_eq!(page.coverage, Coverage::Unknown);
        assert_eq!(page.suspension, before.1.unwrap());
        assert_eq!(page.rows.iter().map(|r| r.id).collect::<Vec<_>>(), ids);
        assert!(page.received_ns > 1_000_000);
        for row in &page.rows {
            assert_eq!(row.feed, Feed::BinanceHistorical);
            assert_eq!(row.received_ns, page.received_ns);
            if row.id == 103 {
                f.rows["c"].check(row);
            }
        }
        assert_eq!((recovery.baseline(), recovery.suspension()), before);
        assert_eq!(recovery.failed_transmission(), None);
    }
    assert_eq!(quota.statuses, [200; 4]);
    assert_eq!(quota.complete, [200; 4]);
}

#[tokio::test]
async fn reject_bad_framing_venue_error_and_invalid_final_row_separately() {
    let f = fixture();
    let mut recovery = suspended(Unordered, &f, "c", LIMITS);
    let mut quota = Quota::default();
    let before = (recovery.baseline(), recovery.suspension());
    let mut one = async |wire| read(&mut recovery, &mut quota, wire).await.unwrap_err();
    assert!(matches!(
        one("HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n[]".into()).await,
        Error::Page
    ));
    for header in ["Content-Range: bytes 0-1/4", "Content-Encoding: gzip"] {
        let wire = format!("HTTP/1.1 200 OK\r\n{header}\r\nContent-Length: 2\r\n\r\n[]");
        assert!(matches!(one(wire).await, Error::Page));
    }
    assert!(matches!(
        one(native_response("[]").replace("200 OK", "503 Busy")).await,
        Error::Status(503)
    ));
    assert!(matches!(
        one(native_response(r#"{"code":-1,"msg":"unavailable"}"#)).await,
        Error::Venue
    ));
    assert!(matches!(
        one(native_response(r#"{"code":-1,"msg":"#)).await,
        Error::Decode(_)
    ));
    let mut wrong = f.rows["a"].rest();
    wrong["symbol"] = json!("ETHUSDT");
    for invalid in [
        wrong,
        json!({}),
        json!({"a":104,"p":"1","q":"2","T":5,"m":true}),
    ] {
        let body = json!([f.rows["a"].rest(), invalid]);
        assert!(matches!(
            one(native_response(&body.to_string())).await,
            Error::Decode(_)
        ));
    }
    let overlap = vec![f.rows["a"].rest(); 5];
    assert!(matches!(
        one(native_response(&json!(overlap).to_string())).await,
        Error::Budget
    ));
    assert_eq!((recovery.baseline(), recovery.suspension()), before);
}

#[tokio::test]
async fn truncated_quota_head_blocks_retry_before_io() {
    let f = fixture();
    for status in [418, 429] {
        let mut recovery = suspended(Unordered, &f, "c", LIMITS);
        let mut quota = Quota::default();
        let wire = format!("HTTP/1.1 {status} Busy\r\nContent-Length: 30\r\n\r\n{{");
        let err = read(&mut recovery, &mut quota, wire).await.unwrap_err();
        assert!(matches!(err, Error::Transport(_)));
        assert_eq!(
            recovery.failed_transmission(),
            Some(Transmission::Uncertain)
        );
        assert_eq!(quota.statuses, [status]);
        assert!(quota.complete.is_empty());
        let (listener, _) = peer().await;
        let addr = listener.local_addr().unwrap();
        assert!(matches!(
            recovery
                .read_native(addr, 1, &mut stream::pending(), &mut quota)
                .await,
            Err(Error::Budget)
        ));
        assert_eq!(recovery.failed_transmission(), Some(Transmission::NotSent));
        assert!(listener.accept().now_or_never().is_none());
        assert_eq!(quota.reservations.len(), 1);
        assert_eq!(recovery.baseline().unwrap().id, 100);
        assert!(!recovery.suspension().unwrap().interrupted);
    }
}

#[tokio::test]
async fn shared_budget_charges_each_scripted_get_including_overlap() {
    let f = fixture();
    let mut recovery = suspended(
        Consecutive::default(),
        &f,
        "c",
        Limits {
            records: 4,
            ..LIMITS
        },
    );
    let mut quota = Quota::default();
    let (listener, _) = peer().await;
    let addr = listener.local_addr().unwrap();
    let script = async {
        for ((cursor, wire), limit) in script(&f, &f.cases[2].pages).into_iter().zip([4, 2]) {
            let (mut socket, _) = listener.accept().await.unwrap();
            assert_eq!(
                head(&mut socket).await.lines().next().unwrap(),
                format!(
                    "GET /api/v3/historicalTrades?symbol=BTCUSDT&fromId={cursor}&limit={limit} HTTP/1.1"
                )
            );
            socket.write_all(wire.as_bytes()).await.unwrap();
        }
    };
    let attempt = timeout(Duration::from_secs(3), async {
        let mut source = stream::pending();
        tokio::join!(
            script,
            recovery.run_budgeted(addr, 101, &mut source, &mut quota, |rows| {
                assert_eq!(
                    rows.iter().map(|row| row.id).collect::<Vec<_>>(),
                    [101, 102, 103]
                );
                true
            })
        )
        .1
        .unwrap()
    })
    .await
    .unwrap();
    assert_eq!(quota.reservations, [(attempt, 101, 4), (attempt, 103, 2)]);
    assert_eq!(quota.statuses, [200, 200]);
    assert_eq!(quota.complete, [200, 200]);
    assert!(listener.accept().now_or_never().is_none());
}

#[tokio::test]
async fn cancelled_get_preserves_charge_transmission_and_consumed_tail() {
    let f = fixture();
    let mut recovery = suspended(Unordered, &f, "c", LIMITS);
    let mut quota = Quota::default();
    let (listener, _) = peer().await;
    let addr = listener.local_addr().unwrap();
    let mut source = stream::iter([Ok(f.rows["d"].live(30))]).chain(stream::pending());
    timeout(Duration::from_secs(3), async {
        tokio::select! {
            result = recovery.read_native(addr, 1, &mut source, &mut quota) => panic!("{result:?}"),
            () = async {
                let (mut socket, _) = listener.accept().await.unwrap();
                assert!(head(&mut socket).await.starts_with("GET "));
            } => {}
        }
    })
    .await
    .unwrap();
    assert_eq!(quota.reservations.len(), 1);
    assert!(quota.statuses.is_empty());
    assert_eq!(
        recovery.failed_transmission(),
        Some(Transmission::Uncertain)
    );
    assert_eq!(recovery.buffered(), 2);
    assert_eq!(recovery.baseline().unwrap().id, 100);
    assert!(!recovery.suspension().unwrap().interrupted);
    recovery.reconnect(4).unwrap();
    assert!(matches!(
        recovery.read_native(addr, 1, &mut source, &mut quota).await,
        Err(Error::Interrupted)
    ));
    assert_eq!(quota.reservations.len(), 1);
    assert_eq!(recovery.suspension().unwrap().generation, 3);
}

#[tokio::test(start_paused = true)]
async fn native_deadline_retains_suspension_without_reissuing() {
    let f = fixture();
    let mut recovery = suspended(Unordered, &f, "c", LIMITS);
    let before = (recovery.baseline(), recovery.suspension());
    let mut quota = Quota::default();
    let (listener, _) = peer().await;
    let addr = listener.local_addr().unwrap();
    assert!(matches!(
        recovery
            .read_native(addr, 1, &mut stream::pending(), &mut quota)
            .await,
        Err(Error::Deadline)
    ));
    assert_eq!((recovery.baseline(), recovery.suspension()), before);
    assert_eq!(quota.reservations.len(), 1);
    assert!(quota.complete.is_empty());
}

#[tokio::test]
async fn refuse_unsupported_binding_or_financial_conflict_before_reservation() {
    let f = fixture();
    let mut quota = Quota::default();
    let (listener, _) = peer().await;
    let addr = listener.local_addr().unwrap();
    let mut source = stream::pending();
    let mut other = Recovery::new(
        Instrument {
            symbol: "ETHUSDT",
            ..SPOT
        },
        3,
        LIMITS,
    )
    .unwrap();
    assert!(matches!(
        other.read_native(addr, 1, &mut source, &mut quota).await,
        Err(Error::Binding)
    ));
    let mut owner = Recovery::new(SPOT, 3, LIMITS).unwrap();
    owner.observe(f.rows["c"].live(1)).unwrap();
    assert_eq!(
        owner.observe(f.rows["price"].live(2)).unwrap(),
        Outcome::Suspended
    );
    let before = (owner.baseline(), owner.suspension());
    assert!(matches!(
        owner.read_native(addr, 1, &mut source, &mut quota).await,
        Err(Error::State)
    ));
    assert_eq!((owner.baseline(), owner.suspension()), before);
    let mut owner = suspended(Unordered, &f, "c", LIMITS);
    for invalid in ["127.0.0.1:0", "0.0.0.0:8080"] {
        assert!(matches!(
            owner
                .read_native(invalid.parse().unwrap(), 1, &mut source, &mut quota)
                .await,
            Err(Error::Binding)
        ));
    }
    assert!(quota.reservations.is_empty());
    assert!(listener.accept().now_or_never().is_none());
}

#[tokio::test]
async fn native_capacity_limits_distinguish_http_and_lost_live_input() {
    let f = fixture();
    let mut quota = Quota::default();
    let mut owner = suspended(
        Unordered,
        &f,
        "c",
        Limits {
            response_bytes: 1,
            ..LIMITS
        },
    );
    assert!(matches!(
        read(&mut owner, &mut quota, native_response("[]")).await,
        Err(Error::Transport(marketforge_http::Failure {
            cause: marketforge_http::Cause::Capacity,
            ..
        }))
    ));
    assert_eq!(quota.statuses, [200]);
    assert!(quota.complete.is_empty());
    assert!(!owner.suspension().unwrap().interrupted);

    let mut owner = suspended(
        Unordered,
        &f,
        "c",
        Limits {
            bytes: size_of::<Observation>(),
            ..LIMITS
        },
    );
    let (listener, _) = peer().await;
    let addr = listener.local_addr().unwrap();
    let mut source = stream::iter([Ok(f.rows["d"].live(3))]);
    assert!(matches!(
        owner.read_native(addr, 1, &mut source, &mut quota).await,
        Err(Error::Buffer)
    ));
    assert!(owner.suspension().unwrap().interrupted);
    assert!(matches!(
        owner.read_native(addr, 1, &mut source, &mut quota).await,
        Err(Error::Interrupted)
    ));
    assert_eq!(quota.reservations.len(), 2);
    assert_eq!(owner.baseline().unwrap().id, 100);
}
