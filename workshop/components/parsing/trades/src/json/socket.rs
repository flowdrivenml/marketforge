//! Single-pass trade-or-control inspection. Only controls are projected to
//! B04/B05 JSON values. Financial records use the original typed C02 rows.
use super::*;
use crate::normalize::{Details, Exchange, Field, Output, Quantity, Settings};
use serde::de::{MapAccess, SeqAccess, Visitor, value::MapAccessDeserializer};
use serde_json::{Value, json};

type Result<T> = std::result::Result<T, Error>;

// Serde's derived struct decoder also accepts positional arrays. Native
// envelopes, argument objects and each record require named JSON fields.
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

fn envelope<'a, T: Deserialize<'a>>(bytes: &'a [u8]) -> Result<T> {
    Ok(from_slice::<Record<T>>(bytes)?.0)
}

fn argument<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> std::result::Result<Option<Argument<'de>>, D::Error> {
    Record::deserialize(d).map(|arg| Some(arg.0))
}

fn records<'de, T: Deserialize<'de>, D: serde::Deserializer<'de>>(
    d: D,
) -> std::result::Result<Option<Vec<T>>, D::Error> {
    struct Rows<T>(std::marker::PhantomData<T>);
    impl<'de, T: Deserialize<'de>> Visitor<'de> for Rows<T> {
        type Value = Vec<T>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("an array of trade objects")
        }
        fn visit_seq<S: SeqAccess<'de>>(self, seq: S) -> std::result::Result<Vec<T>, S::Error> {
            read_rows(seq)
        }
    }
    d.deserialize_seq(Rows(std::marker::PhantomData)).map(Some)
}

fn read_rows<'de, T: Deserialize<'de>, S: SeqAccess<'de>>(
    mut seq: S,
) -> std::result::Result<Vec<T>, S::Error> {
    let mut rows = vec![];
    while let Some(Record(row)) = seq.next_element()? {
        rows.push(row);
    }
    Ok(rows)
}

/// Preserve a present null (notably Binance success) and reject duplicate
/// control keys through the derived struct deserializer.
fn present<'de, T: Deserialize<'de>, D: serde::Deserializer<'de>>(
    d: D,
) -> std::result::Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

#[derive(Deserialize)]
#[serde(bound(deserialize = "T: Deserialize<'de>"))]
struct Operation<'a, T> {
    topic: Option<&'a str>,
    r#type: Option<&'a str>,
    action: Option<&'a str>,
    #[serde(borrow, default, deserialize_with = "argument")]
    arg: Option<Argument<'a>>,
    ts: Option<u64>,
    #[serde(default, deserialize_with = "records")]
    data: Option<Vec<T>>,
    #[serde(default, deserialize_with = "present")]
    code: Option<Value>,
    #[serde(default, deserialize_with = "present")]
    event: Option<&'a str>,
    id: Option<&'a str>,
    #[serde(default, deserialize_with = "present")]
    op: Option<&'a str>,
    #[serde(default, deserialize_with = "present")]
    success: Option<bool>,
    ret_msg: Option<&'a str>,
    #[serde(default, deserialize_with = "present")]
    req_id: Option<&'a str>,
    #[serde(
        default,
        alias = "retCode",
        alias = "error",
        deserialize_with = "reject_control"
    )]
    _error: (),
}

#[derive(Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Argument<'a> {
    topic: Option<&'a str>,
    symbol: Option<&'a str>,
    inst_type: Option<&'a str>,
    inst_id: Option<&'a str>,
    channel: Option<&'a str>,
}

