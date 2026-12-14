use super::*;
use marketforge_sdk::subscription::Classify;

/// Borrow one parsed envelope or original SBE bytes. Heartbeat policies can
/// examine the same Value. No reserialization or secondary JSON parse.
#[derive(Clone, Copy, Debug)]
pub enum Frame<'a> {
    Json(&'a Value),
    Binary(&'a [u8]),
}
/// Native envelope fields used across records. Times retain native units and
/// types. Missing fields are distinct from explicit nulls.
#[derive(Clone, Copy, Debug)]
pub enum JsonHeader<'a> {
    Binance {
        stream: Option<&'a Value>,
        event: &'a str,
        event_time: Option<&'a Value>,
    },
    Bybit {
        topic: &'a str,
        kind: &'a str,
        ts: Option<&'a Value>,
        cts: Option<&'a Value>,
        cs: Option<&'a Value>,
    },
    Gate {
        channel: &'a str,
        event: Option<&'a Value>,
        time: Option<&'a Value>,
        time_ms: Option<&'a Value>,
    },
    Argument {
        arg: &'a Value,
        action: Option<&'a Value>,
        ts: Option<&'a Value>,
    },
}

/// The complete borrowed frame and fields extracted once before fan-out.
#[derive(Clone, Copy, Debug)]
pub enum Metadata<'a> {
    Json {
        envelope: &'a Value,
        header: JsonHeader<'a>,
    },
    Sbe {
        bytes: &'a [u8],
        root: &'a [u8],
        schema_id: u16,
        version: u16,
        template: u16,
        /// Gate channel and common instrument or stream, when frame-wide.
        channel: Option<&'a str>,
        symbol: Option<&'a str>,
        timestamps: Timestamps,
        exponents: Option<Exponents>,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct Hit<'a> {
    /// Original selection ordinal, including while its acknowledgment is pending.
    pub index: usize,
    /// Observation position in the frame. A depth image is one observation.
    pub ordinal: usize,
    pub metadata: Metadata<'a>,
    /// JSON record, SBE trade/ticker group entry, or complete binary book.
    pub observation: Frame<'a>,
}
impl<V: Venue, const N: usize> Plan<V, N> {
    #[inline]
    pub(super) fn identify(&self, matches: impl Fn(&Binding) -> bool) -> Result<usize, Error> {
        if N == 1 {
            if matches(&self.bindings[0]) {
                Ok(0)
            } else {
                Err(Error::Unexpected)
            }
        } else {
            self.bindings
                .iter()
                .position(matches)
                .ok_or(Error::Unexpected)
        }
    }

