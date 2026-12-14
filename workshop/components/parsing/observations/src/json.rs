use super::*;
use serde::de::{Deserializer, MapAccess, Visitor};
use serde_json::{from_str, value::RawValue};
use std::collections::BTreeMap;
mod fields;
type Raw<'a> = &'a RawValue;

// Borrow only the top level, including exact scalar tokens. Unselected
// nested content remains a raw slice. Reject ambiguous duplicate keys.
#[derive(Default)]
struct Object<'a>(BTreeMap<&'a str, Raw<'a>>);
struct Members;
impl<'a> Visitor<'a> for Members {
    type Value = Object<'a>;
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("object with distinct keys")
    }
    fn visit_map<M: MapAccess<'a>>(self, mut map: M) -> std::result::Result<Self::Value, M::Error> {
        let mut out = Object::default();
        while let Some((key, value)) = map.next_entry()? {
            if out.0.insert(key, value).is_some() {
                return Err(serde::de::Error::custom("duplicate key"));
            }
        }
        Ok(out)
    }
}
impl<'a> Object<'a> {
    fn parse(raw: Raw<'a>) -> Result<Self> {
        Ok(serde_json::Deserializer::from_str(raw.get()).deserialize_map(Members)?)
    }
    fn raw(&self, key: &str) -> Result<Raw<'a>> {
        self.0.get(key).copied().ok_or(Error::Message)
    }
    fn text(&self, key: &str) -> Result<&'a str> {
        Ok(from_str(self.raw(key)?.get())?)
    }
    fn optional(&self, key: &str) -> Result<Option<&'a str>> {
        self.0
            .get(key)
            .map(|v| from_str(v.get()))
            .transpose()
            .map_err(Into::into)
    }
    fn uint(&self, key: &str) -> Result<Option<u64>> {
        match self.0.get(key).map(|v| v.get()) {
            None | Some("null" | "\"\"") => Ok(None),
            Some(raw) => {
                let s = token(raw)?;
                check(s.bytes().all(|c| c.is_ascii_digit()))?;
                Ok(Some(s.parse().map_err(|_| Error::Message)?))
            }
        }
    }
    fn required(&self, key: &str) -> Result<u64> {
        self.uint(key)?.ok_or(Error::Message)
    }
    fn scale(&self, key: &str, factor: u64) -> Result<Option<u64>> {
        self.uint(key)?
            .map(|v| v.checked_mul(factor).ok_or(Error::Message))
            .transpose()
    }
}
fn token(v: &str) -> Result<&str> {
    if v.starts_with('"') {
        Ok(from_str(v)?)
    } else {
        Ok(v)
    }
}
fn entries(raw: Raw<'_>) -> Result<Vec<Raw<'_>>> {
    if raw.get().starts_with('[') {
        let values: Vec<_> = from_str(raw.get())?;
        check(!values.is_empty())?;
        Ok(values)
    } else {
        Ok(vec![raw])
    }
}
fn product(market: Market) -> &'static str {
    match market {
        Market::Spot => "spot",
        Market::Linear => "usdt-futures",
        Market::Inverse => "coin-futures",
    }
}

#[derive(Default)]
struct Header<'a> {
    sent: Option<u64>,
    sent_us: Option<u64>,
    engine: Option<u64>,
    symbol: Option<&'a str>,
    patch: bool,
    sequence: Option<u64>,
}
fn binance_markers(r: Route<'_>, body: &Object<'_>) -> Result<()> {
    check(
        body.optional("ps")?
            .is_none_or(|ps| r.symbol.split('_').next() == Some(ps))
            && body
                .optional("pair")?
                .is_none_or(|ps| r.symbol.split('_').next() == Some(ps))
            && body.uint("st")?.is_none_or(|st| {
                matches!((r.market, st), (Market::Linear, 1) | (Market::Inverse, 2))
            }),
    )
}

