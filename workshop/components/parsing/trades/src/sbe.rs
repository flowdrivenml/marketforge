//! The B04 plan validates schema, template, exact widths, group bounds,
//! channel/category and symbol before emitting borrowed records.
use super::*;
use marketforge_exchanges::Encoding;
use marketforge_sdk::{numerical::DecodeExponent, subscription::Classify};
use marketforge_subscription::{Bitget, Config, Frame, GateIo, Metadata, Plan, Selection, Venue};

pub fn bitget(
    catalog: &Catalog,
    market: Market,
    symbol: &str,
    product: Option<&str>,
) -> Result<Plan<Bitget, 1>, Error> {
    Ok(Plan::new(
        catalog,
        market,
        [Selection {
            encoding: Encoding::Sbe {
                schema_id: 1,
                version: 5,
            },
            product,
            ..Selection::new("publicTrade", symbol)
        }],
        Config::default(),
    )?)
}

pub fn gate(catalog: &Catalog, symbol: &str) -> Result<Plan<GateIo, 1>, Error> {
    Ok(Plan::new(
        catalog,
        Market::Linear,
        [Selection {
            encoding: Encoding::Sbe {
                schema_id: 1,
                version: 1,
            },
            ..Selection::new("trades", symbol)
        }],
        Config::default(),
    )?)
}

pub fn binary<'a, V: Venue, const N: usize, P: DecodeExponent, Q: DecodeExponent>(
    plan: &Plan<V, N>,
    bytes: &'a [u8],
    price: &P,
    size: &Q,
) -> Result<Message<'a, P::Output, Q::Output>, Error> {
    project(plan, bytes, price, size, Ok)
}

pub(super) fn project<'a, V: Venue, const N: usize, P: DecodeExponent, Q: DecodeExponent, T>(
    plan: &Plan<V, N>,
    bytes: &'a [u8],
    price: &P,
    size: &Q,
    mut map: impl FnMut(Trade<'a, P::Output, Q::Output>) -> Result<T, Error>,
) -> Result<Projection<'a, T>, Error> {
    inspect(plan, bytes, |_, row, exponents| {
        record(row, exponents, price, size).and_then(&mut map)
    })
}

pub(super) fn inspect<'a, V: Venue, const N: usize, T>(
    plan: &Plan<V, N>,
    bytes: &'a [u8],
    mut decode: impl FnMut(usize, &'a [u8], Exponents) -> Result<T, Error>,
) -> Result<Projection<'a, T>, Error> {
    let mut trades = Vec::new();
    let mut header = None;
    let mut failure = None;
    plan.classify(Frame::Binary(bytes), |hit| {
        if failure.is_some() {
            return;
        }
        let Metadata::Sbe {
            symbol: Some(symbol),
            root,
            template: 1003 | 2,
            timestamps,
            exponents: Some(exponents),
            ..
        } = hit.metadata
        else {
            failure = Some(Error::Binary);
            return;
        };
        let Frame::Binary(row) = hit.observation else {
            failure = Some(Error::Binary);
            return;
        };
        if header.is_none() {
            if exponents.price == i8::MIN
                || exponents.size == i8::MIN
                || matches!(
                    timestamps,
                    Timestamps::Bitget { sts: u64::MAX, .. }
                        | Timestamps::Gate { time: i64::MIN, .. }
                )
            {
                failure = Some(Error::Binary);
                return;
            }
            header = Some(Header::Sbe {
                symbol,
                index: hit.index,
                root,
                timestamps,
                exponents,
            });
        }
        match decode(hit.index, row, exponents) {
            Ok(trade) => trades.push(trade),
            Err(e) => failure = Some(e),
        }
    })?;
    if let Some(e) = failure {
        return Err(e);
    }
    Ok(Projection {
        bytes,
        header: header.ok_or(Error::Binary)?,
        trades,
    })
}

pub(super) fn record<P: DecodeExponent, Q: DecodeExponent>(
    row: &[u8],
    e: Exponents,
    price: &P,
    size: &Q,
) -> Result<Trade<'static, P::Output, Q::Output>, Error> {
    let word = |offset: usize| {
        row.get(offset..)
            .and_then(|b| b.first_chunk::<8>())
            .copied()
            .ok_or(Error::Binary)
    };
    let id = u64::from_le_bytes(word(8)?);
    let first = i64::from_le_bytes(word(16)?);
    let second = i64::from_le_bytes(word(24)?);
    if id == u64::MAX || first == i64::MIN || second == i64::MIN {
        return Err(Error::Binary);
    }
    let (time, p, q, direction) = match row.len() {
        40 => {
            let ts = u64::from_le_bytes(word(0)?);
            if ts == u64::MAX || row[32] > 1 || row[33] > 1 || second <= 0 {
                return Err(Error::Binary);
            }
            (
                Time::BitgetMicros(ts),
                first,
                second,
                Direction::Bitget {
                    side: row[32],
                    rpi: row[33] == 1,
                },
            )
        }
        32 => {
            let t = i64::from_le_bytes(word(0)?);
            if t == i64::MIN {
                return Err(Error::Binary);
            }
            (Time::GateMicros(t), second, first, Direction::SignedSize)
        }
        _ => return Err(Error::Binary),
    };
    if p <= 0 || q == 0 {
        return Err(Error::Binary);
    }
    Ok(Trade {
        id: Id::Number(id),
        time,
        direction,
        price: price
            .decode_exponent(p, e.price)
            .map_err(|_| Error::Field("price"))?,
        size: size
            .decode_exponent(q, e.size)
            .map_err(|_| Error::Field("size"))?,
        attributes: Attributes {
            rpi: if let Direction::Bitget { rpi, .. } = direction {
                Some(rpi)
            } else {
                None
            },
            ..Default::default()
        },
        group: Group::Individual,
        sequence: None,
        related_id: None,
    })
}
