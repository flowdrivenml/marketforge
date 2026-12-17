//! Development projection of one static C04 specialization. No socket is opened.
#[path = "../../../../../engine/src/live/live_trades.rs"]
pub mod live_trades;

use super::export;
use live_trades::{Config, Profile, prepare, selection, subscription_config};
use marketforge_declarations::{Declaration, decimal, feed, fixed};
use marketforge_exchanges::{Catalog, Encoding, Market};
use marketforge_numerical::{DecimalDecoder, Domain, FixedPointDecoder};
use marketforge_sdk::subscription::Requests;
use marketforge_subscription::{Binance, Bitget, Bybit, GateIo, Okx};
use marketforge_trades::{
    Feed, Route,
    normalize::{Denomination, Field, Instrument, Native, Settings},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::Duration;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    feed: String,
    market: String,
    encoding: String,
    frame_limit: Option<usize>,
    ack_ms: u64,
    subscriptions: Vec<Subscription>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Subscription {
    symbol: String,
    revision: u64,
    native: String,
    price_scale: Option<u32>,
    quantity_scale: Option<u32>,
    signed_size: bool,
}

trait Decoder: Field {
    fn bind(scale: Option<u32>, domain: Domain) -> Result<(Declaration, Self)>;
}
impl Decoder for DecimalDecoder {
    fn bind(scale: Option<u32>, domain: Domain) -> Result<(Declaration, Self)> {
        if scale.is_some() {
            return Err("conflicting decimal and fixed specializations".into());
        }
        Ok(decimal(domain))
    }
}
impl Decoder for FixedPointDecoder {
    fn bind(scale: Option<u32>, domain: Domain) -> Result<(Declaration, Self)> {
        Ok(fixed(scale.ok_or("missing fixed scale")?, domain)?)
    }
}

fn describe<V: Profile, P: Decoder, Q: Decoder, const N: usize>(
    input: &Input,
    market: Market,
    route: Feed,
    config: Config,
) -> Result<Vec<Value>> {
    let catalog = Catalog::load().map_err(|_| "invalid exchange catalog")?;
    let mut instruments = vec![];
    let mut selections = vec![];
    let mut settings = vec![];
    for s in &input.subscriptions {
        let native = match s.native.as_str() {
            "base" => Denomination::Base,
            "quote" => Denomination::Quote,
            "contracts" => Denomination::Contracts,
            _ => return Err("unknown denomination".into()),
        };
        let (price, p) = P::bind(s.price_scale, Domain::NonNegative)?;
        let (quantity, q) = Q::bind(
            s.quantity_scale,
            if s.signed_size {
                Domain::Signed
            } else {
                Domain::NonNegative
            },
        )?;
        let symbol = s.symbol.as_str();
        let route = Route {
            symbol,
            market,
            feed: route,
        };
        let instrument = Instrument {
            symbol,
            market,
            exchange: V::EXCHANGE,
            revision: s.revision,
            native,
            contract: None,
        };
        settings.push(Settings::new(route, instrument, p, Native(q))?);
        let b = selection(route, config.encoding)?;
        let (candidate, _) = feed(
            &catalog,
            V::EXCHANGE,
            market,
            b.name,
            b.encoding,
            b.depth,
            b.interval_ms,
        )
        .map_err(|_| "unavailable feed or schema")?;
        selections
            .push(json!({"feed":candidate.configuration, "symbol":symbol, "product":b.product}));
        instruments.push(json!({
            "revision":instrument.revision, "native":s.native,
            "price":price, "quantity":quantity
        }));
    }
    let settings = settings
        .try_into()
        .map_err(|_| "wrong static subscription count")?;
    let mut bound = prepare::<V, _, _, N>(&config, &settings)?;
    let limits = subscription_config(&config);
    let mut requests = vec![];
    for i in 0..bound.plan.request_count() {
        requests.push(bound.plan.begin(i, Duration::ZERO, 0)?.to_owned());
    }
    let subscriptions = json!({
        "endpoint":bound.endpoint,"selections":selections,
        "requests_at_epoch":requests,"ack_timeout":limits.ack_timeout,
        "max_batch":limits.max_batch,"max_bytes":limits.max_bytes,
        "max_subscriptions":limits.max_subscriptions,"url":limits.url,
    });
    let wire = json!({"selections":selections,"instruments":instruments,"extension":bound.extension,
             "decoder":if config.encoding==Encoding::Json {"text"} else {"binary_selected"}});
    let timing = json!({"endpoint":bound.endpoint, "application_interval_and_timeout":V::TIMING});
    let mut rows = vec![];
    for (
        implementation,
        contract,
        requirements,
        representation,
        configuration,
        capabilities,
        constructor,
    ) in [
        (
            "marketforge-subscription",
            "subscription.requests",
            &["B04.1"][..],
            "text_requests",
            subscriptions.clone(),
            json!({"fixed_count":N}),
            "Plan::new",
        ),
        (
            "marketforge-subscription",
            "subscription.classify",
            &["B04.3"][..],
            "borrowed_sbe_records",
            subscriptions.clone(),
            json!({"template":true}),
            "Plan::classify",
        ),
        (
            "marketforge-subscription",
            "subscription.acknowledgments",
            &["B04.2"][..],
            "json_controls",
            subscriptions,
            json!({"absolute_deadlines":true}),
            "Plan::new",
        ),
        (
            "marketforge-heartbeat",
            "heartbeat",
            &["B05.1", "B05.2"][..],
            "control_activity",
            timing,
            json!({"application_probes":V::TIMING.is_some()}),
            "Profile::heartbeat",
        ),
        (
            "marketforge-trades",
            "trades.fused",
            &["C02.1", "C03.1"][..],
            "detailed_native_units",
            wire,
            json!({"borrowed":true, "atomic_frame":true}),
            "normalize::Settings::new",
        ),
    ] {
        // JSON identifies its subscription inside the typed trade projection.
        if contract == "subscription.classify" && config.encoding == Encoding::Json {
            continue;
        }
        let declaration = Declaration {
            implementation,
            contract,
            requirements,
            representation,
            configuration,
            capabilities,
            version: "1",
            revision: "1",
            constraints: &[
                "single connection owner",
                "static venue and subscription count",
            ],
        };
        rows.push(export(
            declaration,
            "live_trades",
            constructor,
            "inline",
            &json!({"config":"C04"}),
            &json!({}),
        ));
    }
    Ok(rows)
}

fn choose<V: Profile, const N: usize>(
    input: &Input,
    market: Market,
    feed: Feed,
    config: Config,
) -> Result<Vec<Value>> {
    let first = &input.subscriptions[0];
    match (first.price_scale, first.quantity_scale) {
        (None, None) => {
            describe::<V, DecimalDecoder, DecimalDecoder, N>(input, market, feed, config)
        }
        (Some(_), None) => {
            describe::<V, FixedPointDecoder, DecimalDecoder, N>(input, market, feed, config)
        }
        (None, Some(_)) => {
            describe::<V, DecimalDecoder, FixedPointDecoder, N>(input, market, feed, config)
        }
        (Some(_), Some(_)) => {
            describe::<V, FixedPointDecoder, FixedPointDecoder, N>(input, market, feed, config)
        }
    }
}

pub fn bindings() -> Result<Vec<Value>> {
    let input: Input = serde_json::from_reader(std::io::stdin().lock())?;
    let market = match input.market.as_str() {
        "spot" => Market::Spot,
        "linear" => Market::Linear,
        "inverse" => Market::Inverse,
        _ => return Err("unknown market".into()),
    };
    let encoding = match (input.feed.as_str(), input.encoding.as_str()) {
        (_, "json") => Encoding::Json,
        ("bitget" | "bitget-usdc", "sbe") => Encoding::Sbe {
            schema_id: 1,
            version: 5,
        },
        ("gate", "sbe") => Encoding::Sbe {
            schema_id: 1,
            version: 1,
        },
        _ => return Err("incompatible encoding".into()),
    };
    let config = Config {
        encoding,
        frame_limit: input.frame_limit,
        ack_timeout: Duration::from_millis(input.ack_ms),
        ..Default::default()
    };
    macro_rules! launch {
        ($venue:ty,$feed:expr) => {
            match input.subscriptions.len() {
                1 => choose::<$venue, 1>(&input, market, $feed, config),
                2 => choose::<$venue, 2>(&input, market, $feed, config),
                _ => Err("expected one or two symbols".into()),
            }
        };
    }
    match input.feed.as_str() {
        "binance-trade" => launch!(Binance, Feed::BinanceTrade),
        "binance-aggregate" => launch!(Binance, Feed::BinanceAggregate),
        "bybit" => launch!(Bybit, Feed::BybitTrade),
        "bitget"
            if market == Market::Spot
                && input.subscriptions.len() == 3
                && input.subscriptions.iter().all(|s| s.native == "base") =>
        {
            choose::<Bitget, 3>(&input, market, Feed::BitgetTrade, config)
        }
        "bitget" => launch!(Bitget, Feed::BitgetTrade),
        "bitget-usdc" => launch!(Bitget, Feed::BitgetUsdcTrade),
        "okx" => launch!(Okx, Feed::OkxTrades),
        "okx-all" => launch!(Okx, Feed::OkxAll),
        "gate" => launch!(GateIo, Feed::GateTrades),
        _ => Err("unknown feed".into()),
    }
}
