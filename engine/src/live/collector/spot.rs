//! Offline preflight for the single E04 Binance spot trade route.
//! The caller supplies the canonical ID and terms revision from one trusted
//! declaration. InstrumentCatalog v1 carries neither of those values.
use super::projection::{Binding, Error};
use marketforge_engine::instrument::{InstrumentCatalog, InstrumentIdentity, InstrumentKind};
use marketforge_trades::{
    Market,
    normalize::{Denomination, Exchange, Instrument},
};

const SYMBOL: &str = "BTCUSDT";
const STREAM: &str = "binance.spot.spot.BTCUSDT.trades";

pub(crate) fn resolve(
    catalog: &InstrumentCatalog,
    instrument_id: i64,
    stream_id: &str,
    revision: u64,
) -> Result<Binding<'static>, Error> {
    if instrument_id <= 0 || revision == 0 || stream_id != STREAM {
        return Err(Error::Binding);
    }
    let identity = InstrumentIdentity {
        exchange: "binance".into(),
        symbol: SYMBOL.into(),
        instrument_kind: InstrumentKind::Spot,
        contract_kind: None,
    };
    let metadata = catalog.resolve(&identity).ok_or(Error::Binding)?;
    if metadata.base_currency.as_str() != "BTC" || metadata.quote_currency.as_str() != "USDT" {
        return Err(Error::Binding);
    }
    Ok(Binding {
        instrument: Instrument {
            exchange: Exchange::Binance,
            market: Market::Spot,
            symbol: SYMBOL,
            revision,
            native: Denomination::Base,
            contract: None,
        },
        instrument_id,
        stream_id: STREAM,
    })
}
