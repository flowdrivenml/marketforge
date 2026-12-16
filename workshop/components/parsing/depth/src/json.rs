use super::*;
use serde::Deserialize;
use serde::de::{MapAccess, Visitor, value::MapAccessDeserializer};
use serde_json::{from_slice, from_str, value::RawValue};

// Require named fields even where Serde's derived struct decoder would
// accept positional sequences. Keep RawValue spans borrowed from the wire.
struct Record<T>(T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Record<T> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        struct Named<T>(std::marker::PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for Named<T> {
            type Value = Record<T>;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a JSON object")
            }
            fn visit_map<M: MapAccess<'de>>(
                self,
                map: M,
            ) -> std::result::Result<Self::Value, M::Error> {
                T::deserialize(MapAccessDeserializer::new(map)).map(Record)
            }
        }
        d.deserialize_map(Named(std::marker::PhantomData))
    }
}

fn object<'de, T: Deserialize<'de>, D: serde::Deserializer<'de>>(
    d: D,
) -> std::result::Result<Option<T>, D::Error> {
    Record::deserialize(d).map(|row| Some(row.0))
}

type Raw<'a> = &'a RawValue;

// Preserve a present null as a token so array validation rejects it.
fn present<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> std::result::Result<Option<Raw<'de>>, D::Error> {
    <Raw<'de>>::deserialize(d).map(Some)
}

fn token(raw: Raw<'_>) -> &str {
    let v = raw.get();
    v.strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(v)
}
fn number(raw: Raw<'_>) -> Result<Number<'_>> {
    let t = token(raw);
    check(t.as_bytes().first().is_some_and(u8::is_ascii_digit))?;
    if raw.get().starts_with('"') {
        check(from_str::<&RawValue>(t)?.get() == t)?;
    }
    Ok(Number::Text(t))
}
fn uint(raw: Raw<'_>) -> Result<u64> {
    check(token(raw).bytes().all(|c| c.is_ascii_digit()))?;
    token(raw).parse().map_err(|_| Error::Message)
}
fn required(v: Option<Raw<'_>>) -> Result<u64> {
    uint(v.ok_or(Error::Message)?)
}
fn ms(v: Option<Raw<'_>>) -> Result<Option<Timestamp>> {
    v.map(uint).transpose().map(|n| n.map(Timestamp::Millis))
}

#[derive(Deserialize)]
struct Arg<'a> {
    topic: Option<&'a str>,
    symbol: Option<&'a str>,
    #[serde(rename = "instType")]
    product: Option<&'a str>,
    channel: Option<&'a str>,
    #[serde(rename = "instId")]
    instrument: Option<&'a str>,
}

#[derive(Deserialize)]
struct Envelope<'a> {
    #[serde(borrow, default, deserialize_with = "object")]
    arg: Option<Arg<'a>>,
    op: Option<&'a str>,
    error: Option<serde::de::IgnoredAny>,
    success: Option<bool>,
    channel: Option<&'a str>,
    topic: Option<&'a str>,
    event: Option<&'a str>,
    #[serde(rename = "type")]
    kind: Option<&'a str>,
    action: Option<&'a str>,
    code: Option<&'a str>,
    #[serde(rename = "retCode")]
    ret_code: Option<i64>,
    #[serde(borrow)]
    data: Option<Raw<'a>>,
    #[serde(borrow, default, deserialize_with = "object")]
    result: Option<Body<'a>>,
    #[serde(borrow)]
    ts: Option<Raw<'a>>,
    #[serde(borrow)]
    cts: Option<Raw<'a>>,
    time_ms: Option<u64>,
    time_us: Option<u64>,
    #[serde(rename = "requestTime")]
    request_time: Option<u64>,
}

