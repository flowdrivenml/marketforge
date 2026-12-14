//! Little-endian layouts pinned to Bitget 1:5 and Gate futures 1:1.
//! Skip financial fields by declared widths. Preserve borrowed record slices.
use super::*;

/// Native signed decimal exponents shared by records within a root block.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Exponents {
    pub price: i8,
    pub size: i8,
}

/// Root timestamps in microseconds. Trade creation times remain in each
/// record. The two schemas differ in signedness and field order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Timestamps {
    Bitget { sts: u64, ts: Option<u64> },
    Gate { time: i64, t: Option<i64> },
}

struct Cursor<'a>(&'a [u8]);
impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], Error> {
        let (prefix, rest) = self.0.split_at_checked(n).ok_or(Error::Malformed)?;
        self.0 = rest;
        Ok(prefix)
    }
    fn word(&mut self) -> Result<u16, Error> {
        let pair = self.take(2)?;
        Ok(u16::from_le_bytes([pair[0], pair[1]]))
    }
    fn string(&mut self) -> Result<&'a str, Error> {
        let len = self.take(1)?[0];
        std::str::from_utf8(self.take(usize::from(len))?).map_err(|_| Error::Malformed)
    }
    fn count(&mut self, width: u16) -> Result<usize, Error> {
        if self.word()? != width {
            return Err(Error::Malformed);
        }
        Ok(usize::from(self.word()?))
    }
    fn end(&self) -> Result<(), Error> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(Error::Malformed)
        }
    }
}

impl<V: Venue, const N: usize> Plan<V, N> {
    pub(super) fn sbe<'a>(
        &self,
        bytes: &'a [u8],
        schema: u16,
        version: u16,
        mut emit: impl FnMut(Hit<'a>),
    ) -> Result<(), Error> {
        let mut c = Cursor(bytes);
        let width = c.word()?;
        let template = c.word()?;
        if c.word()? != schema || c.word()? != version {
            return Err(Error::Encoding);
        }
        // Pinned XML fixed widths and zero-based root offsets for the
        // exponent pair, service timestamp and optional book timestamp.
        let (expected, scale, service, book) = match (V::EXCHANGE, template) {
            (Exchange::Bitget, 1001) => (40, Some(16), 18, Some(0)),
            (Exchange::Bitget, 1002) => (64, Some(40), 50, Some(0)),
            (Exchange::Bitget, 1003) => (16, Some(0), 2, None),
            (Exchange::GateIo, 1) => (59, Some(25), 0, Some(9)),
            (Exchange::GateIo, 2) => (11, Some(9), 0, None),
            (Exchange::GateIo, 3) => (36, Some(34), 0, Some(9)),
            (Exchange::GateIo, 4) => (28, Some(25), 0, Some(9)),
            (Exchange::GateIo, 5) => (36, Some(33), 0, Some(9)),
            (Exchange::GateIo, 9) => (9, None, 0, None),
            _ => return Err(Error::Encoding),
        };
        if width != expected {
            return Err(Error::Malformed);
        }
        let root = c.take(usize::from(width))?;
        let timestamp = |offset: usize| {
            root[offset..]
                .first_chunk::<8>()
                .copied()
                .ok_or(Error::Malformed)
        };
        let sent = timestamp(service)?;
        let update = book.map(timestamp).transpose()?;
        let (product, timestamps) = if V::EXCHANGE == Exchange::Bitget {
            // category immediately follows sts in all three templates.
            (
                Some(root[service + 8]),
                Timestamps::Bitget {
                    sts: u64::from_le_bytes(sent),
                    ts: update.map(u64::from_le_bytes),
                },
            )
        } else {
            if !matches!(root[8], 2 | 3) {
                return Err(Error::Malformed);
            }
            (
                None,
                Timestamps::Gate {
                    time: i64::from_le_bytes(sent),
                    t: update.map(i64::from_le_bytes),
                },
            )
        };
        let metadata = |channel, symbol| Metadata::Sbe {
            schema_id: schema,
            version,
            channel,
            symbol,
            bytes,
            root,
            template,
            timestamps,
            exponents: scale.map(|i| Exponents {
                price: root[i] as i8,
                size: root[i + 1] as i8,
            }),
        };
        if template == 9 {
            // Gate tickers have a symbol and variable strings per row. The
            // common channel is the final varString8. Check the known suffix
            // once so the variable records can be consumed in wire order.
            let count = c.count(122)?;
            if count == 0 {
                return Err(Error::Malformed);
            }
            let data =
                c.0.strip_suffix(b"\x0ffutures.tickers")
                    .ok_or(Error::Unexpected)?;
            let metadata = metadata(Some("futures.tickers"), None);
            let mut rows = Cursor(data);
            for ordinal in 0..count {
                let (symbol, record) = ticker(&mut rows)?;
                let index = self.identify(|b| b.template == Some(9) && b.symbol == symbol)?;
                emit(Hit {
                    index,
                    ordinal,
                    metadata,
                    observation: Frame::Binary(record),
                });
            }
            return rows.end();
        }
        let mut trades = None;
        match template {
            3..=5 | 1001 => {
                for _ in 0..2 {
                    let n = c.count(16)?;
                    c.take(n * 16)?;
                }
            }
            2 | 1003 => {
                let size = if template == 2 { 32 } else { 40 };
                let count = c.count(size)?;
                if count == 0 {
                    return Err(Error::Malformed);
                }
                let size = usize::from(size);
                trades = Some(c.take(count * size)?.chunks_exact(size));
            }
            _ => (),
        }
        let channel = if product.is_none() {
            Some(c.string()?)
        } else {
            None
        };
        let symbol = c.string()?;
        c.end()?;
        let index = self.identify(|b| {
            b.template == Some(template)
                && b.product == product
                && channel.is_none_or(|key| key == b.key)
                && match template {
                    3 => b.argument[0] == symbol,
                    4 | 5 => b.symbol == symbol && b.depth == Some(u16::from(root[root.len() - 1])),
                    _ => b.symbol == symbol,
                }
        })?;
        let metadata = metadata(channel, Some(symbol));
        if let Some(trades) = trades {
            for (ordinal, trade) in trades.enumerate() {
                emit(Hit {
                    index,
                    ordinal,
                    metadata,
                    observation: Frame::Binary(trade),
                });
            }
        } else {
            emit(Hit {
                index,
                ordinal: 0,
                metadata,
                observation: Frame::Binary(bytes),
            });
        }
        Ok(())
    }
}
fn ticker<'a>(c: &mut Cursor<'a>) -> Result<(&'a str, &'a [u8]), Error> {
    let start = c.0;
    c.take(122)?;
    let symbol = c.string()?;
    for _ in 0..3 {
        c.string()?;
    }
    Ok((symbol, &start[..start.len() - c.0.len()]))
}
