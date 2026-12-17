//! D13 development-only adapter. Validate the same catalog, subscription,
//! units, continuity and acquisition pair as the live session, without I/O.
use super::export;
use marketforge_declarations::{Declaration, feed};
use marketforge_depth_decoding::{
    Catalog, Contract, Decoder, Encoding, Exchange, Instrument, Market, Selection,
};
use marketforge_integrity::{Binding, Policy};
use marketforge_numerical::Decimal;
use marketforge_recovery::Recovery;
use marketforge_sdk::numerical::Denomination;
use marketforge_sdk::subscription::Requests;
use marketforge_subscription::{Binance, Bitget, Bybit, GateIo, Okx, Plan, Venue};
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::Duration;

#[derive(Deserialize)]
struct Units {
    scale: u32,
    tick: Option<i64>,
}

impl Units {
    fn quantum(&self) -> Result<Decimal> {
        Ok(Decimal::try_new(self.tick.unwrap_or(1), self.scale)?)
    }
}

#[derive(Deserialize)]
struct Input {
    venue: String,
    market: String,
    feed: String,
    symbol: String,
    revision: u64,
    depth: Option<u16>,
    interval_ms: Option<u32>,
    encoding: String,
    ack_ms: u64,
    native: String,
    storage: String,
    analytics: String,
    price: Units,
    quantity: Units,
    contract: Option<Units>,
    quote_scale: Option<u32>,
    snapshot: Option<u16>,
    weight: u16,
    v2_publication_cap: Option<usize>,
}
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn describe<V: Venue>(input: &Input, mut configuration: Value) -> Result<Value> {
    let market = match input.market.as_str() {
        "spot" => Market::Spot,
        "linear" => Market::Linear,
        "inverse" => Market::Inverse,
        _ => return Err("unknown market".into()),
    };
    let encoding = match (input.encoding.as_str(), V::EXCHANGE) {
        ("json", _) => Encoding::Json,
        ("sbe", Exchange::Bitget) => Encoding::Sbe {
            schema_id: 1,
            version: 5,
        },
        ("sbe", Exchange::GateIo) => Encoding::Sbe {
            schema_id: 1,
            version: 1,
        },
        _ => return Err("unsupported encoding".into()),
    };
    let catalog = Catalog::load().map_err(|_| "invalid catalog")?;
    let selection = Selection {
        name: &input.feed,
        symbol: &input.symbol,
        encoding,
        depth: input.depth,
        interval_ms: input.interval_ms,
        product: (input.venue == "bitget-usdc").then_some("usdc-futures"),
    };
    let route = Decoder::websocket(&catalog, V::EXCHANGE, market, selection)?.route();
    let mut plan = Plan::<V, 1>::new(
        &catalog,
        market,
        [selection],
        marketforge_subscription::Config {
            ack_timeout: Duration::from_millis(input.ack_ms),
            ..Default::default()
        },
    )?;
    configuration["request_at_epoch"] = json!(plan.begin(0, Duration::ZERO, 0)?);
    let native = route.native_unit();
    if input.native != format!("{native:?}").to_lowercase() {
        return Err("wrong native units".into());
    }
    let policy = Policy::select(route).map_err(|_| "incompatible integrity policy")?;
    if (policy == Policy::Observation) != (input.storage == "none") {
        return Err("storage incompatible with integrity policy".into());
    }
    let mut instrument = Instrument {
        route,
        revision: input.revision,
        native,
        contract: None,
    };
    if let Some(scale) = input.quote_scale {
        if let Some(amount) = &input.contract {
            instrument.contract = Some(Contract {
                amount: amount.quantum()?,
                unit: match market {
                    Market::Linear => Denomination::Base,
                    Market::Inverse => Denomination::Quote,
                    Market::Spot => return Err("spot contract valuation".into()),
                },
            });
        }
        // Use the runtime valuation arithmetic before admitting a build. Level-dependent
        // overflows and inexact totals remain publication-time failures.
        let context = Binding {
            instrument,
            price: input.price.quantum()?,
            quantity: input.quantity.quantum()?,
            denomination: native,
        };
        marketforge_book_analytics::Binding::new(context, 0, scale)
            .map_err(|_| "incompatible analytics valuation")?;
    }
    if let Some(depth) = input.snapshot {
        let weight = Recovery::required_weight(&catalog, instrument, depth)?;
        if input.weight < weight {
            return Err("insufficient snapshot budget".into());
        }
        configuration["request_weight"] = json!(weight);
    } else if matches!(
        policy,
        Policy::SpotRange | Policy::FuturesRange | Policy::BybitFull
    ) {
        return Err("required snapshot missing".into());
    }
    let (d, _) = feed(
        &catalog,
        V::EXCHANGE,
        market,
        route.name,
        encoding,
        route.depth,
        route.interval_ms,
    )
    .map_err(|_| "missing feed")?;
    configuration["catalog"] = d.configuration;
    configuration["policy"] = json!(format!("{policy:?}"));
    configuration["product"] = json!(route.product);
    let v2 = input.v2_publication_cap.is_some();
    if let Some(cap) = input.v2_publication_cap {
        if cap == 0
            || input.venue != "okx"
            || input.market != "spot"
            || input.encoding != "json"
            || !matches!(input.feed.as_str(), "books" | "books-rpi")
            || input.depth != Some(400)
            || input.interval_ms != Some(100)
            || input.storage == "none"
            || input.snapshot.is_some()
            || input.native != "base"
        {
            return Err("unsupported v2 reconstructed depth owner".into());
        }
        configuration["reconnects"] = json!(usize::from(input.feed == "books"));
        configuration["backoff_ms"] = json!(1);
        configuration["retryable_causes"] = json!([
            "Transport",
            "Heartbeat",
            "Integrity::Gap",
            "Integrity::Reset",
            "Integrity::MissingImage",
            "Integrity::Checksum"
        ]);
    }
    let declaration = Declaration {
        implementation: "marketforge-live.depth",
        version: if v2 { "2" } else { "1" },
        contract: "depth.session",
        revision: if v2 { "2" } else { "1" },
        requirements: &["D13.1"],
        representation: "exact_i64",
        configuration,
        constraints: if v2 {
            &[
                "bounded native reconnect v2",
                "current checksum policy",
                "native quantities",
            ]
        } else {
            &[
                "one loopback generation",
                "current checksum policy",
                "native quantities",
            ]
        },
        capabilities: json!({"reconstruction":policy!=Policy::Observation,"analytics":input.analytics,
        "text_controls":true,"snapshot":input.snapshot.is_some()}),
    };
    Ok(export(
        declaration,
        "live_depth",
        if policy == Policy::Observation {
            "observe"
        } else {
            "run"
        },
        "inline",
        &json!({"config":"D13"}),
        &json!({}),
    ))
}

pub fn binding() -> Result<Value> {
    let value: Value = serde_json::from_reader(std::io::stdin().lock())?;
    let input: Input = serde_json::from_value(value.clone())?;
    match input.venue.as_str() {
        "bitget" | "bitget-usdc" => describe::<Bitget>(&input, value),
        "gate" => describe::<GateIo>(&input, value),
        "okx" => describe::<Okx>(&input, value),
        "binance" => describe::<Binance>(&input, value),
        "bybit" => describe::<Bybit>(&input, value),
        _ => Err("unknown venue".into()),
    }
}
