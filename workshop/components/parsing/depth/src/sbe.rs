use super::*;
use marketforge_sdk::subscription::Classify;
use marketforge_subscription::{Frame, Metadata as Header, Timestamps, Venue};

fn word(bytes: &[u8]) -> Result<[u8; 8]> {
    bytes.first_chunk().copied().ok_or(Error::Message)
}
fn bitget(bytes: &[u8]) -> Result<i128> {
    let n = u64::from_le_bytes(word(bytes)?);
    check(n != u64::MAX)?;
    Ok(n.into())
}
fn gate(bytes: &[u8]) -> Result<i128> {
    let n = i64::from_le_bytes(word(bytes)?);
    check(n != i64::MIN)?;
    Ok(n.into())
}

/// B04 validates the pinned template, block/group dimensions, trailing strings,
/// product, channel and instrument before exposing a borrowed root.
pub(super) fn read<'a, V: Venue>(
    plan: &Plan<V, 1>,
    meta: &mut Metadata<'a>,
    mut emit: impl FnMut(Row<'a>) -> Result<()>,
) -> Result<()> {
    let mut classified = None;
    plan.classify(Frame::Binary(meta.bytes), |hit| {
        classified = Some(hit.metadata)
    })?;
    let Some(Header::Sbe {
        root,
        template,
        timestamps,
        exponents: Some(exp),
        ..
    }) = classified
    else {
        return Err(Error::Message);
    };
    check(exp.price != i8::MIN && exp.size != i8::MIN)?;
    meta.binary = Some(BinaryRoot {
        template,
        price_exponent: exp.price,
        size_exponent: exp.size,
    });
    let (book, sent) = match timestamps {
        Timestamps::Bitget { sts, ts: Some(ts) } if sts != u64::MAX && ts != u64::MAX => (ts, sts),
        Timestamps::Gate { time, t: Some(t) } if time >= 0 && t >= 0 => (t as u64, time as u64),
        _ => return Err(Error::Message),
    };
    meta.engine = Some(Timestamp::Micros(book));
    meta.service = Some(Timestamp::Micros(sent));
    let mut level = |side, data: &'a [u8]| {
        let p = i64::from_le_bytes(word(data)?);
        let q = i64::from_le_bytes(word(&data[8..])?);
        check(p > 0 && q >= 0)?;
        emit(Row {
            side,
            price: Number::Binary(p, exp.price),
            quantity: Size::Single(Number::Binary(q, exp.size)),
            count: None,
        })
    };
    use Side::*;
    let sides = match template {
        1001 => {
            meta.sequence.last = Some(bitget(&root[8..])?);
            meta.sequence.previous = Some(bitget(&root[27..])?);
            meta.kind = match root[35] {
                0 => Kind::Snapshot,
                1 => Kind::Absolute,
                _ => return Err(Error::Message),
            };
            [Ask, Bid]
        }
        1002 => {
            meta.sequence.last = Some(bitget(&root[42..])?);
            meta.kind = Kind::Observation;
            level(Bid, &root[8..24])?;
            return level(Ask, &root[24..40]);
        }
        3 => {
            meta.kind = match root[17] {
                0 => Kind::Absolute,
                1 => Kind::Snapshot,
                _ => return Err(Error::Message),
            };
            meta.sequence.first = Some(gate(&root[18..])?);
            meta.sequence.last = Some(gate(&root[26..])?);
            [Bid, Ask]
        }
        4 => {
            meta.sequence.last = Some(gate(&root[17..])?);
            meta.kind = if meta.route.name == "rpi_order_book" {
                Kind::Observation
            } else if root[8] == 3 {
                Kind::Snapshot
            } else {
                Kind::Absolute
            };
            [Ask, Bid]
        }
        5 => {
            meta.kind = if root[8] == 3 {
                Kind::Snapshot
            } else {
                Kind::Absolute
            };
            meta.sequence.first = Some(gate(&root[17..])?);
            meta.sequence.last = Some(gate(&root[25..])?);
            [Ask, Bid]
        }
        _ => return Err(Error::Route),
    };
    let mut groups = &meta.bytes[8 + root.len()..];
    for side in sides {
        let count = usize::from(u16::from_le_bytes([groups[2], groups[3]]));
        check(count < usize::from(u16::MAX))?;
        let (records, rest) = groups[4..].split_at(count * 16);
        groups = rest;
        for data in records.chunks_exact(16) {
            level(side, data)?;
        }
    }
    Ok(())
}
