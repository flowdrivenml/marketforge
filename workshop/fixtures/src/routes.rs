//! Finite public acquisition inventory. See ROUTES.md for budgets and schema pins.
use marketforge_exchanges::{Catalog, Encoding, Error, Exchange, Market, Profile};
use marketforge_subscription::Selection;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const FORMAT: u64 = 4;

const BITGET_XML: &str = "ca3c54ec37ffa790314df48b9e9c995710a7f35a59542987d5e8c92b51a8e99f";
const GATE_XML: &str = "0d781bcc0959c200edbbb5b99f6e6909022ad8a5f9280511872f24c49ec36b06";

#[derive(Clone, Debug)]
pub struct Route {
    pub exchange: Exchange,
    pub market: Market,
    pub name: &'static str,
    pub symbol: &'static str,
    /// Stable across runs. Exact time windows live in the recorded request.
    pub variant: String,
    pub target: Target,
    /// Enforce across all attempts on the same venue, including failures.
    pub spacing: Duration,
    pub priority: u8,
}

#[derive(Clone, Debug)]
pub enum Target {
    Ws {
        /// Catalog base. Use the subscription plan's final URL for transport.
        endpoint: &'static str,
        selection: Selection<'static>,
        template: Option<u16>,
        schema_sha256: Option<&'static str>,
    },
    Get {
        url: String,
    },
    Excluded {
        reason: &'static str,
        binary: bool,
    },
}

fn instrument(exchange: Exchange, market: Market, format: u64) -> &'static str {
    match (exchange, market) {
        (Exchange::Okx, Market::Spot) => "BTC-USDT",
        (Exchange::Okx, Market::Linear) => "BTC-USDT-SWAP",
        (Exchange::Okx, Market::Inverse) => "BTC-USD-SWAP",
        (Exchange::GateIo, Market::Inverse) => "BTC_USD",
        (Exchange::GateIo, _) => "BTC_USDT",
        (Exchange::Binance, Market::Inverse) => "BTCUSD_PERP",
        (Exchange::Bitget, Market::Inverse) if format >= 3 => "BTCUSD_CM",
        (_, Market::Inverse) => "BTCUSD",
        _ => "BTCUSDT",
    }
}

fn subscription_symbol(profile: &Profile, name: &str, symbol: &'static str) -> &'static str {
    match (profile.exchange, name) {
        (Exchange::Okx, "liquidation-orders") => "SWAP",
        (Exchange::Okx, "index-tickers") if profile.market == Market::Inverse => "BTC-USD",
        (Exchange::Okx, "index-tickers") => "BTC-USDT",
        (Exchange::Bitget, "liquidation") => "*",
        _ => symbol,
    }
}

fn route(profile: &Profile, mut symbol: &'static str, name: &'static str, target: Target) -> Route {
    let (exchange, market) = (profile.exchange, profile.market);

    let (key, priority) = match &target {
        Target::Ws { selection, .. } => {
            symbol = selection.symbol;
            let encoding = match selection.encoding {
                Encoding::Json => "json".to_owned(),
                Encoding::Sbe { schema_id, version } => format!("sbe-{schema_id}-{version}"),
            };
            let priority = match (name, selection.encoding) {
                ("trades" | "publicTrade", Encoding::Sbe { .. }) => 0,
                ("trade" | "aggTrade" | "publicTrade" | "trades" | "trades-all", _) => 1,
                (_, Encoding::Sbe { .. }) => 3,
                (_, Encoding::Json)
                    if matches!(exchange, Exchange::Bitget)
                        && matches!(name, "books1" | "books50") =>
                {
                    4
                }
                (_, Encoding::Json)
                    if exchange == Exchange::GateIo
                        && market == Market::Linear
                        && !matches!(name, "public_liquidates" | "contract_stats") =>
                {
                    4
                }
                _ => 6,
            };
            // Catalog validation prohibits zero depths and intervals.
            (
                format!(
                    "ws-{encoding}-d{}-ms{}",
                    selection.depth.unwrap_or(0),
                    selection.interval_ms.unwrap_or(0)
                ),
                priority,
            )
        }
        Target::Get { .. } => {
            let priority = match name {
                "trades" | "recent-trade" | "fills" | "history-trades" | "fills-history"
                | "historicalTrades" | "aggTrades" => 2,
                _ => 5,
            };
            ("get".into(), priority)
        }
        Target::Excluded { binary, .. } => {
            (if *binary { "excluded-sbe" } else { "excluded" }.into(), 7)
        }
    };
    Route {
        exchange,
        market,
        name,
        symbol,
        variant: format!("{exchange:?}-{market:?}-{name}-{key}"),
        target,
        spacing: Duration::from_millis(1100),
        priority,
    }
}

/// Generate only reviewed public routes. Time-sensitive queries share one UTC anchor.
pub fn routes(catalog: &Catalog) -> Result<Vec<Route>, Error> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Error::InvalidRest)?;
    inventory(catalog, now.as_secs(), FORMAT)
}

