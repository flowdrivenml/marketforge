use super::*;
use Exchange::*;
use Field::*;

fn value(field: Field, raw: Raw<'_>) -> Result<Value<Number<'_>>> {
    if matches!(raw.get(), "null" | "\"\"") {
        return Ok(Value::Unavailable);
    }
    let s = token(raw.get())?;
    let signed = matches!(
        field,
        Funding | SettledFunding | IndicativeFunding | ChangeRatio | Change | Size | PositionSize
    );
    let magnitude = if signed {
        s.strip_prefix('-').unwrap_or(s)
    } else {
        s
    };
    check(magnitude.as_bytes().first().is_some_and(u8::is_ascii_digit))?;
    if raw.get().starts_with('"') {
        check(from_str::<Raw>(s)?.get() == s)?
    }
    Ok(Value::Number(Number::Text(s)))
}
fn side(s: &str) -> Result<Side> {
    match s {
        "BUY" | "buy" => Ok(Side::Buy),
        "SELL" | "sell" => Ok(Side::Sell),
        _ => Err(Error::Message),
    }
}
fn position(exchange: Exchange, s: &str) -> Result<Position> {
    match (exchange, s) {
        (Okx, "long") | (Bitget, "buy") | (Bybit, "Buy") => Ok(Position::Long),
        (Okx, "short") | (Bitget, "sell") | (Bybit, "Sell") => Ok(Position::Short),
        (Okx, "net") => Ok(Position::Net),
        _ => Err(Error::Message),
    }
}
fn window(v: &Object, start: &str, end: &str) -> Result<Window> {
    let (start, end) = (v.required(start)?, v.required(end)?);
    check(start <= end)?;
    Ok(Window::ExplicitMs { start, end })
}
fn level<'a, const MASK: u64>(row: &mut Row<'a>, v: &Object<'a>) -> Result<()> {
    let okx = row.route.exchange == Okx;
    let rpi = row.route.name == "rpi-books1";
    for (key, price, size, extra) in [
        (if okx { "bids" } else { "b" }, Bid, BidSize, BidRpi),
        (if okx { "asks" } else { "a" }, Ask, AskSize, AskRpi),
    ] {
        let levels: Vec<Vec<Raw>> = from_str(v.raw(key)?.get())?;
        check(levels.len() <= 1)?;
        if let Some(fields) = levels.first() {
            check(
                fields.len()
                    == if okx {
                        4
                    } else if rpi {
                        3
                    } else {
                        2
                    },
            )?;
            if okx {
                check(
                    token(fields[2].get())? == "0"
                        && token(fields[3].get())?.parse::<u64>().is_ok(),
                )?
            }
            for (field, raw) in [price, size, extra]
                .into_iter()
                .take(if rpi { 3 } else { 2 })
                .zip(fields)
            {
                if field.mask() & MASK != 0 {
                    row.fields.push((field, value(field, raw)?))
                }
            }
        }
    }
    Ok(())
}

