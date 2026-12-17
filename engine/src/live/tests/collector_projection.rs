//! Synthetic E04 boundary. No catalogue lookup, filesystem writes or network.
#[path = "../collector/projection.rs"]
mod projection;

use marketforge_admission::{
    Action, ContentAwareWindow, Eviction, RejectInvalid, TradeContent, TradeGate, Unordered,
};
use marketforge_engine::canonical::{
    EventEnvelope, Exchange as CanonicalExchange, Trade, TradeSide,
};
use marketforge_numerical::{Decimal, DecimalDecoder, Domain};
use marketforge_subscription::Binance;
use marketforge_trades::{
    Feed, Market, Route,
    normalize::{Denomination, Exchange, Instrument, Native, Packet, Settings, text},
};
use projection::{Batch, Binding, Error};

const ROUTE: Route<'static> = Route {
    feed: Feed::BinanceTrade,
    market: Market::Spot,
    symbol: "BTCUSDT",
};
const SOURCE: Binding<'static> = Binding {
    instrument: Instrument {
        exchange: Exchange::Binance,
        market: Market::Spot,
        symbol: "BTCUSDT",
        revision: 7,
        native: Denomination::Base,
        contract: None,
    },
    instrument_id: 41,
    stream_id: "fixture.binance.spot.trade",
};
const RECEIPT: i128 = 1_700_000_000_135_123_456;
const WIRE: &str = r#"{"e":"trade","s":"BTCUSDT","E":1700000000127,"T":1700000000123,"t":18446744073709551615,"m":true,"p":"12345.6700","q":"0.0000000000000000000000000001"}"#;

fn settings(feed: Feed) -> Settings<'static, DecimalDecoder, Native<DecimalDecoder>> {
    let d = DecimalDecoder::new(Domain::NonNegative);
    Settings::new(Route { feed, ..ROUTE }, SOURCE.instrument, d, Native(d)).unwrap()
}

fn decode(wire: &str, receipt: i128) -> Batch<'_> {
    let Packet::Data(0, batch) =
        text::<Binance, _, _, 1>(&[settings(ROUTE.feed)], wire.as_bytes(), receipt).unwrap()
    else {
        panic!("expected trade for selection zero")
    };
    batch
}

#[test]
fn individual_trade_survives_the_borrowed_frame() {
    let trade = {
        let wire = WIRE.to_owned();
        let batch = decode(&wire, RECEIPT);
        assert_eq!(batch.sent_ns, Some(1_700_000_000_127_000_000));
        SOURCE.project(&batch).unwrap()
    };
    assert_eq!(
        trade,
        Trade {
            envelope: EventEnvelope {
                event_timestamp_ns: 1_700_000_000_123_000_000,
                system_timestamp_ns: Some(1_700_000_000_135_123_456),
                exchange: CanonicalExchange::Binance,
                instrument_id: 41,
                symbol: "BTCUSDT".into(),
                stream_id: "fixture.binance.spot.trade".into(),
            },
            trade_id: Some("18446744073709551615".into()),
            sequence: None,
            side: TradeSide::Sell,
            price: Decimal::new(1_234_567, 2),
            quantity_base: Some(Decimal::new(1, 28)),
            quantity_quote: None,
            quantity_contracts: None,
            is_rpi: None,
            trade_iv: None,
            mark_iv: None,
            index_price: None,
            mark_price: None,
        }
    );
    let buy = WIRE.replace("true", "false");
    assert_eq!(
        SOURCE.project(&decode(&buy, RECEIPT)).unwrap().side,
        TradeSide::Buy
    );
}

#[test]
fn route_revision_and_envelope_are_bound_before_admission() {
    let batch = decode(WIRE, RECEIPT);
    let mut stale = SOURCE;
    stale.instrument.revision += 1;
    assert!(matches!(stale.project(&batch), Err(Error::Binding)));
    for bad in [
        Binding {
            instrument_id: 0,
            ..SOURCE
        },
        Binding {
            stream_id: " ",
            ..SOURCE
        },
    ] {
        assert!(matches!(bad.project(&batch), Err(Error::Canonical(_))));
    }
    let raw=br#"{"e":"aggTrade","s":"BTCUSDT","E":41,"T":37,"m":true,"p":"1.25","q":"2","a":10,"f":40,"l":43}"#;
    let aggregate = settings(Feed::BinanceAggregate)
        .detailed()
        .json(raw, Some(RECEIPT))
        .unwrap();
    assert!(matches!(SOURCE.project(&aggregate), Err(Error::Binding)));
    let extra = WIRE.replace(r#""m":true"#, r#""m":true,"nq":"0.1""#);
    assert!(matches!(
        SOURCE.project(&decode(&extra, RECEIPT)),
        Err(Error::Shape)
    ));
}

#[test]
fn clocks_require_lossless_nanoseconds() {
    let mut batch = decode(WIRE, i128::from(i64::MAX));
    assert_eq!(
        SOURCE.project(&batch).unwrap().envelope.system_timestamp_ns,
        Some(i64::MAX)
    );
    for stamp in [
        None,
        Some(i128::from(i64::MAX) + 1),
        Some(i128::from(i64::MIN) - 1),
    ] {
        batch.received_ns = stamp;
        assert!(matches!(SOURCE.project(&batch), Err(Error::Timestamp)));
    }
    let overflow = WIRE.replace("1700000000123", "9223372036855");
    assert!(matches!(
        SOURCE.project(&decode(&overflow, RECEIPT)),
        Err(Error::Timestamp)
    ));
}

#[test]
fn preflight_precedes_content_aware_admission() {
    let mut gate = TradeGate::new(
        ROUTE,
        SOURCE.instrument,
        0,
        1,
        ContentAwareWindow::<TradeContent>::new(4, 64, Eviction::Fifo).unwrap(),
        Unordered,
        RejectInvalid,
    )
    .unwrap();
    let mut accepted = Vec::with_capacity(2);
    let mut consume = |wire: &str, stamp| {
        let Ok(Packet::Data(0, batch)) =
            text::<Binance, _, _, 1>(&[settings(ROUTE.feed)], wire.as_bytes(), stamp)
        else {
            return false;
        };
        let Ok(row) = SOURCE.project(&batch) else {
            return false;
        };
        let Ok(decisions) = gate.admit(0, &batch) else {
            return false;
        };
        match decisions[0].action {
            Action::Accept => accepted.push(row),
            Action::Suppress => {}
            other => panic!("unexpected decision {other:?}"),
        }
        true
    };
    assert!(!consume(&WIRE.replace("12345.6700", "0"), RECEIPT));
    assert!(!consume(
        &WIRE.replace("0.0000000000000000000000000001", "0"),
        RECEIPT
    ));
    assert!(!consume(WIRE, i128::MAX));
    assert!(consume(WIRE, RECEIPT));
    assert!(consume(WIRE, RECEIPT + 1));
    assert!(!consume(
        &WIRE.replace("12345.6700", "12345.68"),
        RECEIPT + 2
    ));
    assert!(consume(
        &WIRE.replace("18446744073709551615", "17"),
        RECEIPT + 3
    ));
    assert_eq!(accepted.len(), 2);
    assert_eq!(
        accepted[0].trade_id.as_deref(),
        Some("18446744073709551615")
    );
    assert_eq!(
        accepted[0].envelope.system_timestamp_ns,
        Some(1_700_000_000_135_123_456)
    );
    assert_eq!(accepted[1].trade_id.as_deref(), Some("17"));
    assert_eq!(
        accepted[0].envelope.event_timestamp_ns,
        accepted[1].envelope.event_timestamp_ns
    );
}
