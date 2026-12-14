use super::*;
use marketforge_observations::{
    Decoder, Exchange, Field, Frame, Instrument, Liquidation, Market, Reporting, Route,
};

/// D12 rows have no verified stable identity. Route and validate the
/// actual instrument of every row before returning any observations.
pub struct LiquidationGate<'d> {
    route: Route<'d>,
    reporting: Reporting,
    gate: Gate<(), NoDeduplication, Unordered, ReportAndContinue>,
}

#[derive(Debug)]
pub struct Admitted<'a, P, Q> {
    pub instrument: Instrument<'a>,
    pub observation: Liquidation<'a, P, Q>,
    pub decision: Decision,
}

pub type Liquidations<'a, P, Q> = Vec<Admitted<'a, P, Q>>;

impl<'d> LiquidationGate<'d> {
    pub fn new(route: Route<'d>, generation: u64, limit: usize) -> Result<Self, Error> {
        use Exchange::*;
        use Reporting::*;
        if route.market == Market::Spot || route.sbe || route.symbol.is_empty() {
            return Err(Error::Domain);
        }
        let reporting = match (route.exchange, route.name, route.rest) {
            (Binance, "forceOrder", false) => LatestPerSymbolPerSecond,
            (Bitget, "liquidation", false) => LargestPerPositionPerSymbolPerSecond,
            (Bybit, "allLiquidation", false) => AllReported500Ms,
            (Okx, "liquidation-orders", false) | (GateIo, "liquidations-rest", true) => Bounded,
            (GateIo, "public_liquidates", false) => PublicOrder,
            _ => return Err(Error::Domain),
        };
        Ok(Self {
            route,
            reporting,
            gate: Gate::new(
                (),
                Contract {
                    identity: Kind::Anonymous,
                    sequence: Sequence::None,
                    recovery: false,
                },
                generation,
                limit,
                NoDeduplication,
                Unordered,
                ReportAndContinue,
            )?,
        })
    }
    pub fn reconnect(&mut self, generation: u64) -> Result<(), Error> {
        self.gate.reconnect(generation)
    }
    pub fn admit<'a, P: Decoder, Q: Decoder>(
        &self,
        generation: u64,
        frame: &Frame<'a>,
        kind: Field,
        price: &P,
        quantity: &Q,
        resolve: impl Fn(&str) -> Option<Instrument<'a>>,
    ) -> Result<Liquidations<'a, P::Output, Q::Output>, Error> {
        self.gate.check(&(), generation, frame.rows.len())?;
        if self.route != frame.route {
            return Err(Error::Domain);
        }
        frame
            .rows
            .iter()
            .map(|row| {
                let instrument = resolve(row.symbol).ok_or(Error::Domain)?;
                let product_wide = matches!(
                    (self.route.exchange, self.route.symbol),
                    (Exchange::Bitget, "*") | (Exchange::Okx, "SWAP" | "FUTURES")
                );
                if self.route != row.route
                    || (!product_wide && self.route.symbol != row.symbol)
                    || row.symbol.is_empty()
                    || row.symbol == "*"
                    || instrument.exchange != self.route.exchange
                    || instrument.symbol != row.symbol
                    || instrument.market == Market::Spot
                    || !instrument.valid_contract()
                    || (self.route.exchange != Exchange::Okx
                        && instrument.market != self.route.market)
                    || row.reporting != Some(self.reporting)
                {
                    return Err(Error::Domain);
                }
                Ok(Admitted {
                    instrument,
                    observation: row
                        .liquidation(kind, price, quantity)
                        .map_err(|_| Error::Content)?,
                    decision: Decision {
                        evidence: Evidence {
                            membership: Membership::Unidentified,
                            order: Order::Unverified,
                        },
                        action: Action::Accept,
                    },
                })
            })
            .collect()
    }
}
