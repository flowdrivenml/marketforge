//! Shared G03 classification workload. No network or signing.
#[path = "../../../../../benchmarking/tests/support/meter.rs"]
mod meter;
use marketforge_auth::orders::{Action, Outcome, Prepared, Route};
use marketforge_execution::{AccountMode, Binding, BybitIntent, Product, Terms};
use marketforge_numerical::{Decimal, DecimalDecoder, Domain::*};
use marketforge_sdk::{execution::*, numerical::Denomination::Base};
pub use meter::measured;
use std::{hint::black_box, time::Instant};

pub const CLIENT: &str = "client000001";
pub const ORDER: &str = "order0000001";

pub fn quantity(value: &str) -> Quantity<&str> {
    Quantity { value, unit: Base }
}

pub fn terms() -> Terms<'static> {
    Terms {
        instrument: Instrument {
            account: Account {
                environment: Environment::BybitTestnet,
                id: "account1",
            },
            category: Category::Spot,
            symbol: "BTCUSDT",
            revision: 7,
        },
        mode: AccountMode::BybitUnified,
        base: "BTC",
        quote: "USDT",
        tick: Decimal::new(5, 2),
        lot: Decimal::new(1, 3),
        product: Product::Spot {
            quote_step: Decimal::new(1, 2),
        },
    }
}

pub fn prepared() -> Prepared<'static> {
    let binding = Binding::new(
        terms(),
        DecimalDecoder::new(NonNegative),
        DecimalDecoder::new(Signed),
    )
    .unwrap();
    Prepared::new(
        &binding,
        Route::Rest,
        false,
        &[Action::Bybit(BybitIntent {
            instrument: terms().instrument,
            order_link_id: Some(CLIENT),
            side: Side::Buy,
            pricing: Pricing::Market,
            quantity: quantity("1000"),
            reduce_only: false,
        })],
    )
    .unwrap()
}

pub fn classify(p: &Prepared<'_>) -> marketforge_auth::orders::Report {
    let report=p.classify(black_box(br#"{"retCode":0,"time":123,"result":{"orderLinkId":"client000001","orderId":"order0000001"}}"#),None);
    assert!(report.items[0].outcome == Outcome::Acknowledged);
    assert_eq!(report.items[0].order_id.as_deref(), Some(ORDER));
    black_box(report)
}

/// Samples exclude setup and printing. Rate includes clock reads and sample writes.
/// Returns the number of steps including warmup.
pub fn run(label: &str, occupancy: usize, mut step: impl FnMut(usize)) -> usize {
    const WARMUP: usize = 512;
    const N: usize = 8192;
    for i in 0..WARMUP {
        step(i)
    }
    let mut ns = Vec::with_capacity(N);
    let (elapsed, traffic) = measured(|| {
        let start = Instant::now();
        for i in WARMUP..N + WARMUP {
            let t = Instant::now();
            step(black_box(i));
            ns.push(t.elapsed().as_nanos());
        }
        start.elapsed()
    });
    ns.sort_unstable();
    let retained = traffic.allocated_bytes as i128 - traffic.released_bytes as i128;
    println!(
        "{}",
        serde_json::json!({"case":label,"occupancy":occupancy,"samples":N,"rate":N as f64/elapsed.as_secs_f64(),"p50":ns[N/2-1],"p99":ns[(N*99).div_ceil(100)-1],"max":ns[N-1],"heap":traffic,"retained":retained})
    );
    assert_eq!(retained, 0);
    WARMUP + N
}
