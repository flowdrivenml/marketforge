use super::*;
use admission::{Consecutive, Order};
use futures_util::{StreamExt, stream};
use marketforge_conformance::http::{head, peer};
use marketforge_numerical::Domain;
use marketforge_trades::normalize::{Denomination, Exchange, Settings};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use tokio::{
    io::AsyncWriteExt,
    time::{Instant, timeout},
};

const SPOT: Instrument<'static> = Instrument {
    exchange: Exchange::Binance,
    symbol: "BTCUSDT",
    market: Market::Spot,
    revision: 7,
    native: Denomination::Base,
    contract: None,
};
const LIMITS: Limits = Limits {
    pages: 4,
    page_size: 4,
    records: 12,
    response_bytes: 4096,
    events: 8,
    bytes: 4096,
    elapsed: Duration::from_secs(2),
};

#[derive(Deserialize)]
struct Fixture {
    baseline_id: u64,
    rows: BTreeMap<String, Row>,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    domain: String,
    pages: Vec<Vec<String>>,
    live: Vec<String>,
    expected: Vec<String>,
}

#[derive(Deserialize)]
struct Row {
    id: u64,
    event_ms: u64,
    side: String,
    price: String,
    base: String,
}

fn fixture() -> Fixture {
    serde_json::from_str(include_str!(
        "../../../../.agents/tasks/15-historical-trade-recovery/cases.json"
    ))
    .unwrap()
}

impl Row {
    fn rest(&self) -> Value {
        json!({"id":self.id, "price":self.price, "qty":self.base,
               "isBuyerMaker":self.side == "sell", "time":self.event_ms})
    }

    fn live(&self, receipt: i128) -> Live<'static> {
        let wire = json!({"e":"trade","s":SPOT.symbol,"t":self.id,
            "m": self.side == "sell", "p": self.price, "q":self.base,
            "T":self.event_ms, "E":self.event_ms + 1});
        decode(SPOT, Feed::BinanceTrade, wire, receipt).unwrap()
    }

    fn check(&self, row: &Observation) {
        assert_eq!(row.id, self.id);
        assert_eq!(
            row.fill,
            Fill {
                event_ns: i128::from(self.event_ms) * 1_000_000,
                side: match self.side.as_str() {
                    "sell" => Side::Sell,
                    "buy" => Side::Buy,
                    _ => panic!(),
                },
                price: self.price.parse().unwrap(),
                base: self.base.parse().unwrap(),
            }
        );
    }
}

fn decode(
    instrument: Instrument<'static>,
    feed: Feed,
    wire: Value,
    receipt: i128,
) -> Result<Live<'static>> {
    let field = DecimalDecoder::new(Domain::NonNegative);
    let route = Route {
        feed,
        symbol: SPOT.symbol,
        market: Market::Spot,
    };
    let bytes = serde_json::to_vec(&wire).unwrap();
    let batch = Settings::new(route, instrument, field, Native(field))?
        .detailed()
        .json(&bytes, Some(receipt))?;
    Live::from_batch(instrument, 3, &batch)
}

fn suspended<O: OrderPolicy>(
    order: O,
    f: &Fixture,
    trigger: &str,
    limits: Limits,
) -> Recovery<'static, O> {
    let domains = if O::REQUIRED == Sequence::Consecutive {
        Domains::Common
    } else {
        Domains::Separate
    };
    let mut recovery = Recovery::bind(SPOT, 3, limits, order, domains).unwrap();
    let initial = Row {
        id: f.baseline_id,
        side: "buy".into(),
        event_ms: 1699999999999,
        price: "42000.01".into(),
        base: "0.01".into(),
    }
    .live(1);
    assert_eq!(
        recovery.observe(initial).unwrap(),
        Outcome::Accepted(initial.row)
    );
    let live = f.rows[trigger].live(2);
    if O::REQUIRED == Sequence::Consecutive {
        assert_eq!(recovery.observe(live).unwrap(), Outcome::Suspended);
        let Discontinuity::Admission(d) = recovery.suspension().unwrap().cause else {
            panic!()
        };
        assert_eq!(
            (d.evidence.order, d.action),
            (Order::ConfirmedGap, Action::RequestRecovery)
        );
    } else {
        recovery.interrupt(live).unwrap();
    }
    recovery
}