// Retain the original group slices, including their relative positions in
// the application message. Each group is decoded with its venue's row type.
#[derive(Deserialize)]
struct Body<'a> {
    #[serde(borrow, default, deserialize_with = "present")]
    a: Option<Raw<'a>>,
    #[serde(borrow, default, deserialize_with = "present")]
    b: Option<Raw<'a>>,
    #[serde(borrow)]
    asks: Option<Raw<'a>>,
    #[serde(borrow)]
    bids: Option<Raw<'a>>,
    #[serde(borrow)]
    u: Option<Raw<'a>>,
    #[serde(borrow, rename = "U")]
    first: Option<Raw<'a>>,
    #[serde(borrow)]
    pu: Option<Raw<'a>>,
    #[serde(borrow)]
    seq: Option<Raw<'a>>,
    #[serde(borrow)]
    pseq: Option<Raw<'a>>,
    #[serde(borrow, rename = "seqId")]
    seq_id: Option<Raw<'a>>,
    #[serde(rename = "prevSeqId")]
    prev: Option<i64>,
    #[serde(borrow, rename = "lastUpdateId")]
    last: Option<Raw<'a>>,
    id: Option<u64>,
    checksum: Option<i32>,
    full: Option<bool>,
    #[serde(borrow)]
    ts: Option<Raw<'a>>,
    #[serde(borrow)]
    cts: Option<Raw<'a>>,
    #[serde(borrow, alias = "maxDepth")]
    maxdepth: Option<Raw<'a>>,
    t: Option<u64>,
    t_us: Option<u64>,
    #[serde(rename = "T")]
    transaction: Option<u64>,
    #[serde(rename = "E")]
    event_time: Option<u64>,
    #[serde(borrow)]
    update: Option<Raw<'a>>,
    #[serde(borrow)]
    current: Option<Raw<'a>>,
    update_us: Option<u64>,
    current_us: Option<u64>,
    #[serde(borrow)]
    l: Option<Raw<'a>>,
    #[serde(rename = "instId")]
    instrument: Option<&'a str>,
    s: Option<&'a str>,
    symbol: Option<&'a str>,
    contract: Option<&'a str>,
    currency_pair: Option<&'a str>,
    #[serde(alias = "pair")]
    ps: Option<&'a str>,
    st: Option<u8>,
    e: Option<&'a str>,
    stream: Option<&'a str>,
    #[serde(borrow)]
    data: Option<Raw<'a>>,
    // A null result is still an acknowledgment. Do not lose field
    // presence through Option deserialization.
    #[serde(
        default,
        alias = "code",
        alias = "label",
        alias = "error",
        alias = "result",
        deserialize_with = "reject_control"
    )]
    _control: (),
}

fn reject_control<'de, D: serde::Deserializer<'de>>(_: D) -> std::result::Result<(), D::Error> {
    Err(serde::de::Error::custom("control field inside depth body"))
}

#[derive(Clone, Copy)]
enum Shape {
    Pair,
    Split,
    Count,
    CountFull,
    Total,
    Object(bool),
}

#[derive(Deserialize)]
struct Obj<'a> {
    #[serde(borrow)]
    p: Raw<'a>,
    #[serde(borrow)]
    s: Raw<'a>,
}

fn levels<'a>(
    input: Raw<'a>,
    side: Side,
    shape: Shape,
    emit: &mut impl FnMut(Row<'a>) -> Result<()>,
) -> Result<()> {
    let mut push = |p, q, count| {
        emit(Row {
            side,
            price: number(p)?,
            quantity: q,
            count,
        })
    };
    use Size::*;
    match shape {
        Shape::Object(decimal_sizes) => {
            for Record(obj) in from_str::<Vec<Record<Obj>>>(input.get())? {
                check(!decimal_sizes || obj.s.get().starts_with('"'))?;
                push(obj.p, Single(number(obj.s)?), None)?;
            }
        }
        Shape::Pair => {
            for [p, q] in from_str::<Vec<[Raw; 2]>>(input.get())? {
                push(p, Single(number(q)?), None)?;
            }
        }
        Shape::Split | Shape::CountFull => {
            for [p, q, r] in from_str::<Vec<[Raw; 3]>>(input.get())? {
                if matches!(shape, Shape::Split) {
                    push(
                        p,
                        Split {
                            organic: number(q)?,
                            rpi: number(r)?,
                        },
                        None,
                    )?;
                } else {
                    push(p, Single(number(q)?), Some(uint(r)?))?;
                }
            }
        }
        Shape::Count | Shape::Total => {
            for [p, q, r, n] in from_str::<Vec<[Raw; 4]>>(input.get())? {
                let quantity = if matches!(shape, Shape::Total) {
                    Consolidated {
                        total: number(q)?,
                        organic: number(r)?,
                    }
                } else {
                    check(uint(r)? == 0)?;
                    Single(number(q)?)
                };
                push(p, quantity, Some(uint(n)?))?;
            }
        }
    }
    Ok(())
}