const QUOTE: &[(Field, &str)] = &[(Bid, "b"), (Ask, "a"), (BidSize, "B"), (AskSize, "A")];
const TICKER: &[(Field, &str)] = &[
    (Last, "lastPrice"),
    (High, "highPrice24h"),
    (Low, "lowPrice24h"),
    (Volume, "volume24h"),
    (Turnover, "turnover24h"),
    (ChangeRatio, "price24hPcnt"),
    (Mark, "markPrice"),
    (Index, "indexPrice"),
    (Funding, "fundingRate"),
    (OpenInterest, "openInterest"),
    (SingleOpenInterest, "singleOpenInterest"),
    (Bid, "bid1Price"),
    (BidSize, "bid1Size"),
    (Ask, "ask1Price"),
    (AskSize, "ask1Size"),
];
const GATE: &[(Field, &str)] = &[
    (Last, "last"),
    (High, "high_24h"),
    (Low, "low_24h"),
    (ChangeRatio, "change_percentage"),
    (Change, "change_price"),
    (Bid, "highest_bid"),
    (Ask, "lowest_ask"),
    (BidSize, "highest_size"),
    (AskSize, "lowest_size"),
];
fn read<'a, const MASK: u64>(
    row: &mut Row<'a>,
    v: &Object<'a>,
    keys: &[(Field, &str)],
) -> Result<()> {
    for &(field, key) in keys {
        if field.mask() & MASK != 0
            && let Some(raw) = v.0.get(key)
        {
            let n = value(field, raw)?;
            if field == Size
                && row.route.exchange != GateIo
                && let Value::Number(Number::Text(s)) = n
            {
                check(!s.starts_with('-'))?
            }
            row.fields.push((field, n))
        }
    }
    Ok(())
}
pub(super) fn populate<'a, const MASK: u64>(row: &mut Row<'a>, v: &Object<'a>) -> Result<()> {
    let r = row.route;
    let mut required: &[&str] = &[];
    let keys: &[(Field, &str)] = match (r.exchange, r.name) {
        (Binance, "forceOrder") => {
            row.timestamp_ms = Some(v.required("T")?);
            row.side = Some(side(v.text("S")?)?);
            row.reporting = Some(Reporting::LatestPerSymbolPerSecond);
            required = &["q", "p"];
            &[
                (OrderPrice, "p"),
                (ExecutionPrice, "ap"),
                (Size, "q"),
                (ExecutedSize, "z"),
            ]
        }
        (Bybit, "allLiquidation") => {
            row.timestamp_ms = Some(v.required("T")?);
            row.position = Some(position(r.exchange, v.text("S")?)?);
            row.reporting = Some(Reporting::AllReported500Ms);
            required = &["v", "p"];
            &[(BankruptcyPrice, "p"), (Size, "v")]
        }
        (Bitget, "liquidation") => {
            row.timestamp_ms = Some(v.required("ts")?);
            row.position = Some(position(r.exchange, v.text("side")?)?);
            row.reporting = Some(Reporting::LargestPerPositionPerSymbolPerSecond);
            required = &["amount", "price"];
            &[(LiquidationPrice, "price"), (Size, "amount")]
        }
        (Okx, "liquidation-orders") => {
            row.timestamp_ms = Some(v.required("ts")?);
            row.side = Some(side(v.text("side")?)?);
            row.position = Some(position(r.exchange, v.text("posSide")?)?);
            row.reporting = Some(Reporting::Bounded);
            required = &["bkPx", "sz"];
            &[(LiquidationMark, "bkPx"), (Size, "sz")]
        }
        (Binance, "interest-rest") => {
            row.timestamp_ms = Some(v.required("time")?);
            required = &["openInterest"];
            &[(OpenInterest, "openInterest")]
        }
        (GateIo, "liquidations-rest") => {
            row.timestamp_ms = Some(v.scale("time", 1000)?.ok_or(Error::Message)?);
            row.reporting = Some(Reporting::Bounded);
            required = &["order_size", "order_price"];
            &[
                (Size, "order_size"),
                (PositionSize, "size"),
                (OrderPrice, "order_price"),
                (ExecutionPrice, "fill_price"),
            ]
        }
        (GateIo, "public_liquidates") => {
            row.timestamp_ms = Some(v.required("time")?);
            row.timestamp_us = v.uint("time_us")?;
            row.reporting = Some(Reporting::PublicOrder);
            required = &["price", "size"];
            &[(OrderPrice, "price"), (Size, "size")]
        }
        (Binance, "bookTicker") | (GateIo, "book_ticker") => {
            row.sequence = Some(v.required("u")?);
            row.timestamp_ms = v.uint(if r.exchange == GateIo { "t" } else { "T" })?;
            required = &["b", "a", "B", "A"];
            QUOTE
        }
        (Okx, "bbo-tbt" | "bbo-rpi-tbt")
        | (Bybit, "orderbook")
        | (Bitget, "books1" | "rpi-books1") => {
            row.sequence = Some(v.required(match r.exchange {
                Bybit => "u",
                Bitget => "seq",
                _ => "seqId",
            })?);
            if r.exchange == Bybit {
                row.cross_sequence = Some(v.required("seq")?);
            } else {
                row.timestamp_ms = Some(v.required("ts")?)
            }
            return level::<MASK>(row, v);
        }
        (Binance, "ticker-rest") => {
            let w = window(v, "openTime", "closeTime")?;
            row.window = Some(w);
            row.timestamp_ms = v.uint("closeTime")?;
            required = &["lastPrice"];
            read::<MASK>(
                row,
                v,
                &[(
                    Turnover,
                    if r.market == Market::Inverse {
                        "baseVolume"
                    } else {
                        "quoteVolume"
                    },
                )],
            )?;
            &[
                (Last, "lastPrice"),
                (High, "highPrice"),
                (Low, "lowPrice"),
                (Open, "openPrice"),
                (Volume, "volume"),
                (Change, "priceChange"),
                (ChangeRatio, "priceChangePercent"),
                (Bid, "bidPrice"),
                (BidSize, "bidQty"),
                (Ask, "askPrice"),
                (AskSize, "askQty"),
            ]
        }
        (Binance, "ticker" | "miniTicker") => {
            row.window = Some(if r.name == "ticker" {
                window(v, "O", "C")?
            } else {
                Window::Rolling24h
            });
            required = &["c"];
            read::<MASK>(row, v, QUOTE)?;
            &[
                (Last, "c"),
                (Open, "o"),
                (High, "h"),
                (Low, "l"),
                (Volume, "v"),
                (Turnover, "q"),
                (Change, "p"),
                (ChangeRatio, "P"),
            ]
        }
        (Binance, "markPrice") => {
            row.timing.settlement_ms = v.uint("T")?;
            required = &["p"];
            &[(Mark, "p"), (Index, "i"), (Funding, "r")]
        }
        (Bybit, "tickers" | "ticker-rest") | (Bitget, "ticker" | "ticker-rest") => {
            row.window = Some(Window::Rolling24h);
            if !row.patch {
                required = &["lastPrice"]
            } else {
                check(v.0.len() > 1)?
            }
            if r.exchange == Bitget {
                row.timestamp_ms = v.uint("ts")?
            }
            row.timing.settlement_ms = v.uint("nextFundingTime")?;
            row.timing.interval_ms = v.scale("fundingIntervalHour", 3_600_000)?;
            read::<MASK>(
                row,
                v,
                &[(
                    Open,
                    if r.exchange == Bitget {
                        "openPrice24h"
                    } else {
                        "prevPrice24h"
                    },
                )],
            )?;
            TICKER
        }
        (Okx, name) => {
            row.timestamp_ms = Some(v.required("ts")?);
            match name {
                "tickers" | "ticker-rest" => {
                    row.window = Some(Window::Rolling24h);
                    required = &["last"];
                    &[
                        (Last, "last"),
                        (Open, "open24h"),
                        (High, "high24h"),
                        (Low, "low24h"),
                        (Volume, "vol24h"),
                        (Turnover, "volCcy24h"),
                        (Bid, "bidPx"),
                        (BidSize, "bidSz"),
                        (Ask, "askPx"),
                        (AskSize, "askSz"),
                    ]
                }
                "index-tickers" => {
                    row.window = Some(Window::Rolling24h);
                    required = &["idxPx"];
                    &[
                        (Index, "idxPx"),
                        (Open, "open24h"),
                        (High, "high24h"),
                        (Low, "low24h"),
                    ]
                }
                "mark-price" => {
                    required = &["markPx"];
                    &[(Mark, "markPx")]
                }
                "open-interest" => {
                    required = &["oi"];
                    &[
                        (OpenInterest, "oi"),
                        (OpenInterestUsd, "oiUsd"),
                        (OpenInterestBase, "oiCcy"),
                    ]
                }
                "funding-rate" => {
                    let current = v.required("fundingTime")?;
                    let previous = v.uint("prevFundingTime")?;
                    let next = v.uint("nextFundingTime")?;
                    check(
                        previous.is_none_or(|p| p < current) && next.is_none_or(|n| n > current),
                    )?;
                    row.timing = Timing {
                        settlement_ms: Some(current),
                        previous_ms: previous,
                        next_ms: next,
                        interval_ms: next.map(|n| n - current),
                        settlement_state: match v.optional("settState")? {
                            Some("settled") => Some(Settlement::Settled),
                            Some("processing") => Some(Settlement::Processing),
                            None | Some("") => None,
                            _ => return Err(Error::Message),
                        },
                    };
                    required = &["fundingRate"];
                    &[
                        (Funding, "fundingRate"),
                        (IndicativeFunding, "nextFundingRate"),
                        (SettledFunding, "settFundingRate"),
                    ]
                }
                _ => return Err(Error::Route),
            }
        }
        (GateIo, "contract_stats") => {
            row.timestamp_ms = Some(v.scale("time", 1000)?.ok_or(Error::Message)?);
            row.reporting = Some(Reporting::IntervalTotals);
            required = &["open_interest"];
            &[
                (OpenInterest, "open_interest"),
                (OpenInterestUsd, "open_interest_usd"),
                (LongLiquidations, "long_liq_size"),
                (ShortLiquidations, "short_liq_size"),
            ]
        }
        (GateIo, "tickers" | "ticker-rest") => {
            check(
                v.optional("change_from")?.is_none_or(|s| s == "24h")
                    && v.optional("price_type")?.is_none_or(|s| s == "last"),
            )?;
            row.window = Some(Window::Rolling24h);
            required = &["last"];
            row.timestamp_ms = v.uint(if r.rest { "cur_time" } else { "t" })?;
            row.timing.settlement_ms = v.scale("funding_next_apply", 1000)?;
            row.timing.interval_ms = v.scale("funding_interval", 1000)?;
            read::<MASK>(row, v, GATE)?;
            if r.market == Market::Spot {
                &[(Volume, "base_volume"), (Turnover, "quote_volume")]
            } else {
                &[
                    (Volume, "volume_24h"),
                    (BaseVolume, "volume_24h_base"),
                    (Turnover, "volume_24h_quote"),
                    (SettlementVolume, "volume_24h_settle"),
                    (OpenInterest, "total_size"),
                    (Funding, "funding_rate"),
                    (IndicativeFunding, "funding_rate_indicative"),
                    (Mark, "mark_price"),
                    (Index, "index_price"),
                ]
            }
        }
        _ => return Err(Error::Route),
    };
    check(required.iter().all(|key| v.0.contains_key(*key)))?;
    check(row.timing.interval_ms != Some(0))?;
    read::<MASK>(row, v, keys)
}
