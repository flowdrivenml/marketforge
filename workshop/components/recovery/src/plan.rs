use super::*;
use marketforge_depth::Denomination::*;
use marketforge_depth_decoding::{Exchange::*, Instrument, Market::*, Selection};
use marketforge_integrity::Policy;

pub(super) struct Plan<'a> {
    pub ws: Decoder<'a>,
    pub rest: Decoder<'a>,
    pub weight: u16,
    pub url: String,
    pub gate_decimal_sizes: bool,
    pub path: &'static str,
}

fn weight(policy: Policy, name: &str, limit: u16) -> Result<u16, Error> {
    match (policy, name, limit) {
        (Policy::SpotRange, _, 1..=100) => Ok(5),
        (Policy::SpotRange, _, 101..=500) => Ok(25),
        (Policy::SpotRange, _, 501..=1000) => Ok(50),
        (Policy::SpotRange, _, 1001..=5000) => Ok(250),
        (Policy::FuturesRange, "depth", 5 | 10 | 20 | 50) => Ok(2),
        (Policy::FuturesRange, "depth", 100) => Ok(5),
        (Policy::FuturesRange, "depth", 500) => Ok(10),
        (Policy::FuturesRange, _, 1000) => Ok(20),
        (Policy::GateRange, _, _) | (Policy::BybitFull, _, 10_000) => Ok(1),
        _ => Err(Error::Route),
    }
}

impl<'a> Plan<'a> {
    pub fn new(
        catalog: &Catalog,
        instrument: Instrument<'a>,
        limit: u16,
        endpoint: Endpoint,
    ) -> Result<Self, Error> {
        let r = instrument.route;
        let policy = Policy::select(r).map_err(|_| Error::Route)?;
        let unit = match (r.exchange, r.market) {
            (_, Spot) => Base,
            (GateIo, _) | (Binance, Inverse) => Contracts,
            (Bybit, Inverse) => Quote,
            _ => Base,
        };
        if (instrument.native != Native && instrument.native != unit)
            || instrument
                .contract
                .is_some_and(|c| !matches!((r.market, c.unit), (Linear, Base) | (Inverse, Quote)))
        {
            return Err(Error::Units);
        }
        let ws = Decoder::websocket(
            catalog,
            r.exchange,
            r.market,
            Selection {
                name: r.name,
                symbol: r.symbol,
                depth: r.depth,
                interval_ms: r.interval_ms,
                encoding: r.encoding,
                product: r.product,
            },
        )
        .map_err(|_| Error::Route)?;
        let symbol = r.symbol;
        let (name, query) = match policy {
            Policy::SpotRange | Policy::FuturesRange => {
                (r.name, format!("symbol={symbol}&limit={limit}"))
            }
            Policy::GateRange if r.depth == Some(limit) => {
                let key = if r.market == Spot {
                    "currency_pair"
                } else {
                    "contract"
                };
                (
                    "order_book",
                    format!("{key}={symbol}&limit={limit}&with_id=true&interval=0"),
                )
            }
            Policy::BybitFull => {
                let market = catalog
                    .profile(r.exchange, r.market)
                    .map_err(|_| Error::Route)?
                    .native_market;
                (
                    "full_orderbook",
                    format!("category={market}&symbol={symbol}"),
                )
            }
            _ => return Err(Error::Route),
        };
        let weight = weight(policy, name, limit)?;
        let entry = catalog
            .rest(r.exchange, r.market, name)
            .map_err(|_| Error::Route)?;
        let rest =
            Decoder::rest(catalog, r.exchange, r.market, name, symbol).map_err(|_| Error::Route)?;
        let path = entry.path;
        let url = match endpoint {
            Endpoint::Catalog => format!("{}{path}?{query}", entry.base),
            Endpoint::Loopback(addr) if addr.ip().is_loopback() => {
                format!("http://{addr}{path}?{query}")
            }
            _ => return Err(Error::Route),
        };
        Ok(Self {
            ws: ws.require_gate_decimal_sizes(),
            rest: rest.require_gate_decimal_sizes(),
            gate_decimal_sizes: r.exchange == GateIo && r.market != Spot,
            weight,
            url,
            path,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_weight_tiers() {
        for (limit, expected) in [
            (1, 5),
            (100, 5),
            (101, 25),
            (500, 25),
            (501, 50),
            (1000, 50),
            (1001, 250),
            (5000, 250),
        ] {
            assert_eq!(weight(Policy::SpotRange, "depth", limit).unwrap(), expected);
        }
        for (limit, expected) in [
            (5, 2),
            (10, 2),
            (20, 2),
            (50, 2),
            (100, 5),
            (500, 10),
            (1000, 20),
        ] {
            assert_eq!(
                weight(Policy::FuturesRange, "depth", limit).unwrap(),
                expected
            );
        }
        assert!(weight(Policy::FuturesRange, "rpiDepth", 500).is_err());
        assert!(weight(Policy::FuturesRange, "depth", 51).is_err());
        assert!(weight(Policy::SpotRange, "depth", 5001).is_err());
    }
}
