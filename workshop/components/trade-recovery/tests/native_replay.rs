//! Logical replay of three disjoint B04 captures. Only the interruption and
//! loopback transport are synthetic. No cross-connection timing is inferred.
#[path = "native_replay/archive.rs"]
mod archive;

use archive::{Archive, Capture};
use futures_util::{StreamExt, stream};
use marketforge_conformance::http::{head, peer};
use marketforge_numerical::{Decimal, DecimalDecoder, Domain};
use marketforge_trade_recovery::{
    Attempt, Budget, Cost, Coverage, Discontinuity, Error, Fill, Limits, Live, Observation,
    Outcome, Pagination, Recovery, Suspension,
};
use marketforge_trades::{
    Feed, Group, Id, Market, Route,
    normalize::{Denomination, Exchange, Instrument, Native, Settings, Side},
};
use serde_json::Value;
use std::time::{Duration, SystemTime};
use tokio::{io::AsyncWriteExt, time::timeout};

const SPOT: Instrument<'static> = Instrument {
    exchange: Exchange::Binance,
    symbol: "BTCUSDT",
    market: Market::Spot,
    revision: 7,
    native: Denomination::Base,
    contract: None,
};

fn route(feed: Feed) -> Route<'static> {
    Route {
        feed,
        symbol: SPOT.symbol,
        market: SPOT.market,
    }
}

// The three pinned captures use unsigned fixed eight-place decimal strings.
// Construct exact units independently of the production decimal decoder.
fn exact(v: &Value) -> Decimal {
    let (whole, fraction) = v.as_str().unwrap().split_once('.').unwrap();
    assert_eq!(fraction.len(), 8);
    Decimal::new(format!("{whole}{fraction}").parse().unwrap(), 8)
}

fn reference(v: &Value, feed: Feed, received_ns: i128) -> Observation {
    let [id, maker, time, price, base] = if feed == Feed::BinanceTrade {
        assert_eq!(v["e"], "trade");
        assert_eq!(v["s"], "BTCUSDT");
        ["t", "m", "T", "p", "q"]
    } else {
        ["id", "isBuyerMaker", "time", "price", "qty"]
    };
    Observation {
        id: v[id].as_u64().unwrap(),
        feed,
        received_ns,
        fill: Fill {
            side: if v[maker].as_bool().unwrap() {
                Side::Sell
            } else {
                Side::Buy
            },
            event_ns: i128::from(v[time].as_u64().unwrap()) * 1_000_000,
            price: exact(&v[price]),
            base: exact(&v[base]),
        },
    }
}

fn recorded(
    capture: &Capture,
    feed: Feed,
    ids: std::ops::RangeInclusive<u64>,
) -> (Vec<Observation>, Vec<Live<'static>>) {
    let mut expected = Vec::new();
    let mut live = Vec::new();
    let ws = feed == Feed::BinanceTrade;
    for ordinal in (if ws { 2 } else { 1 })..capture.payloads.len() {
        let bytes = &capture.payloads[ordinal];
        let received_ns = i128::from(capture.manifest.records[ordinal].utc_ns);
        let wire: Value = serde_json::from_slice(bytes).unwrap();
        let rows = if ws {
            std::slice::from_ref(&wire)
        } else {
            wire.as_array().unwrap().as_slice()
        };
        let field = DecimalDecoder::new(Domain::NonNegative);
        let batch = Settings::new(route(feed), SPOT, field, Native(field))
            .unwrap()
            .detailed()
            .json(bytes, Some(received_ns))
            .unwrap();
        assert_eq!(batch.received_ns, Some(received_ns));
        assert_eq!(
            batch.sent_ns,
            wire.get("E")
                .map(|e| i128::from(e.as_u64().unwrap()) * 1_000_000)
        );
        assert_eq!(batch.frame().trades.len(), rows.len());
        for (row, v) in batch.frame().trades.iter().zip(rows) {
            let item = reference(v, feed, received_ns);
            assert_eq!(row.metadata.id, Id::Number(item.id));
            assert_eq!(row.group, Group::Individual);
            assert_eq!(row.side, item.fill.side);
            assert_eq!(row.event_ns, item.fill.event_ns);
            assert_eq!(row.price, item.fill.price);
            assert_eq!(row.quantity, item.fill.base);
            expected.push(item);
        }
        if ws {
            live.push(Live::from_batch(SPOT, 0, &batch).unwrap());
        }
    }
    // A property of these particular samples only.
    assert!(expected.iter().map(|r| r.id).eq(ids));
    (expected, live)
}

struct Charges<'a> {
    body: &'a [u8],
    complete_ns: Option<i128>,
    reserved: usize,
    statuses: Vec<u16>,
}

