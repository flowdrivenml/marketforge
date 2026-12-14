use super::*;
use marketforge_exchanges::{Catalog, Exchange};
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
