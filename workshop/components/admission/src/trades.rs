use super::*;
use marketforge_numerical::{Decimal, DecimalDecoder, Domain};
use marketforge_trades::{
    Feed, Group, Id, Market, Route,
    normalize::{
        Converted, Denomination, Destination, Details, Execution, Field, Instrument, Metadata,
        Native, Output, Quantity, Settings, Side,
    },
};

/// Raw and combined envelopes of the same stream share identity history.
/// REST pages keep their distinct route and do not inherit stream ordering.
fn canonical(feed: Feed) -> Feed {
    match feed {
        Feed::BinanceCombinedTrade => Feed::BinanceTrade,
        Feed::BinanceCombinedAggregate => Feed::BinanceAggregate,
        other => other,
    }
}

fn contract(route: Route<'_>) -> Contract {
    use Feed::*;
    let (identity, sequence) = match route.feed {
        BinanceTrade
        | BinanceAggregate
        | BinanceCombinedTrade
        | BinanceCombinedAggregate
        | BinanceRecent
        | BinanceHistorical
        | BinanceAggregates => (Kind::Numeric, Sequence::None),
        GateTrades if route.market == Market::Spot => (Kind::OrderedNumeric, Sequence::MarketRange),
        BybitTrade | OkxTrades => (Kind::Arbitrary, Sequence::Cross),
        GateTrades | BitgetTrade | BitgetUsdcTrade | GateRecent | GateHistorical | BitgetRecent
        | BitgetHistorical | BybitRecent | OkxRecent | OkxHistorical | OkxAll => {
            (Kind::Arbitrary, Sequence::None)
        }
    };
    Contract {
        identity,
        sequence,
        recovery: false,
    }
}

pub struct TradeGate<'d, H, O, R> {
    feed: Feed,
    instrument: Instrument<'d>,
    gate: Gate<(), H, O, R>,
}

impl<'d, H: History, O: OrderPolicy, R: Response> TradeGate<'d, H, O, R> {
    pub fn new(
        route: Route<'d>,
        instrument: Instrument<'d>,
        generation: u64,
        limit: usize,
        history: H,
        ordering: O,
        response: R,
    ) -> Result<Self, Error> {
        let d = DecimalDecoder::new(Domain::Signed);
        Settings::new(route, instrument, d, Native(d)).map_err(|_| Error::Domain)?;
        Ok(Self {
            feed: canonical(route.feed),
            instrument,
            gate: Gate::new(
                (),
                contract(route),
                generation,
                limit,
                history,
                ordering,
                response,
            )?,
        })
    }

    pub fn reconnect(&mut self, generation: u64) -> Result<(), Error> {
        self.gate.reconnect(generation)
    }
    pub fn resume(&mut self, generation: u64) -> Result<(), Error> {
        self.gate.resume(generation)
    }

    fn validate<'a, P: Field, Q: Quantity, M: Metadata<'a>>(
        &self,
        batch: &Output<'a, P, Q, M>,
    ) -> Result<(), Error> {
        if self.feed != canonical(batch.settings().route().feed)
            || self.instrument != batch.settings().instrument()
        {
            return Err(Error::Domain);
        }
        Ok(())
    }

    pub fn admit<'a, P: Field, Q: Quantity>(
        &mut self,
        generation: u64,
        batch: &Output<'a, P, Q, Details<'a>>,
    ) -> Result<Vec<Decision>, Error>
    where
        H::Proof: TradeProof<P, Q>,
    {
        self.validate(batch)?;
        let route = batch.settings().route();
        let limit = self.gate.history.max_bytes();
        self.gate.admit(
            &(),
            generation,
            batch.frame().trades.iter().map(|row| {
                let details = row.metadata;
                let market_id = || match details.related_id {
                    Some(Id::Number(n)) => Ok(n),
                    _ => Err(Error::Identity),
                };
                let identity = if route.feed == Feed::GateTrades && route.market == Market::Spot {
                    Identity::Number(market_id()?)
                } else {
                    match details.id {
                        Id::Number(id) => Identity::Number(id),
                        Id::Text(id)
                            if matches!(
                                route.feed,
                                Feed::BitgetTrade | Feed::BitgetUsdcTrade | Feed::GateTrades
                            ) =>
                        {
                            // SBE carries u64. Only canonical decimal tokens can
                            // denote the same ID. Preserve opaque strings intact.
                            if id.is_empty() || id.len() > limit {
                                return Err(Error::Identity);
                            }
                            match id.parse::<u64>() {
                                Ok(n)
                                    if !id.starts_with('+')
                                        && (id == "0" || !id.starts_with('0')) =>
                                {
                                    Identity::Number(n)
                                }
                                _ => Identity::Text(id),
                            }
                        }
                        Id::Text(id) => Identity::Text(id),
                    }
                };
                let sequence = match O::REQUIRED {
                    Sequence::Cross => details.sequence.map(|n| (n, n)),
                    Sequence::MarketRange => {
                        let end = market_id()?;
                        match row.group {
                            Group::Gate { range: Some(range) } => {
                                let (a, b) = range.split_once('-').ok_or(Error::Sequence)?;
                                let first = a.parse().map_err(|_| Error::Sequence)?;
                                if b.parse::<u64>() != Ok(end) {
                                    return Err(Error::Sequence);
                                }
                                Some((first, end))
                            }
                            Group::Gate { range: None } => Some((end, end)),
                            _ => return Err(Error::Sequence),
                        }
                    }
                    _ => None,
                };
                Ok(Candidate {
                    identity,
                    sequence,
                    proof: H::Proof::project(batch.settings(), row, limit)?,
                })
            }),
        )
    }
}

