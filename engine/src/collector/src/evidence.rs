//! Offline source selection for the v2 spot fixture. The composition supplies
//! its reference independently of the recording and the requested definition.
//! None of these inputs authorizes a venue connection.
use crate::{Identity, ROUTE, loopback::variable::GENERATION, spot};
use marketforge_engine::instrument::{InstrumentCatalog, InstrumentKind, InstrumentSpec};
use marketforge_numerical::Decimal;
use marketforge_trades::{Feed, normalize::Denomination};
use serde::{Deserialize, Serialize};
use std::{io, ops::Range};

/// One explicit fixture definition. Only the "fixture" evidence kind is
/// supported. Validity and requested execution times are half-open Unix ns.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Definition<'a> {
    pub namespace: &'a str,
    pub instrument_id: i64,
    pub instrument_key: &'a str,
    pub stream_id: &'a str,
    pub feed: Feed,
    pub base: &'a str,
    pub quote: &'a str,
    pub quantity: Denomination,
    pub revision: u64,
    pub terms: InstrumentSpec,
    pub kind: &'a str,
    pub provenance: &'a str,
    pub validity: Range<i128>,
}

/// Immutable, independently resolved input for capture and replay.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Source(pub(crate) Identity);

// Persist all variable inputs alongside the existing identity. The v2
// format fixes the feed to individual spot JSON, BTC base quantity and
// no contract sizing. Store the exact tick as text, never a JSON float.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Evidence {
    namespace: String,
    instrument_key: String,
    base: String,
    quote: String,
    tick_size: String,
    kind: String,
    provenance: String,
    valid_from_ns: i64,
    valid_to_ns: i64,
    start_ns: i64,
    end_ns: i64,
}

fn interval(bounds: &Range<i128>) -> io::Result<Range<i64>> {
    if bounds.start < 0 || bounds.start >= bounds.end || bounds.end > i128::from(i64::MAX) {
        return Err(io::Error::other(
            "invalid spot interval in Unix nanoseconds",
        ));
    }
    Ok(bounds.start as i64..bounds.end as i64)
}

fn label(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 256
        && value.trim() == value
        && !value.chars().any(char::is_control)
}

impl Source {
    /// Resolve exactly one request before opening the spool. The reference
    /// must come from the reviewed fixture, never from a candidate manifest.
    pub fn resolve(
        catalog: &InstrumentCatalog,
        reference: &Definition<'_>,
        request: &Definition<'_>,
        executions: Range<i128>,
    ) -> io::Result<Self> {
        let valid = interval(&request.validity)?;
        let window = interval(&executions)?;
        if window.start < valid.start || window.end > valid.end {
            return Err(io::Error::other("terms do not cover requested executions"));
        }
        let terms = &request.terms;
        if request.kind != "fixture"
            || !label(request.namespace)
            || !label(request.provenance)
            || request.instrument_key != "binance/spot/spot/BTCUSDT"
            || request.feed != ROUTE.feed
            || request.base != "BTC"
            || request.quote != "USDT"
            || request.quantity != Denomination::Base
            || terms.instrument_kind != InstrumentKind::Spot
            || terms.contract_kind.is_some()
            || terms.contract_value.is_some()
            || terms.contract_value_asset.is_some()
            || terms.tick_size <= Decimal::ZERO
        {
            return Err(io::Error::other("unsupported spot fixture definition"));
        }
        let resolved = spot::resolve(
            catalog,
            request.instrument_id,
            request.stream_id,
            request.revision,
        )
        .map_err(io::Error::other)?;
        if reference != request {
            return Err(io::Error::other(
                "spot definition differs from fixture evidence",
            ));
        }

        let source = Identity {
            instrument_id: resolved.instrument_id,
            stream_id: resolved.stream_id.into(),
            revision: resolved.instrument.revision,
            generation: GENERATION,
            evidence: Some(Box::new(Evidence {
                namespace: request.namespace.into(),
                instrument_key: request.instrument_key.into(),
                base: request.base.into(),
                quote: request.quote.into(),
                tick_size: terms.tick_size.normalize().to_string(),
                kind: request.kind.into(),
                provenance: request.provenance.into(),
                valid_from_ns: valid.start,
                valid_to_ns: valid.end,
                start_ns: window.start,
                end_ns: window.end,
            })),
        };
        if resolved.instrument != source.settings()?.instrument() {
            return Err(io::Error::other("incompatible spot settings"));
        }
        Ok(Self(source))
    }
}

impl Identity {
    pub(crate) fn allows_event(&self, event_ns: i64) -> bool {
        self.evidence
            .as_ref()
            .is_none_or(|e| (e.start_ns..e.end_ns).contains(&event_ns))
    }
}

#[cfg(test)]
pub(crate) mod tests;