fn script(f: &Fixture, pages: &[Vec<String>]) -> Vec<(u64, String)> {
    let mut cursor = f.baseline_id + 1;
    pages
        .iter()
        .enumerate()
        .map(|(i, tokens)| {
            let rows: Vec<_> = tokens.iter().map(|t| f.rows[t].rest()).collect();
            let body = serde_json::to_string(&rows).unwrap();
            let page = (cursor, response(&body, i + 1 < pages.len()));
            if let Some(last) = tokens.last() {
                cursor = f.rows[last].id + 1;
            }
            page
        })
        .collect()
}

fn response(body: &str, more: bool) -> String {
    format!(
        "HTTP/1.1 200 OK\r\nX-MarketForge-More: {}\r\nContent-Length: {}\r\n\r\n{body}",
        u8::from(more),
        body.len()
    )
}

async fn attempt<O: OrderPolicy>(
    recovery: &mut Recovery<'static, O>,
    pages: Vec<(u64, String)>,
    live: Vec<Live<'static>>,
    deliver: impl FnOnce(&[Observation]) -> bool,
) -> Result<Attempt> {
    let (listener, _) = peer().await;
    let addr = listener.local_addr().unwrap();
    let script = async {
        for (cursor, page) in pages {
            let (mut socket, _) = listener.accept().await.unwrap();
            let request = head(&mut socket).await;
            assert_eq!(
                request.lines().next().unwrap(),
                format!(
                    "GET /api/v3/historicalTrades?symbol=BTCUSDT&fromId={cursor}&limit=4 HTTP/1.1"
                )
            );
            socket.write_all(page.as_bytes()).await.unwrap();
        }
    };
    let mut source = stream::iter(live.into_iter().map(Ok)).chain(stream::pending());
    timeout(Duration::from_secs(4), async {
        tokio::join!(script, recovery.run(addr, 101, &mut source, deliver)).1
    })
    .await
    .unwrap()
}

async fn vector<O: OrderPolicy>(f: &Fixture, case: &Case, order: O) {
    let mut recovery = suspended(order, f, &case.live[0], LIMITS);
    let before = (recovery.baseline(), recovery.suspension());
    let live: Vec<_> = case
        .live
        .iter()
        .enumerate()
        .skip(1)
        .map(|(i, t)| f.rows[t].live(2 + i as i128))
        .collect();
    let mut batches = vec![];
    let result = attempt(
        &mut recovery,
        script(f, &case.pages),
        live.clone(),
        |rows| {
            batches.push(rows.to_vec());
            true
        },
    )
    .await;
    if case.expected.is_empty() {
        let error = result.unwrap_err();
        match case.name.as_str() {
            "no_common_domain" => assert!(matches!(error, Error::Unproven)),
            key if key.ends_with("conflict") => assert!(matches!(error, Error::Conflict(_))),
            _ => assert!(matches!(error, Error::Coverage), "{}: {error:?}", case.name),
        }
        assert!(batches.is_empty());
        assert_eq!((recovery.baseline(), recovery.suspension()), before);
        assert_eq!(recovery.buffered(), case.live.len());
        assert!(matches!(
            recovery.observe(f.rows["a"].live(20)),
            Err(Error::Admission(admission::Error::Suspended))
        ));
    } else {
        result.unwrap();
        assert_eq!(batches.len(), 1);
        assert_eq!(batches[0].len(), case.expected.len(), "{}", case.name);
        for (token, row) in case.expected.iter().zip(&batches[0]) {
            f.rows[token].check(row);
            if case.pages.iter().flatten().any(|t| f.rows[t].id == row.id) {
                assert_eq!(row.feed, Feed::BinanceHistorical);
                assert!(row.received_ns > 1_000_000);
            } else {
                assert_eq!(row, &live.iter().find(|r| r.row.id == row.id).unwrap().row);
            }
        }
        assert_eq!(recovery.baseline().as_ref(), batches[0].last());
        assert_eq!(recovery.suspension(), None);
        assert_eq!(recovery.buffered(), 0);
    }
}