fn check_cost(cost: Cost<'_>) {
    assert_eq!(
        cost.attempt,
        Attempt {
            generation: 0,
            number: 1
        }
    );
    assert_eq!(cost.route, route(Feed::BinanceHistorical));
    assert_eq!(cost.instrument, SPOT);
    assert_eq!(cost.path, "/api/v3/historicalTrades");
    assert_eq!(cost.from_id, 1);
    assert_eq!(cost.limit, 20);
}

impl Budget for Charges<'_> {
    fn reserve(&mut self, cost: Cost<'_>) -> bool {
        check_cost(cost);
        self.reserved += 1;
        assert_eq!(self.reserved, 1, "unexpected continuation");
        true
    }
    fn status(&mut self, cost: Cost<'_>, status: u16) {
        check_cost(cost);
        self.statuses.push(status);
    }

    fn response(&mut self, cost: Cost<'_>, response: &marketforge_http::Response<Vec<u8>>) {
        assert!(self.complete_ns.replace(now_ns()).is_none());
        check_cost(cost);
        assert_eq!(response.body(), self.body);
        assert!(!response.headers().contains_key("x-marketforge-more"));
    }
}

fn now_ns() -> i128 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos() as i128
}

#[tokio::test]
#[ignore = "requires MARKETFORGE_B04_FIXTURES"]
async fn original_history_cannot_resume_after_reported_interruption() {
    let [ws, historical, recent] = Archive::open().captures();
    let (observations, live) = recorded(&ws, Feed::BinanceTrade, 7028094634..=7028094643);
    let (expected, _) = recorded(
        &historical,
        Feed::BinanceHistorical,
        4271859527..=4271859546,
    );
    recorded(&recent, Feed::BinanceRecent, 7028095611..=7028095630);
    let mut recovery = Recovery::new(
        SPOT,
        0,
        Limits {
            pages: 2,
            page_size: 20,
            records: 40,
            response_bytes: 4096,
            events: 10,
            bytes: 4096,
            elapsed: Duration::from_secs(3),
        },
    )
    .unwrap();
    assert_eq!(
        recovery.observe(live[0]).unwrap(),
        Outcome::Accepted(observations[0])
    );
    recovery.interrupt(live[1]).unwrap();
    let suspended = Suspension {
        generation: 0,
        cause: Discontinuity::Interrupted,
        trigger: observations[1],
        interrupted: false,
    };
    assert_eq!(recovery.suspension(), Some(suspended));
    let mut source = stream::iter(live[2..9].iter().copied().map(Ok)).chain(stream::pending());
    let mut charges = Charges {
        body: &historical.payloads[1],
        complete_ns: None,
        reserved: 0,
        statuses: Vec::new(),
    };
    let (listener, _) = peer().await;
    let address = listener.local_addr().unwrap();
    let serve = async {
        let (mut socket, _) = listener.accept().await.unwrap();
        let request = head(&mut socket).await;
        let target = historical
            .manifest
            .endpoint
            .strip_prefix("https://api.binance.com")
            .unwrap();
        assert_eq!(
            request.lines().next().unwrap(),
            format!("GET {target} HTTP/1.1")
        );
        let body = &historical.payloads[1];
        socket
            .write_all(
                format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                )
                .as_bytes(),
            )
            .await
            .unwrap();
        let sent = now_ns();
        socket.write_all(body).await.unwrap();
        sent
    };
    let (sent, page) = timeout(Duration::from_secs(5), async {
        tokio::join!(
            serve,
            recovery.read_native(address, 1, &mut source, &mut charges)
        )
    })
    .await
    .unwrap();
    let finished = charges.complete_ns.unwrap();
    let listener = listener.into_std().unwrap();
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    let page = page.unwrap();
    assert_eq!(charges.reserved, 1);
    assert_eq!(charges.statuses, [200]);
    check_cost(page.request);
    assert_eq!(page.pagination, Pagination::Unproven);
    assert_eq!(page.coverage, Coverage::Unknown);
    assert_eq!(page.suspension, suspended);
    assert_eq!(page.rows.len(), expected.len());
    let received_ns = page.rows[0].received_ns;
    assert!((sent..=finished).contains(&received_ns));
    for (row, recorded) in page.rows.iter().zip(expected) {
        assert_ne!(received_ns, recorded.received_ns);
        assert_eq!(
            *row,
            Observation {
                received_ns,
                ..recorded
            }
        );
    }
    assert!(matches!(
        recovery.observe(live[9]),
        Err(Error::Admission(marketforge_admission::Error::Suspended))
    ));
    assert_eq!(recovery.suspension(), Some(suspended));
    assert_eq!(recovery.buffered(), 8);
    assert_eq!(recovery.baseline(), Some(observations[0]));
}