impl<T> Operation<'_, T> {
    fn control(&self) -> Result<Option<Value>> {
        if self.event.is_none()
            && self.op.is_none()
            && self.success.is_none()
            && self.code.is_none()
        {
            require(self.id.is_none() && self.ret_msg.is_none() && self.req_id.is_none())?;
            return Ok(None);
        }
        require(
            self.data.is_none()
                && self.topic.is_none()
                && self.action.is_none()
                && self.r#type.is_none(),
        )?;
        let mut v = json!({});
        if let Some(event) = self.event {
            require(
                self.op.is_none()
                    && self.success.is_none()
                    && self.req_id.is_none()
                    && self.ret_msg.is_none(),
            )?;
            v["event"] = json!(event);
            v["id"] = json!(self.id);
            if let Some(arg) = &self.arg {
                v["arg"] = json!(arg);
            }
            if let Some(code) = &self.code {
                v["code"] = code.clone();
            }
        } else {
            require(self.code.is_none() && self.arg.is_none() && self.id.is_none())?;
            v["op"] = json!(self.op);
            v["success"] = json!(self.success);
            v["ret_msg"] = json!(self.ret_msg);
            if let Some(id) = self.req_id {
                v["req_id"] = json!(id);
            }
        }
        Ok(Some(v))
    }
}

#[derive(Deserialize)]
struct Stream<'a> {
    e: Option<&'a str>,
    s: Option<&'a str>,
    st: Option<u8>,
    ps: Option<&'a str>,
    #[serde(rename = "E")]
    sent: Option<u64>,
    t: Option<u64>,
    a: Option<u64>,
    f: Option<u64>,
    l: Option<u64>,
    p: Option<&'a str>,
    q: Option<&'a str>,
    nq: Option<&'a str>,
    m: Option<bool>,
    #[serde(rename = "T")]
    time: Option<u64>,
    id: Option<u64>,
    #[serde(default, deserialize_with = "present")]
    result: Option<Value>,
    #[serde(default, deserialize_with = "present")]
    code: Option<i64>,
    #[serde(
        default,
        alias = "stream",
        alias = "data",
        alias = "error",
        deserialize_with = "reject_control"
    )]
    _control: (),
}

#[derive(Deserialize)]
struct Channel<'a> {
    channel: &'a str,
    event: &'a str,
    time_ms: Option<u64>,
    id: Option<u64>,
    #[serde(default, deserialize_with = "present")]
    error: Option<Value>,
    #[serde(borrow)]
    result: Option<Body<'a>>,
}

enum Body<'a> {
    Status(&'a str),
    Spot(GateRow<'a>),
    Futures(Vec<GateRow<'a>>),
}

// Gate uses an object for both subscription status and spot updates, and
// an array for futures. Deserialize directly so RawValue keeps exact tokens.
#[derive(Deserialize)]
struct Object<'a> {
    status: Option<&'a str>,
    id_market: Option<u64>,
    #[serde(borrow)]
    id: Option<&'a RawValue>,
    price: Option<&'a str>,
    #[serde(borrow)]
    create_time: Option<&'a RawValue>,
    #[serde(borrow)]
    create_time_ms: Option<&'a RawValue>,
    currency_pair: Option<&'a str>,
    side: Option<&'a str>,
    amount: Option<&'a str>,
    range: Option<&'a str>,
    sequence_id: Option<&'a str>,
    #[serde(
        default,
        alias = "contract",
        alias = "size",
        deserialize_with = "reject_control"
    )]
    _control: (),
}

impl<'de: 'a, 'a> Deserialize<'de> for Body<'a> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        struct Read;
        impl<'de> Visitor<'de> for Read {
            type Value = Body<'de>;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("Gate trade rows or subscription status")
            }
            fn visit_seq<S: SeqAccess<'de>>(
                self,
                seq: S,
            ) -> std::result::Result<Self::Value, S::Error> {
                read_rows(seq).map(Body::Futures)
            }
            fn visit_map<M: MapAccess<'de>>(
                self,
                map: M,
            ) -> std::result::Result<Self::Value, M::Error> {
                use serde::de::Error;
                let r = Object::deserialize(MapAccessDeserializer::new(map))?;
                if let Some(status) = r.status {
                    if r.id.is_some()
                        || r.price.is_some()
                        || r.currency_pair.is_some()
                        || r.amount.is_some()
                    {
                        return Err(M::Error::custom("mixed status and data"));
                    }
                    return Ok(Body::Status(status));
                }
                Ok(Body::Spot(GateRow {
                    id_market: r.id_market,
                    id: r.id.ok_or_else(|| M::Error::missing_field("id"))?,
                    price: r.price.ok_or_else(|| M::Error::missing_field("price"))?,
                    create_time: r
                        .create_time
                        .ok_or_else(|| M::Error::missing_field("create_time"))?,
                    create_time_ms: r
                        .create_time_ms
                        .ok_or_else(|| M::Error::missing_field("create_time_ms"))?,
                    currency_pair: r.currency_pair,
                    contract: None,
                    side: r.side,
                    amount: r.amount,
                    size: None,
                    range: r.range,
                    sequence_id: r.sequence_id,
                }))
            }
        }
        d.deserialize_any(Read)
    }
}