/// Keep the initial inventory reproducible. Later runs also sample the
/// complete coin-futures directory to detect stale instrument assumptions.
pub fn inventory(catalog: &Catalog, unix_seconds: u64, format: u64) -> Result<Vec<Route>, Error> {
    let mut routes = routes_at(catalog, unix_seconds, format)?;
    if format >= 2 {
        let p = catalog.profile(Exchange::Bitget, Market::Inverse)?;
        let metadata = catalog.rest(p.exchange, p.market, "instruments")?;
        let url = format!("{}{}?category=COIN-FUTURES", metadata.base, metadata.path);
        routes.push(route(p, "*", "instruments-all", Target::Get { url }));
    }
    if format >= 4 {
        for p in catalog.profiles() {
            let symbol = instrument(p.exchange, p.market, format);
            let path = match p.exchange {
                Exchange::Binance => {
                    let prefix = match p.market {
                        Market::Spot => "api/v3",
                        Market::Linear => "fapi/v1",
                        Market::Inverse => "dapi/v1",
                    };
                    format!("/{prefix}/ticker/24hr?symbol={symbol}")
                }
                Exchange::Bybit => format!(
                    "/v5/market/tickers?category={}&symbol={symbol}",
                    p.native_market
                ),
                Exchange::Bitget => {
                    let category = match p.market {
                        Market::Spot => "SPOT",
                        Market::Linear => "USDT-FUTURES",
                        Market::Inverse => "COIN-FUTURES",
                    };
                    format!("/api/v3/market/tickers?category={category}&symbol={symbol}")
                }
                Exchange::Okx => format!("/api/v5/market/ticker?instId={symbol}"),
                Exchange::GateIo => match p.market {
                    Market::Spot => format!("/api/v4/spot/tickers?currency_pair={symbol}"),
                    Market::Linear => format!("/api/v4/futures/usdt/tickers?contract={symbol}"),
                    Market::Inverse => format!("/api/v4/futures/btc/tickers?contract={symbol}"),
                },
            };
            let url = format!("{}{path}", p.rest_base);
            routes.push(route(p, symbol, "ticker-rest", Target::Get { url }));
        }
    }
    Ok(routes)
}

