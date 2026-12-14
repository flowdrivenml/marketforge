use super::*;
use marketforge_exchanges::{Catalog, Exchange, Market, Profile};
use marketforge_http::{Cause, Client, Config, Request};
use marketforge_sdk::http::HttpTransport;
use serde_json::json;
use tokio::time::timeout_at;

// The caller supplies vetted public parameters. No credentials, alternate
// authorities or redirects are accepted by the capture layer.
fn public_url(url: &str) -> bool {
    let (base, query) = url.split_once('?').unwrap_or((url, ""));
    if !query.is_empty()
        && !query.split('&').all(|kv| {
            let Some((key, value)) = kv.split_once('=') else {
                return false;
            };
            matches!(
                key,
                "symbol"
                    | "category"
                    | "limit"
                    | "startTime"
                    | "endTime"
                    | "fromId"
                    | "instType"
                    | "instId"
                    | "sz"
                    | "after"
                    | "before"
                    | "type"
                    | "contract"
                    | "currency_pair"
                    | "from"
                    | "to"
                    | "with_id"
                    | "interval"
                    | "productType"
            ) && !value.is_empty()
                && value
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
        })
    {
        return false;
    }
    if base == "https://api.binance.com/api/v3/historicalTrades" {
        return true;
    }
    // B02 enforces literal loopback for all cleartext HTTP.
    if base.starts_with("http://127.0.0.1:") || base.starts_with("http://[::1]:") {
        return !base.contains('@');
    }
    Catalog::load().is_ok_and(|catalog| {
        catalog.profiles().iter().any(|p| {
            let symbol = instrument(p.exchange, p.market, 5);
            if ticker_url(p, symbol) == url
                || derivative_sample(p, symbol).is_some_and(|(_, target)| target == url)
            {
                return true;
            }
            let Some(path) = base.strip_prefix(p.rest_base) else {
                return false;
            };
            p.rest.iter().any(|r| {
                r.name != "status" && r.path == path
                    || p.exchange == Exchange::GateIo
                        && path.strip_prefix(r.path).is_some_and(|s| {
                            matches!(s, "/BTC_USDT" | "/BTC_USD")
                                && (r.path.ends_with("/contracts")
                                    || r.path.ends_with("/currency_pairs"))
                        })
            }) || p.exchange == Exchange::Bitget
                && matches!(
                    path,
                    "/api/v2/spot/market/fills-history" | "/api/v2/mix/market/fills-history"
                )
        })
    })
}

/// Record one public GET, retaining the unmodified body regardless of status.
pub async fn get(capture: Capture, url: &str) -> Result<Manifest, Error> {
    if !public_url(url) {
        return Err(Error::Configuration);
    }
    let request = Request::get(url)
        .body(Vec::new())
        .map_err(|_| Error::Configuration)?;
    let mut journal = Journal::open(capture, url)?;
    let mut client = Client::new(Config {
        reuse_for: None,
        max_response_bytes: journal.remaining,
        ..Default::default()
    })
    .map_err(|_| Error::Configuration)?;
    let i = journal.record("out", "get", &[])?;
    let mut ready = None;
    let mut partial = false;
    let response = timeout_at(
        journal.end,
        client.execute_observed_status(
            request,
            || ready = Some((unix_time(), journal.start.elapsed())),
            |s| journal.manifest.status = Some(s),
            || partial = true,
        ),
    )
    .await;
    journal.manifest.connected = ready.is_some();
    let record = &mut journal.manifest.records[i];
    if let Some((utc, elapsed)) = ready {
        record.utc_ns = nanos(utc?)?;
        record.elapsed_ns = nanos(elapsed)?;
    }
    let response = match response {
        Ok(Ok(response)) => response,
        failure => {
            let transmission = match client.failed_transmission() {
                Some(marketforge_sdk::Transmission::NotSent) => "not_sent",
                _ => "uncertain",
            };
            record.annotation = json!({"transmission":transmission});
            let (cause, capacity) = match failure {
                Ok(Err(f)) => (f.cause.to_string(), matches!(f.cause, Cause::Capacity)),
                _ => ("deadline".into(), false),
            };
            let state = if partial || capacity || journal.manifest.status.is_some() {
                "truncated"
            } else {
                "unavailable"
            };
            return journal.finish(format!("{state}: {cause}"));
        }
    };
    record.annotation = json!({"transmission":"response"});
    let n = journal.record("in", "body", response.body())?;
    let status = response.status().as_u16();
    journal.manifest.status = Some(status);
    let headers: Vec<_> = response
        .headers()
        .iter()
        .filter_map(|(name, value)| {
            let key = name.as_str();
            (matches!(
                key,
                "date"
                    | "retry-after"
                    | "content-encoding"
                    | "content-type"
                    | "content-length"
                    | "etag"
                    | "last-modified"
            ) || key.starts_with("x-mbx-used-weight")
                || key.starts_with("x-bapi-limit")
                || key.starts_with("x-ratelimit"))
            .then(|| (key, value.as_bytes()))
        })
        .collect();
    journal.manifest.records[n].annotation = json!({"status":status,"headers":headers});
    journal.finish("response")
}

/// Single-instrument public ticker for the selected catalog profile.
pub fn ticker_url(p: &Profile, symbol: &str) -> String {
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
    format!("{}{path}", p.rest_base)
}

/// BTC sample instrument for the inventory version.
pub fn instrument(exchange: Exchange, market: Market, format: u64) -> &'static str {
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

#[test]
fn public_ticker_only() {
    for p in Catalog::load().unwrap().profiles() {
        let url = ticker_url(p, instrument(p.exchange, p.market, 4));
        assert!(public_url(&url));
        assert!(!public_url(&format!("{url}&limit=1000")));
    }
}

/// Supplemental public samples for fields missing from the quoted ticker.
pub fn derivative_sample(p: &Profile, symbol: &str) -> Option<(&'static str, String)> {
    let base = p.rest_base;
    let inverse = match p.market {
        Market::Spot => return None,
        Market::Linear => false,
        Market::Inverse => true,
    };
    match p.exchange {
        Exchange::Binance => {
            let prefix = if inverse { "dapi" } else { "fapi" };
            Some((
                "interest-rest",
                format!("{base}/{prefix}/v1/openInterest?symbol={symbol}"),
            ))
        }
        Exchange::GateIo => {
            let settlement = if inverse { "btc" } else { "usdt" };
            Some((
                "liquidations-rest",
                format!("{base}/api/v4/futures/{settlement}/liq_orders?contract={symbol}&limit=10"),
            ))
        }
        _ => None,
    }
}

#[test]
fn derivative_gets_are_bounded() {
    let mut count = 0;
    for p in Catalog::load().unwrap().profiles() {
        if let Some((_, url)) = derivative_sample(p, instrument(p.exchange, p.market, 5)) {
            count += 1;
            assert!(public_url(&url));
            assert!(!public_url(&format!("{url}&limit=1000")));
        }
    }
    assert_eq!(count, 4);
}