    fn binance<'a>(&self, envelope: &'a Value) -> Result<Hit<'a>, Error> {
        let combined = self.config.url && N > 1;
        let stream = envelope.get("stream");
        if combined != stream.is_some() {
            return Err(Error::Unexpected);
        }
        let record = if combined {
            &envelope["data"]
        } else {
            envelope
        };
        let event = match record.get("e") {
            Some(e) if e == "partialDepth" => return Err(Error::Malformed),
            Some(e) => e.as_str().ok_or(Error::Malformed)?,
            None if self.market == Market::Spot
                && record["lastUpdateId"].is_u64()
                && record["asks"].is_array()
                && record["bids"].is_array() =>
            {
                "partialDepth"
            }
            None if self.market == Market::Spot
                && record["u"].is_u64()
                && record["b"].is_string()
                && record["a"].is_string() =>
            {
                "bookTicker"
            }
            _ => return Err(Error::Malformed),
        };
        let row = if event == "forceOrder" {
            &record["o"]
        } else {
            record
        };
        let symbol = row.get("s");
        let pair = record.get("ps");
        let market = record.get("st");
        let index = self.identify(|b| {
            if stream.is_some_and(|s| s != &b.key) {
                return false;
            }
            if event == "partialDepth" {
                return b.name == "partialDepth" && symbol.is_none_or(|s| s == &b.symbol);
            }
            if b.name == "partialDepth" && self.market == Market::Spot {
                return false;
            }
            b.binance_event() == event
                && symbol.is_some_and(|s| s == &b.symbol)
                && pair.is_none_or(|ps| ps == b.symbol.split('_').next().unwrap_or_default())
                && market.is_none_or(|st| match self.market {
                    Market::Spot => false,
                    Market::Linear => st == 1,
                    Market::Inverse => st == 2,
                })
        })?;
        Ok(Hit {
            index,
            ordinal: 0,
            metadata: Metadata::Json {
                envelope,
                header: JsonHeader::Binance {
                    stream,
                    event,
                    event_time: record.get("E"),
                },
            },
            observation: Frame::Json(record),
        })
    }

    fn gate_route<'a>(&self, channel: &'a str, event: Option<&Value>) -> Result<Route<'a>, Error> {
        let name = channel.split_once('.').ok_or(Error::Malformed)?.1;
        let obu = matches!(name, "obu" | "rpi_obu");
        if !(matches!(event.and_then(Value::as_str), Some("update" | "all"))
            || obu && event.is_none())
        {
            return Err(Error::Malformed);
        }
        let field = match name {
            "book_ticker" | "obu" | "rpi_obu" | "order_book_update" => "s",
            "order_book" | "rpi_order_book" if self.market == Market::Spot => "s",
            _ if self.market == Market::Spot => "currency_pair",
            _ => "contract",
        };
        Ok(Route::Gate {
            channel,
            obu,
            field,
        })
    }

    fn route_record(&self, route: Route<'_>, row: &Value) -> Result<usize, Error> {
        match route {
            Route::Fixed(index) => {
                let b = &self.bindings[index];
                let key = match V::EXCHANGE {
                    Exchange::Bybit if b.name != "tickers" => "s",
                    Exchange::Okx if b.name == "liquidation-orders" => {
                        if row["instId"].as_str().is_none_or(|id| id.is_empty())
                            || !row["instType"].is_string()
                            || !row["details"].as_array().is_some_and(|items| {
                                !items.is_empty() && items.iter().all(Value::is_object)
                            })
                        {
                            return Err(Error::Malformed);
                        }
                        "instType"
                    }
                    Exchange::Okx => "instId",
                    _ => "symbol",
                };
                if b.symbol != "*" && row.get(key).is_some_and(|id| id != &b.symbol) {
                    return Err(Error::Unexpected);
                }
                if b.name == "liquidation"
                    && row["symbol"]
                        .as_str()
                        .is_none_or(|s| s.is_empty() || s == "*")
                {
                    return Err(Error::Malformed);
                }
                Ok(index)
            }
            Route::Gate {
                channel,
                obu,
                field,
            } => {
                let symbol = row[field].as_str().ok_or(Error::Malformed)?;
                self.identify(|b| {
                    if b.key != channel {
                        return false;
                    }
                    if obu {
                        return b.argument[0] == symbol;
                    }
                    b.symbol == symbol
                        && row.get("l").is_none_or(|level| {
                            let level = level
                                .as_str()
                                .and_then(|l| l.parse().ok())
                                .or_else(|| level.as_u64().and_then(|l| u16::try_from(l).ok()));
                            level.is_some() && level == b.depth
                        })
                })
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Route<'a> {
    Fixed(usize),
    Gate {
        channel: &'a str,
        obu: bool,
        field: &'static str,
    },
}

impl<V: Venue, const N: usize> Classify for Plan<V, N> {
    type Frame<'a> = Frame<'a>;
    type Observation<'a> = Hit<'a>;
    type Error = Error;
    fn classify<'a>(&self, frame: Frame<'a>, mut emit: impl FnMut(Hit<'a>)) -> Result<(), Error> {
        let value = match (frame, self.encoding) {
            (Frame::Json(v), Encoding::Json) => v,
            (Frame::Binary(data), Encoding::Sbe { schema_id, version }) => {
                return self.sbe(data, schema_id, version, emit);
            }
            _ => return Err(Error::Encoding),
        };
        if !value.is_object() {
            return Err(Error::Malformed);
        }
        let (route, body, header) = match V::EXCHANGE {
            Exchange::Binance => {
                emit(self.binance(value)?);
                return Ok(());
            }
            Exchange::GateIo => {
                let channel = value["channel"].as_str().ok_or(Error::Malformed)?;
                let event = value.get("event");
                (
                    self.gate_route(channel, event)?,
                    &value["result"],
                    JsonHeader::Gate {
                        channel,
                        event,
                        time: value.get("time"),
                        time_ms: value.get("time_ms"),
                    },
                )
            }
            Exchange::Bybit => {
                let Some(kind @ ("snapshot" | "delta")) = value["type"].as_str() else {
                    return Err(Error::Malformed);
                };
                let topic = value["topic"].as_str().ok_or(Error::Malformed)?;
                (
                    Route::Fixed(self.identify(|b| topic == b.key)?),
                    &value["data"],
                    JsonHeader::Bybit {
                        topic,
                        kind,
                        ts: value.get("ts"),
                        cts: value.get("cts"),
                        cs: value.get("cs"),
                    },
                )
            }
            Exchange::Bitget | Exchange::Okx => {
                if value.get("event").is_some() {
                    return Err(Error::Unexpected);
                }
                let arg = &value["arg"];
                (
                    Route::Fixed(self.identify(control::matches_arg::<V>(arg))?),
                    &value["data"],
                    JsonHeader::Argument {
                        arg,
                        action: value.get("action"),
                        ts: value.get("ts"),
                    },
                )
            }
        };
        let metadata = Metadata::Json {
            envelope: value,
            header,
        };
        let rows = match body {
            Value::Array(rows) if !rows.is_empty() => rows.as_slice(),
            Value::Object(_) => std::slice::from_ref(body),
            _ => return Err(Error::Malformed),
        };
        for (ordinal, row) in rows.iter().enumerate() {
            if !row.is_object() {
                return Err(Error::Malformed);
            }
            let index = self.route_record(route, row)?;
            emit(Hit {
                index,
                ordinal,
                metadata,
                observation: Frame::Json(row),
            });
        }
        Ok(())
    }
}
