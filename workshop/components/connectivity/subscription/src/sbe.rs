//! Little-endian layouts pinned to Bitget 1:5 and Gate futures 1:1.
//! Skip financial fields by declared widths. Preserve borrowed record slices.
use super::*;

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
        // Fixed block width and Bitget category offset from each pinned XML.
        let (expected, category) = match (V::EXCHANGE, template) {
            (Exchange::Bitget, 1001) => (40, Some(26)),
            (Exchange::Bitget, 1002) => (64, Some(58)),
            (Exchange::Bitget, 1003) => (16, Some(10)),
            (Exchange::GateIo, 1) => (59, None),
            (Exchange::GateIo, 2) => (11, None),
            (Exchange::GateIo, 3 | 5) => (36, None),
            (Exchange::GateIo, 4) => (28, None),
            (Exchange::GateIo, 9) => (9, None),
            _ => return Err(Error::Encoding),
        };
        if width != expected {
            return Err(Error::Malformed);
        }
        let root = c.take(usize::from(width))?;
        let product = category.map(|i| root[i]);
        if V::EXCHANGE == Exchange::GateIo && !matches!(root[8], 2 | 3) {
            return Err(Error::Malformed);
        }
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
            let mut rows = Cursor(data);
            for ordinal in 0..count {
                let (symbol, record) = ticker(&mut rows)?;
                let index = self.identify(|b| b.template == Some(9) && b.symbol == symbol)?;
                emit(Hit {
                    index,
                    ordinal,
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
        if let Some(trades) = trades {
            for (ordinal, trade) in trades.enumerate() {
                emit(Hit {
                    index,
                    ordinal,
                    observation: Frame::Binary(trade),
                });
            }
        } else {
            emit(Hit {
                index,
                ordinal: 0,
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