#[tokio::test]
async fn all_ordered_recovery_vectors() {
    let f = fixture();
    assert_eq!(f.cases.len(), 15);
    for case in &f.cases {
        match case.domain.as_str() {
            "synthetic_consecutive" => vector(&f, case, Consecutive::default()).await,
            "unproven" => vector(&f, case, Unordered).await,
            other => panic!("unexpected domain {other}"),
        }
    }
}

#[tokio::test]
async fn refused_batch_retries_with_the_original_tail_and_commits_once() {
    let f = fixture();
    let mut recovery = suspended(Consecutive::default(), &f, "c", LIMITS);
    let before = (recovery.baseline(), recovery.suspension());
    let pages = script(&f, &f.cases[0].pages);
    let d = f.rows["d"].live(25);
    let first = attempt(&mut recovery, pages.clone(), vec![d], |rows| {
        assert_eq!(rows.last(), Some(&d.row));
        false
    })
    .await;
    assert!(matches!(first, Err(Error::Delivery)));
    assert_eq!(before, (recovery.baseline(), recovery.suspension()));
    assert_eq!(recovery.buffered(), 2);
    let mut delivered = Vec::new();
    let success = attempt(&mut recovery, pages, vec![], |rows| {
        delivered.extend(rows.iter().map(|r| r.id));
        true
    })
    .await
    .unwrap();
    assert_eq!(
        success,
        Attempt {
            generation: 3,
            number: 2
        }
    );
    assert_eq!(delivered, [101, 102, 103, 104]);
    assert_eq!(recovery.baseline(), Some(d.row));
    assert!(matches!(recovery.begin(), Err(Error::State)));
    assert_eq!(recovery.observe(d).unwrap(), Outcome::Suppressed);
    let e = f.rows["e"].live(26);
    assert_eq!(recovery.observe(e).unwrap(), Outcome::Accepted(e.row));
}

fn reject(_: &[Observation]) -> bool {
    panic!("attempt published a candidate")
}