impl<'a> Decoder<'a> {
    pub(super) fn json(
        &self,
        meta: &mut Metadata<'a>,
        mut emit: impl FnMut(Row<'a>) -> Result<()>,
    ) -> Result<()> {
        use Exchange::*;
        let r = self.route;
        let spot = r.market == Market::Spot;
        let (body, shape, long) = match r.exchange {
            Binance => self.binance(meta)?,
            GateIo if r.rest => {
                let b = from_slice::<Record<Body>>(meta.bytes)?.0;
                check(
                    b.contract.is_none_or(|s| !spot && s == r.symbol)
                        && b.currency_pair.is_none_or(|s| spot && s == r.symbol)
                        && b.s.is_none_or(|s| s == r.symbol)
                        && b.symbol.is_none_or(|s| s == r.symbol),
                )?;
                meta.sequence.last = Some(b.id.ok_or(Error::Message)?.into());
                let (t, s) = if spot {
                    (ms(b.update)?, ms(b.current)?)
                } else {
                    (
                        b.update_us.map(Timestamp::Micros),
                        b.current_us.map(Timestamp::Micros),
                    )
                };
                meta.engine = t;
                meta.service = s;
                check(t.is_some() && s.is_some())?;
                (
                    b,
                    if spot {
                        Shape::Pair
                    } else {
                        Shape::Object(self.gate_decimal_sizes)
                    },
                    true,
                )
            }
            _ => {
                let e = from_slice::<Record<Envelope>>(meta.bytes)?.0;
                check(e.error.is_none() && e.op.is_none() && e.success.is_none())?;
                check(e.data.is_some() != e.result.is_some())?;
                if !r.rest {
                    check(e.code.is_none() && e.ret_code.is_none())?;
                }
                match r.exchange {
                    GateIo => self.gate(meta, e)?,
                    Bybit => {
                        let b = if r.rest {
                            check(e.ret_code == Some(0) && e.code.is_none())?;
                            e.result.ok_or(Error::Message)?
                        } else {
                            check(e.topic == Some(&self.channel) && e.event.is_none())?;
                            meta.kind = match e.kind {
                                Some("snapshot") if r.depth == Some(1) => Kind::Observation,
                                Some("snapshot") => Kind::Snapshot,
                                Some("delta") if r.depth != Some(1) => Kind::Absolute,
                                _ => return Err(Error::Message),
                            };
                            from_str::<Record<Body>>(e.data.ok_or(Error::Message)?.get())?.0
                        };
                        check(b.s == Some(r.symbol))?;
                        meta.engine = ms(if r.rest { b.cts } else { e.cts })?;
                        meta.service = ms(if r.rest { b.ts } else { e.ts })?;
                        check(meta.service.is_some())?;
                        meta.sequence.last = Some(required(b.u)?.into());
                        if meta.sequence.last == Some(1)
                            && meta.kind == Kind::Absolute
                            && r.name != "orderbook.full"
                        {
                            meta.kind = Kind::Snapshot;
                        }
                        meta.cross_sequence = Some(required(b.seq)?);
                        (
                            b,
                            if r.name == "orderbook.rpi" {
                                Shape::Split
                            } else {
                                Shape::Pair
                            },
                            false,
                        )
                    }
                    Okx | Bitget => {
                        let okx = r.exchange == Okx;
                        let raw = e.data.ok_or(Error::Message)?.get();
                        let b: Body = if r.rest && !okx {
                            from_str::<Record<Body>>(raw)?.0
                        } else {
                            let [Record(book)] = from_str::<[Record<Body>; 1]>(raw)?;
                            book
                        };
                        if r.rest {
                            check(e.code == Some(if okx { "0" } else { "00000" }))?;
                            meta.service = e.request_time.map(Timestamp::Millis);
                        } else {
                            check(e.event.is_none())?;
                            let arg = e.arg.ok_or(Error::Message)?;
                            if okx {
                                check(
                                    arg.channel == Some(r.name) && arg.instrument == Some(r.symbol),
                                )?;
                            } else {
                                check(
                                    arg.topic == Some(r.name)
                                        && arg.symbol == Some(r.symbol)
                                        && arg.product == r.product,
                                )?;
                            }
                            meta.service = ms(e.ts)?;
                            let limited = matches!(
                                r.name,
                                "books1" | "books5" | "rpi-books1" | "rpi-books5" | "rpi-books50"
                            );
                            meta.kind = match e.action {
                                Some("snapshot") if limited => Kind::Observation,
                                None if okx && limited => Kind::Observation,
                                Some("snapshot") => Kind::Snapshot,
                                Some("update") if !limited => Kind::Absolute,
                                _ => return Err(Error::Message),
                            };
                        }
                        check(
                            b.instrument.is_none_or(|s| s == r.symbol)
                                && b.symbol.is_none_or(|s| s == r.symbol),
                        )?;
                        meta.engine = Some(Timestamp::Millis(required(b.ts)?));
                        meta.max_depth = b.maxdepth.map(uint).transpose()?;
                        meta.checksum = b.checksum;
                        if okx {
                            meta.sequence.last = Some(required(b.seq_id)?.into());
                            meta.sequence.previous = b.prev.map(i128::from);
                            if !r.rest && r.name != "books5" {
                                check(b.prev.is_some_and(|v| v >= -1))?;
                            }
                        } else if !r.rest {
                            meta.sequence.last = Some(required(b.seq)?.into());
                            meta.sequence.previous = if meta.kind == Kind::Observation {
                                b.pseq.map(uint).transpose()?.map(i128::from)
                            } else {
                                Some(required(b.pseq)?.into())
                            };
                        }
                        let shape = match r.name {
                            "books-rpi" => Shape::Total,
                            "books-full" => Shape::CountFull,
                            _ if okx => Shape::Count,
                            n if n.starts_with("rpi-") => Shape::Split,
                            _ => Shape::Pair,
                        };
                        (b, shape, okx)
                    }
                    Binance => return Err(Error::Route),
                }
            }
        };
        let (asks, bids) = if long {
            check(body.a.is_none() && body.b.is_none())?;
            (body.asks, body.bids)
        } else {
            check(body.asks.is_none() && body.bids.is_none())?;
            (body.a, body.b)
        };
        if !(r.exchange == GateIo
            && matches!(r.name, "obu" | "rpi_obu")
            && meta.kind == Kind::Absolute)
        {
            check(asks.is_some() && bids.is_some())?;
        }
        let mut sides = [(Side::Ask, asks), (Side::Bid, bids)];
        if let (Some(a), Some(b)) = (asks, bids)
            && b.get().as_ptr() < a.get().as_ptr()
        {
            sides.swap(0, 1);
        }
        for (side, raw) in sides {
            if let Some(raw) = raw {
                levels(raw, side, shape, &mut emit)?;
            }
        }
        Ok(())
    }

    fn gate(&self, meta: &mut Metadata<'a>, e: Envelope<'a>) -> Result<(Body<'a>, Shape, bool)> {
        let r = self.route;
        let spot = r.market == Market::Spot;
        let obu = matches!(r.name, "obu" | "rpi_obu");
        let image = matches!(r.name, "order_book" | "rpi_order_book");
        check(
            e.channel == Some(&self.channel)
                && (matches!(e.event, Some("all" | "update")) || obu && e.event.is_none()),
        )?;
        let b = e.result.ok_or(Error::Message)?;
        meta.service = e
            .time_us
            .map(Timestamp::Micros)
            .or_else(|| e.time_ms.map(Timestamp::Millis));
        meta.engine = Some(match b.t_us {
            Some(t) => Timestamp::Micros(t),
            None => Timestamp::Millis(b.t.ok_or(Error::Message)?),
        });
        if image && !spot {
            check(b.contract == Some(r.symbol))?;
        } else {
            check(b.s == Some(&self.symbol))?;
        }
        if !obu {
            check(Some(required(b.l)?) == r.depth.map(u64::from))?;
        }
        if image {
            meta.kind = if spot || r.name == "rpi_order_book" {
                Kind::Observation
            } else if e.event == Some("all") {
                Kind::Snapshot
            } else {
                Kind::Absolute
            };
            meta.sequence.last = Some(
                if spot {
                    required(b.last)?
                } else {
                    b.id.ok_or(Error::Message)?
                }
                .into(),
            );
        } else {
            meta.kind = if b.full == Some(true) || e.event == Some("all") {
                Kind::Snapshot
            } else {
                Kind::Absolute
            };
            meta.sequence.last = Some(required(b.u)?.into());
            meta.sequence.first = b.first.map(uint).transpose()?.map(i128::from);
            if meta.kind == Kind::Absolute {
                check(meta.sequence.first.is_some())?;
            }
        }
        Ok((
            b,
            if !spot && !obu {
                Shape::Object(self.gate_decimal_sizes)
            } else {
                Shape::Pair
            },
            image,
        ))
    }

    fn binance(&self, meta: &mut Metadata<'a>) -> Result<(Body<'a>, Shape, bool)> {
        let r = self.route;
        let identity = |b: &Body<'_>| {
            check(
                b.s.is_none_or(|s| s == r.symbol)
                    && b.symbol.is_none_or(|s| s == r.symbol)
                    && b.ps.is_none_or(|ps| r.symbol.split('_').next() == Some(ps)),
            )?;
            check(b.st.is_none_or(|st| {
                matches!((st, r.market), (1, Market::Linear) | (2, Market::Inverse))
            }))
        };
        let mut b = from_slice::<Record<Body>>(meta.bytes)?.0;
        if let Some(stream) = b.stream {
            check(!r.rest && stream == self.channel)?;
            identity(&b)?;
            b = from_str::<Record<Body>>(b.data.ok_or(Error::Message)?.get())?.0;
        }
        check(b.stream.is_none() && b.data.is_none())?;
        let spot = r.market == Market::Spot;
        let partial = r.name == "partialDepth";
        let long = r.rest || partial && spot;
        identity(&b)?;
        if long {
            check(b.e.is_none())?;
            meta.sequence.last = Some(required(b.last)?.into());
        } else {
            check(b.s == Some(r.symbol) && b.e == Some("depthUpdate"))?;
            meta.sequence.first = Some(required(b.first)?.into());
            meta.sequence.last = Some(required(b.u)?.into());
            meta.sequence.previous = b.pu.map(uint).transpose()?.map(i128::from);
            check(spot || b.pu.is_some())?;
        }
        meta.service = b.event_time.map(Timestamp::Millis);
        meta.engine = b.transaction.map(Timestamp::Millis);
        check((long && spot) || meta.service.is_some())?;
        check(spot || meta.engine.is_some())?;
        meta.kind = if r.rest {
            Kind::Snapshot
        } else if partial {
            Kind::Observation
        } else {
            Kind::Absolute
        };
        Ok((b, Shape::Pair, long))
    }
}
