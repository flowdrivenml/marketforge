//! C04 synchronous boundaries. Socket, timers, receipt wall clock and reporting
//! excluded. Same two-row Bitget message as the deterministic Live peer.
use marketforge_exchanges::{Exchange, Market};
use marketforge_numerical::{Domain, FixedPointDecoder as Fixed};
use marketforge_observability::{
    Counter, Distribution, Elapsed, FrameMetrics, Gauge, Health, Metrics,
};
use marketforge_sdk::observability::Signal;
use marketforge_subscription::Bitget;
use marketforge_trades::{
    Feed, Route,
    normalize::{self, Denomination, Instrument, Native, Packet, Settings},
};
use std::{hint::black_box, time::Duration};

pub type Input = [Settings<'static, Fixed, Native<Fixed>>; 1];

pub fn settings() -> Input {
    let market = Market::Spot;
    let symbol = "BTCUSDT";
    [Settings::new(
        Route {
            feed: Feed::BitgetTrade,
            market,
            symbol,
        },
        Instrument {
            exchange: Exchange::Bitget,
            market,
            symbol,
            revision: 2,
            native: Denomination::Base,
            contract: None,
        },
        Fixed::new(2, Domain::NonNegative).unwrap(),
        Native(Fixed::new(3, Domain::NonNegative).unwrap()),
    )
    .unwrap()]
}

const MESSAGE: &[u8] = br#"{"action":"update","arg":{"instType":"spot","topic":"publicTrade","symbol":"BTCUSDT"},"ts":16,"data":[{"symbol":"BTCUSDT","i":"1","T":"14","p":"12.34","v":"0.123","S":"sell"},{"symbol":"BTCUSDT","i":"2","T":"15","p":"12.35","v":"0.124","S":"buy"}]}"#;
pub const EXPECTED: i64 = 1234 * 123 + 1235 * 124;

#[inline(never)]
fn decode(input: &Input) -> Packet<'static, Fixed, Native<Fixed>> {
    normalize::text::<Bitget, _, _, 1>(input, black_box(MESSAGE), 17_000_000).unwrap()
}

#[cold]
#[inline(never)]
fn unexpected() -> ! {
    panic!("unexpected control")
}

#[inline(never)]
fn consume(batch: &normalize::Output<'_, Fixed, Native<Fixed>, normalize::Details<'_>>) -> i64 {
    black_box(
        batch
            .frame()
            .trades
            .iter()
            .map(|t| t.price.units() * t.quantity.units())
            .sum(),
    )
}

#[inline(always)]
fn plain(input: &Input) -> i64 {
    let packet = decode(input);
    let Packet::Data(0, batch) = packet else {
        unexpected()
    };
    consume(&batch)
}

#[inline(always)]
fn observed<M: FrameMetrics>(m: &mut M, input: &Input) -> i64 {
    let receipt = m.received();
    m.signal(Signal::Activity);
    let start = m.begin();
    let packet = decode(input);
    let sample = m.decoded(start);
    let Packet::Data(0, batch) = packet else {
        unexpected()
    };
    let rows = &batch.frame().trades;
    let call = m.calling();
    let result = consume(&batch);
    m.delivered(receipt, sample, call, rows.len());
    result
}

// SAFETY: These private development executables reserve the two unique
// marketforge_e06_* symbols for inspection. No external ABI is provided.
#[unsafe(export_name = "marketforge_e06_plain")]
#[inline(never)]
fn direct(input: &Input) -> i64 {
    plain(input)
}

// SAFETY: Unique symbol reserved above.
#[unsafe(export_name = "marketforge_e06_disabled")]
#[inline(never)]
fn disabled(input: &Input) -> i64 {
    let mut m: Metrics = Metrics::default();
    observed(&mut m, input)
}

pub trait Runner {
    fn run<M>(&mut self, label: &str, make: impl Fn() -> M, work: impl Fn(&mut M, &Input) -> i64);
}

pub fn suite(r: &mut impl Runner) {
    let input = settings();
    assert_eq!(direct(&input), EXPECTED);
    assert_eq!(disabled(&input), EXPECTED);
    r.run("plain", || (), |_, input| plain(input));
    r.run("disabled", Metrics::default, observed::<Metrics>);
    let distribution =
        |every: u64| Distribution::new(Duration::from_secs(1), every.try_into().unwrap()).unwrap();
    macro_rules! case {
        ($name:literal,$frames:expr,$batch:expr,$health:expr,$decode:expr,$consume:expr,$total:expr) => {
            r.run(
                $name,
                || {
                    let mut m = Metrics {
                        frames: $frames,
                        rows: (),
                        batch: $batch,
                        health: $health,
                        early_rows: (),
                        decode: $decode,
                        consume: $consume,
                        total: $total,
                    };
                    m.signal(Signal::Connected);
                    m
                },
                observed,
            );
        };
    }
    case!("frames", Counter::default(), (), (), (), (), ());
    case!("batch", (), Gauge::default(), (), (), (), ());
    case!("health", (), (), Health::default(), (), (), ());
    case!("elapsed", (), (), (), Elapsed::default(), (), ());
    case!("sample16", (), (), (), distribution(16), (), ());
    case!("full", (), (), (), distribution(1), (), ());
    case!(
        "combined",
        Counter::default(),
        Gauge::default(),
        Health::default(),
        distribution(1),
        distribution(1),
        distribution(1)
    );
}