/// Use the last complete UTC minute for bounded historical trades where supported.
pub fn routes_at(catalog: &Catalog, unix_seconds: u64, format: u64) -> Result<Vec<Route>, Error> {
    let end = unix_seconds - unix_seconds % 60;
    let start = end.checked_sub(60).ok_or(Error::InvalidRest)?;
    let end_ms = end.checked_mul(1000).ok_or(Error::InvalidRest)?;
    let range = format!("startTime={}&endTime={}", start * 1000, end_ms - 1);
    let mut result = Vec::new();
    for p in catalog.profiles() {
        let symbol = instrument(p.exchange, p.market, format);
        for f in &p.feeds {
            let ep = p
                .endpoints
                .iter()
                .find(|e| e.id == f.endpoint_id)
                .ok_or(Error::MissingEndpoint)?;
            let schema_sha256 = match (p.exchange, p.market, ep.data) {
                (_, _, Encoding::Json) => None,
                (
                    Exchange::Bitget,
                    _,
                    Encoding::Sbe {
                        schema_id: 1,
                        version: 5,
                    },
                ) => Some(BITGET_XML),
                (
                    Exchange::GateIo,
                    Market::Linear,
                    Encoding::Sbe {
                        schema_id: 1,
                        version: 1,
                    },
                ) => Some(GATE_XML),
                _ => return Err(Error::InvalidVariant),
            };
            let selection = Selection {
                name: f.name,
                symbol: subscription_symbol(p, f.name, symbol),
                depth: f.depth,
                interval_ms: f.interval_ms,
                encoding: ep.data,
                product: None,
            };
            result.push(route(
                p,
                symbol,
                f.name,
                Target::Ws {
                    endpoint: ep.url,
                    selection,
                    template: f.template_id,
                    schema_sha256,
                },
            ));
        }
        for g in &p.gaps {
            result.push(route(
                p,
                symbol,
                g.name,
                Target::Excluded {
                    reason: g.reason,
                    binary: g.binary,
                },
            ));
        }

        let spot = p.market == Market::Spot;
        let category = match p.market {
            Market::Spot => "SPOT",
            Market::Linear => "USDT-FUTURES",
            Market::Inverse => "COIN-FUTURES",
        };
        let gate_key = if spot { "currency_pair" } else { "contract" };
        let mut get = |name, path: &str, params: String| {
            let url = format!("{}{path}{params}", p.rest_base);
            result.push(route(p, symbol, name, Target::Get { url }));
        };
        for r in &p.rest {
            let params = match (p.exchange, r.name) {
                (_, "status") => continue,
                (Exchange::Binance, "trades") => format!("?symbol={symbol}&limit=20"),
                (Exchange::Binance, "aggTrades") => format!("?symbol={symbol}&limit=20&{range}"),
                (Exchange::Binance, "depth") => format!("?symbol={symbol}&limit=50"),
                (Exchange::Binance, "rpiDepth") => format!("?symbol={symbol}&limit=1000"),
                (Exchange::Binance, "exchangeInfo") if spot => format!("?symbol={symbol}"),
                (Exchange::Binance, "exchangeInfo") => String::new(),
                (Exchange::Bybit, name) => {
                    let suffix = match name {
                        "recent-trade" => "&limit=20",
                        "orderbook" => "&limit=50",
                        "full_orderbook" | "instruments-info" => "",
                        _ => return Err(Error::InvalidRest),
                    };
                    format!("?category={}&symbol={symbol}{suffix}", p.native_market)
                }
                (Exchange::Bitget, name) => {
                    let suffix = match name {
                        "fills" => "&limit=20",
                        "orderbook" | "rpi-orderbook" => "&limit=50",
                        "instruments" => "",
                        _ => return Err(Error::InvalidRest),
                    };
                    format!("?category={category}&symbol={symbol}{suffix}")
                }
                (Exchange::Okx, "trades") => format!("?instId={symbol}&limit=20"),
                (Exchange::Okx, "history-trades") => {
                    format!("?instId={symbol}&limit=20&type=2&after={end_ms}")
                }
                (Exchange::Okx, "books" | "books-full" | "books-rpi") => {
                    format!("?instId={symbol}&sz=50")
                }
                (Exchange::Okx, "instruments") => format!(
                    "?instType={}&instId={symbol}",
                    if spot { "SPOT" } else { "SWAP" }
                ),
                (Exchange::GateIo, "order_book") => {
                    format!("?{gate_key}={symbol}&limit=20&with_id=true&interval=0")
                }
                (Exchange::GateIo, "trades") => {
                    get(
                        "history-trades",
                        r.path,
                        format!("?{gate_key}={symbol}&limit=20&from={start}&to={}", end - 1),
                    );
                    format!("?{gate_key}={symbol}&limit=20")
                }
                (Exchange::GateIo, "currency_pairs" | "contracts") => format!("/{symbol}"),
                _ => return Err(Error::InvalidRest),
            };
            get(r.name, r.path, params);
        }
        match p.exchange {
            Exchange::Binance if spot => get(
                "historicalTrades",
                "/api/v3/historicalTrades",
                format!("?symbol={symbol}&fromId=1&limit=20"),
            ),
            Exchange::Bitget if spot => get(
                "fills-history",
                "/api/v2/spot/market/fills-history",
                format!("?symbol={symbol}&limit=20&{range}"),
            ),
            Exchange::Bitget => get(
                "fills-history",
                "/api/v2/mix/market/fills-history",
                format!("?symbol={symbol}&productType={category}&limit=20&{range}"),
            ),
            _ => {}
        }
        for r in p.rest.iter().filter(|r| r.name == "status") {
            result.push(route(
                p,
                symbol,
                r.name,
                Target::Excluded {
                    reason: "System status outside market data scope",
                    binary: false,
                },
            ));
        }
    }
    result.sort_by_key(|r| r.priority);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use marketforge_subscription::{Binance, Bitget, Bybit, Config, GateIo, Okx, Plan, Venue};
    use std::collections::HashSet;

    fn check_plan<V: Venue>(
        catalog: &Catalog,
        market: Market,
        selection: Selection<'_>,
        base: &str,
    ) {
        let plan = Plan::<V, 1>::new(catalog, market, [selection], Config::default()).unwrap();
        assert_eq!(plan.request_count(), 1);
        assert!(plan.endpoint().starts_with(base));
    }

    #[test]
    fn each_candidate_is_plannable_and_gaps_are_inert() {
        let catalog = Catalog::load().unwrap();
        let routes = routes_at(&catalog, 120, FORMAT).unwrap();
        let mut variants = HashSet::new();
        let mut binary_trades = HashSet::new();
        let mut ws = 0;
        for r in &routes {
            assert!(variants.insert(&r.variant), "duplicate {}", r.variant);
            assert!(r.spacing > Duration::from_secs(1));
            match &r.target {
                Target::Ws {
                    selection,
                    endpoint,
                    template,
                    schema_sha256,
                } => {
                    ws += 1;
                    match r.exchange {
                        Exchange::Binance => {
                            check_plan::<Binance>(&catalog, r.market, *selection, endpoint)
                        }
                        Exchange::Bybit => {
                            check_plan::<Bybit>(&catalog, r.market, *selection, endpoint)
                        }
                        Exchange::Bitget => {
                            check_plan::<Bitget>(&catalog, r.market, *selection, endpoint)
                        }
                        Exchange::Okx => {
                            check_plan::<Okx>(&catalog, r.market, *selection, endpoint)
                        }
                        Exchange::GateIo => {
                            check_plan::<GateIo>(&catalog, r.market, *selection, endpoint)
                        }
                    }
                    if let Encoding::Sbe { .. } = selection.encoding {
                        let hash = schema_sha256.unwrap();
                        assert!(hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()));
                        let equivalent = routes.iter().any(|other| {
                            let Target::Ws {
                                selection: json, ..
                            } = other.target
                            else {
                                return false;
                            };
                            other.exchange == r.exchange
                                && other.market == r.market
                                && other.symbol == r.symbol
                                && other.name == r.name
                                && json.encoding == Encoding::Json
                                && json.depth == selection.depth
                        });
                        assert!(equivalent, "missing JSON counterpart for {}", r.variant);
                        if r.priority == 0 {
                            assert!(matches!(
                                (r.exchange, template),
                                (Exchange::Bitget, Some(1003)) | (Exchange::GateIo, Some(2))
                            ));
                            binary_trades.insert((r.exchange, r.market));
                        }
                    } else {
                        assert!(schema_sha256.is_none() && template.is_none());
                    }
                }
                Target::Get { url } => {
                    assert!(url.starts_with("https://"));
                    assert!(!url.contains("status"));
                }
                Target::Excluded { reason, .. } => assert!(!reason.is_empty()),
            }
        }
        assert_eq!(
            ws,
            catalog
                .profiles()
                .iter()
                .map(|p| p.feeds.len())
                .sum::<usize>()
        );
        assert_eq!(
            binary_trades,
            HashSet::from([
                (Exchange::Bitget, Market::Spot),
                (Exchange::Bitget, Market::Linear),
                (Exchange::Bitget, Market::Inverse),
                (Exchange::GateIo, Market::Linear)
            ])
        );
        assert!(
            routes
                .windows(2)
                .all(|pair| pair[0].priority <= pair[1].priority)
        );
        for p in catalog.profiles() {
            let matches = |r: &&Route| r.exchange == p.exchange && r.market == p.market;
            assert!(routes.iter().filter(matches).any(|r| r.priority == 1));
            assert!(routes.iter().filter(matches).any(|r| r.priority == 2));
            for definition in &p.rest {
                let found = routes.iter().filter(matches).any(|r| {
                    r.name == definition.name
                        && matches!(r.target, Target::Get { .. }) == (r.name != "status")
                });
                assert!(found, "missing REST definition {}", definition.name);
            }
            for gap in &p.gaps {
                assert!(routes.iter().filter(matches).any(|r| r.name == gap.name
                    && matches!(r.target, Target::Excluded { binary, .. } if binary == gap.binary)));
            }
        }
    }

    #[test]
    fn ticker_inventory_preserves_prior_ordinals() {
        let catalog = Catalog::load().unwrap();
        let old = inventory(&catalog, 120, 3).unwrap();
        let current = inventory(&catalog, 120, 4).unwrap();
        assert_eq!(current.len(), old.len() + 15);
        for (before, after) in old.iter().zip(&current) {
            assert_eq!(before.variant, after.variant);
        }
        let mut urls = HashSet::new();
        for r in &current[old.len()..] {
            let Target::Get { url } = &r.target else {
                panic!()
            };
            assert_eq!(r.name, "ticker-rest");
            assert!(
                url.starts_with("https://") && url.contains("/ticker") && url.ends_with(r.symbol)
            );
            assert!(urls.insert(url));
        }
    }

    #[test]
    fn historical_routes_use_venue_units_and_public_apis() {
        let catalog = Catalog::load().unwrap();
        for bad in [59, u64::MAX] {
            assert_eq!(
                routes_at(&catalog, bad, FORMAT).unwrap_err(),
                Error::InvalidRest
            );
        }
        let routes = routes_at(&catalog, 179, FORMAT).unwrap();
        let urls: Vec<_> = routes
            .iter()
            .filter_map(|r| match &r.target {
                Target::Get { url } => Some(url.as_str()),
                _ => None,
            })
            .collect();
        for expected in [
            "https://api.gateio.ws/api/v4/futures/btc/trades?contract=BTC_USD&limit=20&from=60&to=119",
            "https://api.gateio.ws/api/v4/spot/trades?currency_pair=BTC_USDT&limit=20",
            "https://api.bitget.com/api/v2/mix/market/fills-history?symbol=BTCUSD_CM&productType=COIN-FUTURES&limit=20&startTime=60000&endTime=119999",
            "https://api.bitget.com/api/v2/spot/market/fills-history?symbol=BTCUSDT&limit=20&startTime=60000&endTime=119999",
            "https://openapi.okx.com/api/v5/market/history-trades?instId=BTC-USDT-SWAP&limit=20&type=2&after=120000",
            "https://dapi.binance.com/dapi/v1/aggTrades?symbol=BTCUSD_PERP&limit=20&startTime=60000&endTime=119999",
            "https://api.binance.com/api/v3/historicalTrades?symbol=BTCUSDT&fromId=1&limit=20",
            "https://api.bybit.com/v5/market/recent-trade?category=linear&symbol=BTCUSDT&limit=20",
        ] {
            assert!(urls.contains(&expected), "{expected}");
        }
        assert_eq!(
            urls.iter()
                .filter(|url| url.contains("historicalTrades"))
                .count(),
            1
        );
    }
}