impl TradeGate<'_, NoDeduplication, Unordered, ReportAndContinue> {
    /// Allocation-free, including normalized rows with statically omitted IDs.
    pub fn check<'a, P: Field, Q: Quantity, M: Metadata<'a>>(
        &self,
        generation: u64,
        batch: &Output<'a, P, Q, M>,
    ) -> Result<(), Error> {
        self.validate(batch)?;
        self.gate.check(&(), generation, batch.frame().trades.len())
    }
}

pub trait TradeProof<P: Field, Q: Quantity>: Sized {
    fn project<'a>(
        settings: &Settings<'a, P, Q, Details<'a>>,
        row: &Execution<'a, P::Output, Q::Output, Details<'a>>,
        limit: usize,
    ) -> Result<Self, Error>;
}
impl<P: Field, Q: Quantity> TradeProof<P, Q> for () {
    fn project<'a>(
        _: &Settings<'a, P, Q, Details<'a>>,
        _: &Execution<'a, P::Output, Q::Output, Details<'a>>,
        _: usize,
    ) -> Result<Self, Error> {
        Ok(())
    }
}

#[derive(Debug, Eq, PartialEq)]
enum GroupEvidence {
    Individual,
    Binance(u64, u64),
    Okx(u64),
    Gate(Option<Box<str>>),
}

/// Exact normalized execution evidence. Transmission and cross-sequence
/// metadata are deliberately excluded from financial comparison.
#[derive(Debug, Eq, PartialEq)]
pub struct TradeContent {
    side: Side,
    event_ns: i128,
    price: Decimal,
    quantity: Decimal,
    unit: Denomination,
    group: GroupEvidence,
    rpi: Option<bool>,
    block: Option<bool>,
    source: Option<Box<str>>,
    non_rpi_quantity: Option<Box<str>>,
    related: Option<Identity<Box<str>>>,
}
pub trait Comparable: Quantity {
    fn exact(
        self,
        value: Self::Output,
        native: Denomination,
    ) -> Result<(Denomination, Decimal), Error>;
}
impl<D: Field> Comparable for Native<D> {
    fn exact(
        self,
        v: Self::Output,
        native: Denomination,
    ) -> Result<(Denomination, Decimal), Error> {
        Ok((native, self.0.decimal(v).map_err(|_| Error::Content)?))
    }
}
impl<D: Field> Comparable for Converted<Destination<D>> {
    fn exact(self, v: Self::Output, _: Denomination) -> Result<(Denomination, Decimal), Error> {
        let Destination(unit, d) = self.0;
        Ok((unit, d.decimal(v).map_err(|_| Error::Content)?))
    }
}
impl<P: Field, Q: Comparable<Output: Copy>> TradeProof<P, Q> for TradeContent {
    fn project<'a>(
        settings: &Settings<'a, P, Q, Details<'a>>,
        row: &Execution<'a, P::Output, Q::Output, Details<'a>>,
        limit: usize,
    ) -> Result<Self, Error> {
        let (p, q) = settings.fields();
        let (unit, quantity) = q.exact(row.quantity, settings.instrument().native)?;
        let own = |s: &str| {
            if s.len() > limit {
                Err(Error::Limit)
            } else {
                Ok(Box::<str>::from(s))
            }
        };
        let attributes = row.metadata.attributes;
        let related = if settings.route().feed == Feed::GateTrades
            && settings.route().market == Market::Spot
        {
            Some(row.metadata.id)
        } else {
            row.metadata.related_id
        };
        Ok(Self {
            side: row.side,
            event_ns: row.event_ns,
            price: p.decimal(row.price).map_err(|_| Error::Content)?,
            quantity,
            unit,
            group: match row.group {
                Group::Individual => GroupEvidence::Individual,
                Group::Binance { first, last } => GroupEvidence::Binance(first, last),
                Group::Okx { count, .. } => GroupEvidence::Okx(count),
                Group::Gate { range } => GroupEvidence::Gate(range.map(own).transpose()?),
            },
            rpi: attributes.rpi,
            block: attributes.block,
            source: attributes.source.map(own).transpose()?,
            non_rpi_quantity: attributes.non_rpi_quantity.map(own).transpose()?,
            related: match related {
                Some(Id::Number(n)) => Some(Identity::Number(n)),
                Some(Id::Text(s)) => Some(Identity::Text(own(s)?)),
                None => None,
            },
        })
    }
}