fn required<T>(v: Option<T>) -> Result<T> {
    v.ok_or(Error::Identity)
}

pub(crate) fn inspect<
    'a,
    V: marketforge_subscription::Venue,
    P: Field,
    Q: Quantity,
    const N: usize,
>(
    settings: &[Settings<'a, P, Q>; N],
    bytes: &'a [u8],
    received_ns: i128,
) -> Result<crate::normalize::Packet<'a, P, Q>> {
    use crate::normalize::Packet;
    use Feed::*;
    let (feed, symbol, wire) = match V::EXCHANGE {
        Exchange::Binance => {
            let r: Stream = envelope(bytes)?;
            if r.result.is_some() || r.code.is_some() {
                require(
                    r.e.is_none()
                        && r.s.is_none()
                        && r.p.is_none()
                        && r.q.is_none()
                        && r.a.is_none()
                        && r.t.is_none()
                        && r.time.is_none()
                        && r.sent.is_none()
                        && r.m.is_none()
                        && r.st.is_none()
                        && r.ps.is_none()
                        && r.f.is_none()
                        && r.l.is_none()
                        && r.nq.is_none(),
                )?;
                let id = required(r.id)?;
                return Ok(Packet::Control(match (r.result, r.code) {
                    (Some(Value::Null), None) => json!({"result":null,"id":id}),
                    (None, Some(code)) => json!({"code":code,"id":id}),
                    _ => return Err(Error::Identity),
                }));
            }
            require(r.id.is_none())?;
            let feed = match r.e {
                Some("trade") => BinanceTrade,
                Some("aggTrade") => BinanceAggregate,
                _ => return Err(Error::Identity),
            };
            (
                feed,
                required(r.s)?,
                Wire::Binance(Binance {
                    e: r.e,
                    s: r.s,
                    st: r.st,
                    ps: r.ps,
                    sent: r.sent,
                    t: r.t,
                    a: r.a,
                    f: r.f,
                    l: r.l,
                    p: required(r.p)?,
                    q: required(r.q)?,
                    nq: r.nq,
                    m: required(r.m)?,
                    time: required(r.time)?,
                    _control: (),
                }),
            )
        }
        Exchange::Bybit => {
            let r: Operation<BybitRow> = envelope(bytes)?;
            if let Some(v) = r.control()? {
                return Ok(Packet::Control(v));
            }
            require(r.arg.is_none() && r.action.is_none())?;
            let topic = required(r.topic)?;
            (
                BybitTrade,
                required(topic.strip_prefix("publicTrade."))?,
                Wire::Bybit(Bybit {
                    topic,
                    ts: required(r.ts)?,
                    r#type: required(r.r#type)?,
                    data: required(r.data)?,
                    _control: (),
                }),
            )
        }
        Exchange::Bitget => {
            let r: Operation<BitgetRow> = envelope(bytes)?;
            require(
                r.arg
                    .as_ref()
                    .is_none_or(|a| a.inst_id.is_none() && a.channel.is_none()),
            )?;
            if let Some(v) = r.control()? {
                return Ok(Packet::Control(v));
            }
            require(r.topic.is_none() && r.r#type.is_none())?;
            let arg = required(r.arg)?;
            let symbol = required(arg.symbol)?;
            let inst_type = required(arg.inst_type)?;
            let feed = if inst_type == "usdc-futures" {
                BitgetUsdcTrade
            } else {
                BitgetTrade
            };
            (
                feed,
                symbol,
                Wire::Bitget(Bitget {
                    arg: BitgetArg {
                        symbol,
                        inst_type,
                        topic: required(arg.topic)?,
                    },
                    ts: required(r.ts)?,
                    action: required(r.action)?,
                    data: required(r.data)?,
                    _control: (),
                }),
            )
        }
        Exchange::Okx => {
            let r: Operation<OkxRow> = envelope(bytes)?;
            require(
                r.arg.as_ref().is_none_or(|a| {
                    a.topic.is_none() && a.symbol.is_none() && a.inst_type.is_none()
                }),
            )?;
            if let Some(v) = r.control()? {
                return Ok(Packet::Control(v));
            }
            require(r.topic.is_none() && r.action.is_none() && r.r#type.is_none())?;
            let arg = required(r.arg)?;
            let inst_id = required(arg.inst_id)?;
            let channel = required(arg.channel)?;
            let feed = if channel == "trades-all" {
                OkxAll
            } else {
                OkxTrades
            };
            (
                feed,
                inst_id,
                Wire::Okx(Page {
                    code: None,
                    request_time: None,
                    arg: Some(OkxArg { inst_id, channel }),
                    data: r.data,
                    _control: (),
                }),
            )
        }
        Exchange::GateIo => {
            let Channel {
                channel,
                event,
                time_ms,
                id,
                result,
                error,
            } = envelope(bytes)?;
            if event == "subscribe" {
                let status = match result {
                    Some(Body::Status(s)) => Some(s),
                    None => None,
                    _ => return Err(Error::Identity),
                };
                require(status != Some("success") || error.as_ref().is_none_or(Value::is_null))?;
                return Ok(Packet::Control(
                    json!({"channel":channel,"event":event,"id":id,"result":{"status":status},"error":error}),
                ));
            }
            require(id.is_none() && error.is_none())?;
            let time_ms = required(time_ms)?;
            match required(result)? {
                Body::Spot(r) => (
                    GateTrades,
                    required(r.currency_pair)?,
                    Wire::GateSpot(Gate {
                        channel,
                        event,
                        time_ms,
                        result: r,
                        _control: (),
                    }),
                ),
                Body::Futures(rows) => {
                    // Without X-Gate-Size-Decimal=1 the venue can truncate
                    // fractional contracts. Fail if the upgrade flag was ignored.
                    if rows
                        .iter()
                        .any(|r| r.size.is_none_or(|s| !s.get().starts_with('"')))
                    {
                        return Err(Error::Field("Gate decimal size string"));
                    }
                    (
                        GateTrades,
                        required(required(rows.first())?.contract)?,
                        Wire::GateFutures(Gate {
                            channel,
                            event,
                            time_ms,
                            result: rows,
                            _control: (),
                        }),
                    )
                }
                Body::Status(_) => return Err(Error::Identity),
            }
        }
    };
    let index = if N == 1 {
        0
    } else {
        let mut matches = settings.iter().enumerate().filter(|(_, s)| {
            let route = s.route();
            route.feed == feed && route.symbol == symbol
        });
        let (i, _) = required(matches.next())?;
        require(matches.next().is_none())?;
        i
    };
    let selected = settings[index].detailed();
    require(selected.route().feed == feed && selected.route().symbol == symbol)?;
    let (price, quantity) = selected.fields();
    let projection = project_wire(
        selected.route(),
        bytes,
        &price,
        &quantity.input(),
        |r| selected.project(r),
        Some(wire),
    )?;
    let batch: Output<_, _, Details> = selected.finish(projection, Some(received_ns))?;
    Ok(Packet::Data(index, batch))
}