#[tokio::test]
async fn separate_http_venue_page_cursor_and_record_failures() {
    let f = fixture();
    let mut recovery = suspended(Consecutive::default(), &f, "c", LIMITS);
    let before = (recovery.baseline(), recovery.suspension());
    let pages = script(&f, &f.cases[2].pages);
    let mut malformed = pages.clone();
    malformed[1].1 = response(&format!("[{},{{}}]", f.rows["c"].rest()), false);
    assert!(matches!(
        attempt(&mut recovery, malformed, vec![], reject).await,
        Err(Error::Decode(_))
    ));
    assert!(matches!(
        attempt(
            &mut recovery,
            vec![pages[0].clone(), (103, pages[0].1.clone())],
            vec![],
            reject
        )
        .await,
        Err(Error::Cursor)
    ));
    let mut one = async |message: String| {
        attempt(&mut recovery, vec![(101, message)], vec![], reject)
            .await
            .unwrap_err()
    };
    assert!(matches!(
        one(response("[]", false).replace("200 OK", "429 Busy")).await,
        Error::Status(429)
    ));
    assert!(matches!(
        one(response(r#"{"code":-1,"msg":"no"}"#, false)).await,
        Error::Venue
    ));
    assert!(matches!(
        one(response("[]", false).replace("More: 0", "More: 2")).await,
        Error::Page
    ));
    assert!(matches!(
        one(response("[]", false).replace("Length: 2", "Length: 20")).await,
        Error::Transport(_)
    ));
    assert!(matches!(one(response("[]", true)).await, Error::Cursor));
    let oversized = vec![f.rows["a"].rest(); 5];
    assert!(matches!(
        one(response(&json!(oversized).to_string(), false)).await,
        Error::Budget
    ));
    let mut end = f.rows["c"].rest();
    end["id"] = json!(u64::MAX);
    assert!(matches!(
        one(response(&json!([end]).to_string(), true)).await,
        Error::Bounds
    ));
    assert_eq!((recovery.baseline(), recovery.suspension()), before);
}

#[tokio::test]
async fn bounded_http_and_pagination_count_overlap() {
    let f = fixture();
    let page = script(&f, &f.cases[2].pages)[0].clone();
    for limits in [
        Limits { pages: 1, ..LIMITS },
        Limits {
            response_bytes: 8,
            ..LIMITS
        },
    ] {
        let mut recovery = suspended(Consecutive::default(), &f, "c", limits);
        let err = attempt(&mut recovery, vec![page.clone()], vec![], reject)
            .await
            .unwrap_err();
        if limits.pages == 1 {
            assert!(matches!(err, Error::Budget));
        } else {
            assert!(matches!(
                err,
                Error::Transport(marketforge_http::Failure {
                    cause: marketforge_http::Cause::Capacity,
                    ..
                })
            ));
        }
        assert_eq!(recovery.baseline().unwrap().id, 100);
        assert!(recovery.suspension().is_some());
    }
    let mut recovery = suspended(
        Consecutive::default(),
        &f,
        "c",
        Limits {
            records: 4,
            ..LIMITS
        },
    );
    let body = json!([
        f.rows["a"].rest(),
        f.rows["b"].rest(),
        f.rows["b"].rest(),
        f.rows["c"].rest()
    ]);
    let exhausted = vec![(101, response(&body.to_string(), true))];
    assert!(matches!(
        attempt(&mut recovery, exhausted, vec![], reject).await,
        Err(Error::Budget)
    ));
    assert_eq!(recovery.baseline().unwrap().id, 100);
    assert!(recovery.suspension().is_some());
}

#[tokio::test]
async fn lost_tail_blocks_retry_even_if_history_alone_would_pass() {
    let f = fixture();
    for limits in [
        Limits {
            events: 2,
            ..LIMITS
        },
        Limits {
            bytes: 2 * size_of::<Observation>(),
            ..LIMITS
        },
    ] {
        let mut recovery = suspended(Consecutive::default(), &f, "c", limits);
        let mut source = stream::iter([Ok(f.rows["d"].live(4)), Ok(f.rows["e"].live(5))]);
        let (listener, _) = peer().await;
        let result = recovery
            .run(listener.local_addr().unwrap(), 101, &mut source, reject)
            .await;
        assert!(matches!(result, Err(Error::Buffer)));
        assert_eq!(recovery.buffered(), 2);
        assert_eq!(recovery.baseline().unwrap().id, 100);
        assert!(recovery.suspension().unwrap().interrupted);
        assert!(matches!(recovery.begin(), Err(Error::Interrupted)));
    }
}

#[test]
fn revision_granularity_and_generation_fences() {
    let f = fixture();
    let mut recovery = suspended(Consecutive::default(), &f, "c", LIMITS);
    let earlier = recovery.begin().unwrap();
    let current = recovery.begin().unwrap();
    let deadline = Instant::now() + LIMITS.elapsed;
    assert!(matches!(
        recovery.finish(earlier, vec![], deadline, reject),
        Err(Error::Stale)
    ));
    let aggregate = json!({"e":"aggTrade","s":SPOT.symbol,"a":104,"f":1,"l":2,
        "m":true,"p":"3","q":"4","T":1,"E":2});
    assert!(matches!(
        decode(SPOT, Feed::BinanceAggregate, aggregate, 3),
        Err(Error::Binding)
    ));
    let mut other = f.rows["d"].live(4);
    other.instrument.revision += 1;
    assert!(matches!(recovery.retain(Ok(other)), Err(Error::Binding)));
    assert!(recovery.suspension().unwrap().interrupted);
    recovery.reconnect(4).unwrap();
    assert!(matches!(
        recovery.finish(current, vec![], deadline, reject),
        Err(Error::Stale)
    ));
    assert!(matches!(
        recovery.observe(f.rows["e"].live(5)),
        Err(Error::Stale)
    ));
    assert_eq!(recovery.baseline().unwrap().id, 100);
    assert_eq!(recovery.suspension().unwrap().generation, 3);
}

#[tokio::test]
async fn cancellation_preserves_consumed_tail_and_discards_inflight_http() {
    let f = fixture();
    let mut recovery = suspended(Consecutive::default(), &f, "c", LIMITS);
    let (listener, _) = peer().await;
    let d = f.rows["d"].live(30);
    let mut source = stream::iter([Ok(d)]).chain(stream::pending());
    let addr = listener.local_addr().unwrap();
    let mut socket = timeout(Duration::from_secs(3), async {
        tokio::select! {
            result = recovery.run(addr,101,&mut source,reject) => panic!("{result:?}"),
            socket = async {
                let (mut socket, _) = listener.accept().await.unwrap();
                assert!(head(&mut socket).await.starts_with("GET "));
                socket
            } => socket
        }
    })
    .await
    .unwrap();
    use tokio::io::AsyncReadExt;
    assert_eq!(
        timeout(Duration::from_secs(1), socket.read(&mut [0]))
            .await
            .unwrap()
            .unwrap(),
        0
    );
    assert_eq!(recovery.buffered(), 2);
    assert_eq!(recovery.baseline().unwrap().id, 100);
    let success = attempt(
        &mut recovery,
        script(&f, &f.cases[0].pages),
        vec![],
        |rows| {
            assert_eq!(rows.last(), Some(&d.row));
            true
        },
    )
    .await
    .unwrap();
    assert_eq!(success.number, 2);
}

#[tokio::test(start_paused = true)]
async fn deadline_and_source_end_cannot_publish() {
    let f = fixture();
    let mut recovery = suspended(Consecutive::default(), &f, "c", LIMITS);
    let (listener, _) = peer().await;
    let addr = listener.local_addr().unwrap();
    assert!(matches!(
        recovery
            .run(addr, 101, &mut stream::pending(), reject)
            .await,
        Err(Error::Deadline)
    ));
    assert_eq!(recovery.baseline().unwrap().id, 100);
    assert!(!recovery.suspension().unwrap().interrupted);
    assert!(matches!(
        recovery.run(addr, 101, &mut stream::empty(), reject).await,
        Err(Error::Interrupted)
    ));
    assert!(recovery.suspension().unwrap().interrupted);
}

#[tokio::test]
async fn promised_follow_up_page_must_advance_even_after_matching_trigger() {
    let f = fixture();
    let mut recovery = suspended(Consecutive::default(), &f, "c", LIMITS);
    let mut pages = script(&f, &f.cases[0].pages);
    pages[0].1 = pages[0].1.replace("More: 0", "More: 1");
    pages.push((104, response("[]", false)));
    let result = attempt(&mut recovery, pages, vec![], |_| true).await;
    assert!(matches!(result, Err(Error::Cursor)), "{result:?}");
    assert_eq!(recovery.baseline().unwrap().id, 100);
    assert!(recovery.suspension().is_some());
}

#[tokio::test]
async fn separate_domains_remain_unproven_even_with_individually_ordered_ids() {
    let f = fixture();
    let mut recovery =
        Recovery::bind(SPOT, 3, LIMITS, Consecutive::default(), Domains::Separate).unwrap();
    recovery.observe(f.rows["a"].live(1)).unwrap();
    recovery.interrupt(f.rows["c"].live(2)).unwrap();
    let pages = script(&f, &f.cases[0].pages);
    assert!(matches!(
        attempt(&mut recovery, pages, vec![], reject).await,
        Err(Error::Unproven)
    ));
    assert_eq!(recovery.baseline().unwrap().id, 101);
    assert!(recovery.suspension().is_some());
}

#[test]
fn native_ids_do_not_imply_order_and_conflicts_do_not_request_recovery() {
    let f = fixture();
    let mut recovery = Recovery::new(SPOT, 3, LIMITS).unwrap();
    for token in ["a", "c"] {
        let item = f.rows[token].live(2);
        assert_eq!(recovery.observe(item).unwrap(), Outcome::Accepted(item.row));
    }
    assert_eq!(
        recovery.observe(f.rows["scaled"].live(3)).unwrap(),
        Outcome::Suppressed
    );
    assert_eq!(
        recovery.observe(f.rows["price"].live(4)).unwrap(),
        Outcome::Suspended
    );
    let Discontinuity::Admission(d) = recovery.suspension().unwrap().cause else {
        panic!()
    };
    assert_eq!(d.evidence.membership, admission::Membership::Conflict);
    assert_eq!(d.evidence.order, Order::Unverified);
    assert_eq!(d.action, Action::Suspend);
    assert!(matches!(recovery.begin(), Err(Error::State)));
    f.rows["c"].check(&recovery.baseline().unwrap());
}

mod native;
