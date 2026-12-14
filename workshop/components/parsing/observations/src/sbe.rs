use super::*;
use marketforge_exchanges::{Catalog, Encoding};
use marketforge_sdk::subscription::Classify;
use marketforge_subscription::{
    Bitget, Frame as Wire, GateIo, Hit, Metadata, Plan, Selection, Timestamps,
};

enum Classifier<const N: usize> {
    Gate(Plan<GateIo, N>),
    Bitget(Plan<Bitget, N>),
}
/// Reuse B04 bindings across frames, including multiplexed Gate tickers.
pub struct BinaryPlan<'a, const N: usize> {
    routes: [Route<'a>; N],
    classifier: Classifier<N>,
}
impl<'a, const N: usize> BinaryPlan<'a, N> {
    pub fn new(routes: [Route<'a>; N]) -> Result<Self> {
        let first = routes.first().ok_or(Error::Route)?;
        if routes.iter().any(|r| {
            !r.sbe
                || r.rest
                || r.exchange != first.exchange
                || r.market != first.market
                || !matches!(
                    (r.exchange, r.name),
                    (Exchange::Bitget, "books1") | (Exchange::GateIo, "book_ticker" | "tickers")
                )
        }) {
            return Err(Error::Route);
        }
        let catalog = Catalog::load().map_err(|_| Error::Route)?;
        let selections = routes.map(|r| Selection {
            name: r.name,
            symbol: r.symbol,
            depth: (r.name != "tickers").then_some(1),
            interval_ms: None,
            product: None,
            encoding: Encoding::Sbe {
                schema_id: 1,
                version: if r.exchange == Exchange::Bitget { 5 } else { 1 },
            },
        });
        let classifier = match first.exchange {
            Exchange::GateIo => Classifier::Gate(Plan::new(
                &catalog,
                first.market,
                selections,
                Default::default(),
            )?),
            Exchange::Bitget => Classifier::Bitget(Plan::new(
                &catalog,
                first.market,
                selections,
                Default::default(),
            )?),
            _ => return Err(Error::Route),
        };
        Ok(Self { routes, classifier })
    }
    pub fn project<'b, const MASK: u64, T>(
        &self,
        bytes: &'b [u8],
        f: impl Fn(Row<'b>) -> Result<T>,
    ) -> Result<Vec<T>>
    where
        'a: 'b,
    {
        let mut rows = Ok(Vec::new());
        let mut push = |hit: Hit<'b>| {
            if let Ok(out) = &mut rows {
                match extract::<MASK>(self.routes[hit.index], hit).and_then(&f) {
                    Ok(value) => out.push(value),
                    Err(e) => rows = Err(e),
                }
            }
        };
        match &self.classifier {
            Classifier::Gate(p) => p.classify(Wire::Binary(bytes), &mut push)?,
            Classifier::Bitget(p) => p.classify(Wire::Binary(bytes), &mut push)?,
        }
        rows
    }
}

// B04 has already validated exact root and group widths against the pins.
fn word(bytes: &[u8], offset: usize) -> Result<i64> {
    let n = i64::from_le_bytes(
        *bytes
            .get(offset..)
            .and_then(|b| b.first_chunk())
            .ok_or(Error::Message)?,
    );
    check(n != i64::MIN)?;
    Ok(n)
}
fn positive(n: i64) -> Result<u64> {
    u64::try_from(n).map_err(|_| Error::Message)
}
fn extract<'a, const MASK: u64>(route: Route<'a>, hit: Hit<'a>) -> Result<Row<'a>> {
    use Field::*;
    let Metadata::Sbe {
        root,
        timestamps,
        template,
        ..
    } = hit.metadata
    else {
        return Err(Error::Message);
    };
    let mut row = Row::new::<MASK>(route, route.symbol)?;
    let (sent, time) = match timestamps {
        Timestamps::Gate { time, t } => (positive(time)?, positive(t.unwrap_or_default())?),
        Timestamps::Bitget { sts, ts: Some(ts) } if sts != u64::MAX && ts != u64::MAX => (sts, ts),
        _ => return Err(Error::Message),
    };
    let mut time = time;
    let (data, layout): (&[u8], &[(Field, usize, usize)]) = match template {
        9 => {
            let Wire::Binary(entry) = hit.observation else {
                return Err(Error::Message);
            };
            // After the fixed block B04 validated four varString8 fields.
            // Reject other comparison windows or price sources.
            let mut strings = &entry[122..];
            let mut next = || {
                let (s, rest) = strings[1..].split_at(usize::from(strings[0]));
                strings = rest;
                s
            };
            next();
            next();
            check(matches!(next(), b"last" | b"") && next() == b"24h")?;
            time = positive(word(entry, 0)?)?;
            row.window = Some(Window::Rolling24h);
            (
                entry,
                &[
                    (Last, 9, 8),
                    (Change, 17, 8),
                    (Low, 25, 8),
                    (High, 33, 8),
                    (Mark, 42, 41),
                    (Index, 51, 50),
                    (ChangeRatio, 60, 59),
                    (Funding, 69, 68),
                    (OpenInterest, 78, 77),
                    (Volume, 87, 86),
                    (BaseVolume, 96, 95),
                    (Turnover, 105, 104),
                    (SettlementVolume, 114, 113),
                ],
            )
        }
        1 => {
            row.sequence = Some(positive(word(root, 17)?)?);
            (
                root,
                &[
                    (Ask, 27, 25),
                    (AskSize, 35, 26),
                    (Bid, 43, 25),
                    (BidSize, 51, 26),
                ],
            )
        }
        1002 => {
            let seq = u64::from_le_bytes(*root[42..].first_chunk().ok_or(Error::Message)?);
            check(seq != u64::MAX)?;
            row.sequence = Some(seq);
            (
                root,
                &[
                    (Bid, 8, 40),
                    (BidSize, 16, 41),
                    (Ask, 24, 40),
                    (AskSize, 32, 41),
                ],
            )
        }
        _ => return Err(Error::Route),
    };
    row.observation_us = Some(sent);
    row.observation_ms = Some(sent / 1000);
    row.timestamp_us = Some(time);
    row.timestamp_ms = Some(time / 1000);
    for &(field, offset, exp) in layout {
        if field.mask() & MASK != 0 {
            let exponent = data[exp] as i8;
            let n = word(data, offset)?;
            check(
                exponent != i8::MIN && (n >= 0 || matches!(field, Change | ChangeRatio | Funding)),
            )?;
            row.fields
                .push((field, Value::Number(Number::Binary(n, exponent))));
        }
    }
    Ok(row)
}
