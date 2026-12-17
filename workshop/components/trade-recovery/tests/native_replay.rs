//! Logical replay of three disjoint B04 captures. Only the interruption and
//! loopback transport are synthetic. No cross-connection timing is inferred.
#[path = "native_replay/archive.rs"]
mod archive;

use archive::{Archive, Capture};
use marketforge_numerical::{Decimal, DecimalDecoder, Domain};
use marketforge_trade_recovery::{Fill, Live, Observation};
use marketforge_trades::{
    Feed, Group, Id, Market, Route,
    normalize::{Denomination, Exchange, Instrument, Native, Settings, Side},
};
use serde_json::Value;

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

#[test]
#[ignore = "requires MARKETFORGE_B04_FIXTURES"]
fn original_fields_and_receipts() {
    let [ws, historical, recent] = Archive::open().captures();
    recorded(&ws, Feed::BinanceTrade, 7028094634..=7028094643);
    recorded(
        &historical,
        Feed::BinanceHistorical,
        4271859527..=4271859546,
    );
    recorded(&recent, Feed::BinanceRecent, 7028095611..=7028095630);
}
