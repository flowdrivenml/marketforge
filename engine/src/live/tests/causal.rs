//! Typed Live consumers. Availability coordinates here are scripted, including
//! when the two independent public messages come from the offline fixture set.
use marketforge_conversion::{Denomination::*, causal::*};
use marketforge_numerical::{Decimal, DecimalDecoder, Domain, FixedPointDecoder};

const INSTRUMENT: Instrument<'_> = Instrument {
    exchange: Exchange::Bybit,
    market: Market::Linear,
    symbol: "BTCUSDT",
    revision: 1,
    base: "BTC",
    quote: "USDT",
    contract: None,
};

fn timestamp(ns: i128) -> Stamp {
    Stamp {
        ns,
        precision: Precision::Millis,
    }
}

#[test]
fn execution_with_no_history() {
    let output = FixedPointDecoder::new(4, Domain::NonNegative).unwrap();
    let result = INSTRUMENT
        .execution(
            Decimal::new(1, 3),
            Base,
            Quote,
            46681.into(),
            timestamp(1000000),
            &output,
        )
        .unwrap();
    assert_eq!(result.value.units(), 466810);
}

#[test]
fn index_and_mark_are_distinct_decision_inputs() {
    let source = Source {
        instrument: INSTRUMENT,
        stream: "tickers",
        kind: Kind::Mark,
        basis: Basis::Service,
        precision: Precision::Millis,
    };
    let mut history = History::new(source, 2).unwrap();
    let point = Observation {
        event: timestamp(5_000_000),
        available: Availability { ns: 3, ordinal: 1 },
        price: Some(10.into()),
    };
    history.observe(source, point).unwrap();
    let decision = Decision {
        event: timestamp(6_000_000),
        known: point.available,
    };
    let policy = Policy {
        boundary: Boundary::Before,
        max_age_ns: 1_000_000,
    };
    let index = Source {
        kind: Kind::Index,
        ..source
    };
    assert_eq!(
        history.select(index, decision, policy),
        Err(Error::Identity)
    );
    let selected = history.select(source, decision, policy).unwrap();
    let reference = Reference {
        source,
        policy,
        selected,
    };
    let decimal = DecimalDecoder::new(Domain::NonNegative);
    let result = INSTRUMENT
        .reference(1.into(), Base, Quote, reference, decision, &decimal)
        .unwrap();
    assert_eq!(result.value, 10.into());
    assert_eq!(result.provenance.source(), source);
}

#[cfg(all(feature = "observations", feature = "normalize"))]
#[test]
fn future_bybit_service_prices_cannot_value_an_earlier_execution() {
    use marketforge_observations::{Field, ReferenceKind, Route, Value};
    use marketforge_trades::{
        Feed,
        normalize::{self, Native, Settings},
    };
    let (trade, ticker) = if let Some(root) = std::env::var_os("MARKETFORGE_B04_FIXTURES") {
        let run = std::path::PathBuf::from(root).join("b04-19d8a39d");
        (
            std::fs::read(run.join("0012/2.bin")).unwrap(),
            std::fs::read(run.join("0235/1.bin")).unwrap(),
        )
    } else {
        (
            br#"{"topic":"publicTrade.BTCUSDT","type":"snapshot","ts":1797274038910,"data":[{"T":1797274038908,"s":"BTCUSDT","S":"Buy","v":"0.001","p":"46681.00","i":"a","seq":10}]}"#.to_vec(),
            br#"{"topic":"tickers.BTCUSDT","type":"snapshot","ts":1797274093459,"data":{"symbol":"BTCUSDT","lastPrice":"46705.70","markPrice":"46704.81","indexPrice":"46726.14"}}"#.to_vec()
        )
    };
    let i = INSTRUMENT;
    let decoder = DecimalDecoder::new(Domain::NonNegative);
    let wire = normalize::Instrument {
        exchange: i.exchange,
        market: i.market,
        symbol: i.symbol,
        revision: i.revision,
        contract: i.contract,
        native: Base,
    };
    let settings = Settings::new(
        marketforge_trades::Route {
            market: i.market,
            symbol: i.symbol,
            feed: Feed::BybitTrade,
        },
        wire,
        decoder,
        Native(decoder),
    )
    .unwrap();
    let batch = settings.json(&trade, None).unwrap();
    let row = batch.frame().trades[0];
    let event = timestamp(row.event_ns);
    let execution = i
        .execution(row.quantity, wire.native, Quote, row.price, event, &decoder)
        .unwrap();
    assert_eq!(execution.value, Decimal::new(46681, 3));
    assert_eq!(event.ns, 1_797_274_038_908_000_000);
    let route = Route {
        exchange: i.exchange,
        market: i.market,
        symbol: i.symbol,
        name: "tickers",
        rest: false,
        sbe: false,
    };
    let values = route
        .project::<{ Field::Mark.mask() | Field::Index.mask() }, _>(&ticker, |r| {
            Ok([
                r.reference(ReferenceKind::Mark, &decoder)?,
                r.reference(ReferenceKind::Index, &decoder)?,
            ])
        })
        .unwrap();
    let policy = Policy {
        boundary: Boundary::Through,
        max_age_ns: 100_000_000,
    };
    for (r, expected) in values[0].into_iter().zip([4670481, 4672614]) {
        let kind = match r.kind {
            ReferenceKind::Mark => Kind::Mark,
            ReferenceKind::Index => Kind::Index,
        };
        let source = Source {
            instrument: i,
            stream: route.name,
            kind,
            basis: Basis::Service,
            precision: Precision::Millis,
        };
        let mut history = History::new(source, 1).unwrap();
        let Value::Number(price) = r.price else {
            panic!("expected a price")
        };
        let observed = timestamp(r.timestamp_ns.unwrap());
        assert_eq!(observed.ns, 1_797_274_093_459_000_000);
        let known = Availability { ns: 11, ordinal: 0 };
        history
            .observe(
                source,
                Observation {
                    event: observed,
                    available: known,
                    price: Some(price),
                },
            )
            .unwrap();
        assert_eq!(
            history.select(source, Decision { event, known }, policy),
            Err(Error::Future)
        );
        let decision = Decision {
            event: observed,
            known,
        };
        let selected = history.select(source, decision, policy).unwrap();
        let revalued = i
            .reference(
                row.quantity,
                wire.native,
                Quote,
                Reference {
                    source,
                    policy,
                    selected,
                },
                decision,
                &decoder,
            )
            .unwrap();
        assert_eq!(revalued.value, Decimal::new(expected, 5));
        assert_eq!(revalued.provenance.event(), observed);
        assert_eq!(revalued.provenance.source().kind, kind);
    }
}
