//! E04 projection for the individual Binance spot JSON feed.
//! The caller owns catalogue resolution, bounded storage and admission.
use marketforge_engine::{
    canonical::{EventEnvelope, Exchange, Trade, TradeSide},
    error::MarketForgeError,
    validate::validate_trade,
};
use marketforge_numerical::DecimalDecoder;
use marketforge_trades::{
    Attributes, Feed, Group, Id,
    normalize::{Details, Instrument, Native, Output, Side},
};

/// Keep this exact binding (including revision) with the segment. The
/// canonical row has no separate instrument specification revision field.
#[derive(Clone, Copy)]
pub struct Binding<'a> {
    pub instrument: Instrument<'a>,
    pub instrument_id: i64,
    pub stream_id: &'a str,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("unexpected collector route or instrument revision")]
    Binding,
    #[error("expected one individual trade with representable metadata")]
    Shape,
    #[error("missing or unrepresentable nanosecond timestamp")]
    Timestamp,
    #[error(transparent)]
    Canonical(#[from] MarketForgeError),
}

pub type Batch<'a> = Output<'a, DecimalDecoder, Native<DecimalDecoder>, Details<'a>>;

impl Binding<'_> {
    /// Preflight the complete borrowed frame before mutating TradeGate.
    /// Settings already constrains BinanceTrade to spot, base units and
    /// matching instrument identity. Never reinterpret aggregates as trades.
    pub fn project(&self, batch: &Batch<'_>) -> Result<Trade, Error> {
        if batch.settings().route().feed != Feed::BinanceTrade
            || batch.settings().instrument() != self.instrument
        {
            return Err(Error::Binding);
        }
        let [row] = batch.frame().trades.as_slice() else {
            return Err(Error::Shape);
        };
        let Id::Number(id) = row.metadata.id else {
            return Err(Error::Shape);
        };
        if row.group != Group::Individual
            || row.metadata.related_id.is_some()
            || row.metadata.sequence.is_some()
            || row.metadata.attributes != Attributes::default()
        {
            return Err(Error::Shape);
        }
        let ns = |n: i128| i64::try_from(n).map_err(|_| Error::Timestamp);
        let trade = Trade {
            envelope: EventEnvelope {
                event_timestamp_ns: ns(row.event_ns)?,
                system_timestamp_ns: Some(ns(batch.received_ns.ok_or(Error::Timestamp)?)?),
                exchange: Exchange::Binance,
                instrument_id: self.instrument_id,
                symbol: self.instrument.symbol.to_owned(),
                stream_id: self.stream_id.to_owned(),
            },
            trade_id: Some(id.to_string()),
            sequence: None,
            side: match row.side {
                Side::Buy => TradeSide::Buy,
                Side::Sell => TradeSide::Sell,
            },
            price: row.price,
            quantity_base: Some(row.quantity),
            quantity_quote: None,
            quantity_contracts: None,
            is_rpi: None,
            trade_iv: None,
            mark_iv: None,
            index_price: None,
            mark_price: None,
        };
        validate_trade(&trade)?;
        Ok(trade)
    }
}