fn envelope<'a>(r: Route<'a>, raw: Raw<'a>) -> Result<(Header<'a>, Raw<'a>)> {
    use Exchange::*;
    let mut h = Header::default();
    if r.rest {
        if !matches!(
            (r.exchange, r.name),
            (_, "ticker-rest") | (Binance, "interest-rest") | (GateIo, "liquidations-rest")
        ) {
            return Err(Error::Route);
        }
        if matches!(r.exchange, Binance | GateIo) {
            return Ok((h, raw));
        }
        let body = Object::parse(raw)?;
        let rows = match r.exchange {
            Bybit => {
                check(body.required("retCode")? == 0)?;
                h.sent = body.uint("time")?;
                let result = Object::parse(body.raw("result")?)?;
                check(
                    result.text("category")?
                        == match r.market {
                            Market::Spot => "spot",
                            Market::Linear => "linear",
                            Market::Inverse => "inverse",
                        },
                )?;
                result.raw("list")?
            }
            Bitget => {
                check(body.text("code")? == "00000")?;
                h.sent = body.uint("requestTime")?;
                body.raw("data")?
            }
            Okx => {
                check(body.text("code")? == "0")?;
                body.raw("data")?
            }
            _ => return Err(Error::Route),
        };
        return Ok((h, rows));
    }
    if r.name.ends_with("-rest") {
        return Err(Error::Route);
    }
    let mut body = Object::parse(raw)?;
    check(!body.0.contains_key("error") && !body.0.contains_key("op"))?;
    let rows = match r.exchange {
        Binance => {
            let mut payload = raw;
            if let Some(stream) = body.optional("stream")? {
                binance_markers(r, &body)?;
                let (symbol, topic) = stream.split_once('@').ok_or(Error::Route)?;
                check(
                    symbol.eq_ignore_ascii_case(r.symbol)
                        && (topic == r.name || (r.name == "markPrice" && topic == "markPrice@1s")),
                )?;
                payload = body.raw("data")?;
                body = Object::parse(payload)?;
            }
            let expected = match r.name {
                "ticker" => Some("24hrTicker"),
                "miniTicker" => Some("24hrMiniTicker"),
                "markPrice" => Some("markPriceUpdate"),
                "bookTicker" if r.market == Market::Spot => None,
                "bookTicker" => Some("bookTicker"),
                "forceOrder" => Some("forceOrder"),
                _ => return Err(Error::Route),
            };
            check(body.optional("e")? == expected)?;
            h.sent = body.uint("E")?;
            check(expected.is_none() || h.sent.is_some())?;
            if r.name == "forceOrder" {
                binance_markers(r, &body)?;
                body.raw("o")?
            } else {
                payload
            }
        }
        Bybit => {
            let topic = body.text("topic")?;
            let suffix = topic
                .strip_prefix(r.name)
                .and_then(|v| v.strip_prefix('.'))
                .ok_or(Error::Route)?;
            check(if r.name == "orderbook" {
                suffix.strip_prefix("1.") == Some(r.symbol)
            } else {
                suffix == r.symbol
            })?;
            h.patch = match body.text("type")? {
                "snapshot" => false,
                "delta" if r.market != Market::Spot && r.name == "tickers" => true,
                _ => return Err(Error::Message),
            };
            h.sent = Some(body.required("ts")?);
            h.engine = body.uint("cts")?;
            h.sequence = body.uint("cs")?;
            body.raw("data")?
        }
        Okx | Bitget => {
            let arg = Object::parse(body.raw("arg")?)?;
            check(!body.0.contains_key("event"))?;
            if r.exchange == Okx {
                check(arg.text("channel")? == r.name)?;
                if r.name == "liquidation-orders" {
                    check(
                        arg.text("instType")? == r.symbol && matches!(r.symbol, "SWAP" | "FUTURES"),
                    )?
                } else {
                    check(arg.text("instId")? == r.symbol)?;
                    h.symbol = Some(r.symbol)
                }
            } else {
                check(arg.text("topic")? == r.name && arg.text("instType")? == product(r.market))?;
                check(match body.text("action")? {
                    "snapshot" => r.name != "liquidation",
                    "update" => r.name == "liquidation",
                    _ => false,
                })?;
                h.symbol = arg.optional("symbol")?;
                if r.name != "liquidation" {
                    check(h.symbol == Some(r.symbol))?
                }
                h.sent = body.uint("ts")?;
            }
            body.raw("data")?
        }
        GateIo => {
            let (market, name) = body.text("channel")?.split_once('.').ok_or(Error::Route)?;
            check(
                market
                    == if r.market == Market::Spot {
                        "spot"
                    } else {
                        "futures"
                    }
                    && name == r.name
                    && body.text("event")? == "update",
            )?;
            h.sent = body.uint("time_ms")?;
            h.sent_us = body.uint("time_us")?;
            body.raw("result")?
        }
    };
    Ok((h, rows))
}

pub(super) fn decode<'a, const MASK: u64, T>(
    r: Route<'a>,
    bytes: &'a [u8],
    f: impl Fn(Row<'a>) -> Result<T>,
) -> Result<Vec<T>> {
    use Exchange::*;
    if r.market == Market::Spot
        && matches!(
            r.name,
            "forceOrder"
                | "allLiquidation"
                | "liquidation"
                | "liquidation-orders"
                | "public_liquidates"
                | "interest-rest"
                | "liquidations-rest"
                | "contract_stats"
                | "funding-rate"
                | "open-interest"
                | "mark-price"
                | "markPrice"
        )
    {
        return Err(Error::Route);
    }
    let (h, data) = envelope(r, serde_json::from_slice(bytes)?)?;
    let mut out = Vec::new();
    if r.name == "liquidations-rest" && from_str::<Vec<Raw>>(data.get())?.is_empty() {
        return Ok(out);
    }
    for raw in entries(data)? {
        let record = Object::parse(raw)?;
        if r.exchange == Binance {
            binance_markers(r, &record)?;
        }
        let symbol = match (r.exchange, r.name) {
            (Binance, "ticker-rest" | "interest-rest") | (Bybit, "tickers" | "ticker-rest") => {
                record.text("symbol")?
            }
            (Binance | Bybit, _) => record.text("s")?,
            (Bitget, "ticker-rest") => {
                check(
                    record
                        .text("category")?
                        .eq_ignore_ascii_case(product(r.market)),
                )?;
                record.text("symbol")?
            }
            (Bitget, "liquidation") => {
                let s = record.text("symbol")?;
                check(h.symbol.is_none_or(|a| a == "*" || a == s))?;
                s
            }
            (Bitget, _) => h.symbol.ok_or(Error::Route)?,
            (Okx, "bbo-tbt" | "bbo-rpi-tbt") => h.symbol.ok_or(Error::Route)?,
            (Okx, _) => {
                if let Some(kind) = record.optional("instType")? {
                    check(match r.market {
                        Market::Spot => kind == "SPOT",
                        _ => matches!(kind, "SWAP" | "FUTURES"),
                    })?
                }
                record.text("instId")?
            }
            (GateIo, "book_ticker") => record.text("s")?,
            (GateIo, _) if r.market == Market::Spot => record.text("currency_pair")?,
            (GateIo, _) => record.text("contract")?,
        };
        let mut emit = |v: &Object<'a>| -> Result<()> {
            let mut row = Row::new::<MASK>(r, symbol)?;
            row.patch = h.patch;
            row.sequence = h.sequence;
            row.observation_ms = h.sent;
            row.observation_us = h.sent_us;
            row.timestamp_ms = h.engine;
            row.has_engine_time = h.engine.is_some();
            fields::populate::<MASK>(&mut row, v)?;
            row.timestamp_ms = row.timestamp_ms.or(h.sent);
            out.push(f(row)?);
            Ok(())
        };
        if r.exchange == Okx && r.name == "liquidation-orders" {
            check(record.text("instType")? == r.symbol)?;
            for item in entries(record.raw("details")?)? {
                emit(&Object::parse(item)?)?
            }
        } else {
            emit(&record)?
        }
    }
    Ok(out)
}
