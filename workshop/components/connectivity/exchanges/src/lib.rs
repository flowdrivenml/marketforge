//! Versioned public exchange definitions. Selection is an offline experiment.
//! No route in this catalogue has native availability or acceptance evidence.

use std::collections::HashSet;

mod binance;
mod bitget;
mod bybit;
mod gateio;
mod heartbeat;
mod okx;
mod subscription;
pub use heartbeat::HeartbeatRule;
pub use subscription::{Limits, Subscription};

/// Revision of the compiled resources, independent of the crate version.
pub const REVISION: &str = "2026-12-14.2";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Exchange {
    Binance,
    Bybit,
    Bitget,
    Okx,
    GateIo,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Market {
    Spot,
    Linear,
    Inverse,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Encoding {
    Json,
    Sbe { schema_id: u16, version: u16 },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Access {
    Documented,
    Restricted,
    Unsupported,
    Unresolved,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Duplicate,
    MissingEndpoint,
    InvalidEndpoint,
    InvalidVariant,
    InvalidRest,
    UnknownMarket,
    Unavailable(Access),
    NoExactMatch,
}

#[derive(Debug, Clone, Copy)]
pub struct Protocol {
    pub subscription: Subscription,
    pub heartbeat: HeartbeatRule,
    pub limits: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct Endpoint {
    pub id: &'static str,
    pub url: &'static str,
    pub control: Encoding,
    pub data: Encoding,
    pub protocol: Protocol,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Delivery {
    Events,
    Snapshot,
    Delta,
    SnapshotDelta,
}

#[derive(Debug, Clone, Copy)]
pub struct Feed {
    pub endpoint_id: &'static str,
    pub name: &'static str,
    pub depth: Option<u16>,
    pub interval_ms: Option<u32>,
    pub delivery: Delivery,
    pub semantics: &'static str,
    pub template_id: Option<u16>,
}

#[derive(Debug, Clone, Copy)]
pub struct Rest {
    pub name: &'static str,
    pub path: &'static str,
    pub required: &'static str,
    pub optional: &'static str,
    pub pagination: &'static str,
    pub limit: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct Gap {
    /// A named family or "*" for an entire wire format.
    pub name: &'static str,
    pub binary: bool,
    pub access: Access,
    pub reason: &'static str,
}

#[derive(Debug)]
pub struct Profile {
    pub exchange: Exchange,
    pub market: Market,
    pub native_market: &'static str,
    pub source: &'static str,
    pub rest_base: &'static str,
    pub rest_status: &'static str,
    pub endpoints: Vec<Endpoint>,
    pub feeds: Vec<Feed>,
    pub rest: Vec<Rest>,
    pub gaps: Vec<Gap>,
}

/// Selection never upgrades the underlying documentation to verified support.
#[derive(Debug)]
pub struct ExperimentalFeed<'a> {
    pub endpoint: &'a Endpoint,
    pub feed: &'a Feed,
}

#[derive(Debug)]
pub struct ExperimentalGet<'a> {
    pub base: &'static str,
    pub path: &'static str,
    pub method: &'static str,
    pub encoding: Encoding,
    pub definition: &'a Rest,
    pub status: &'static str,
}

impl Profile {
    fn endpoint(&self, id: &str) -> Result<&Endpoint, Error> {
        self.endpoints
            .iter()
            .find(|e| e.id == id)
            .ok_or(Error::MissingEndpoint)
    }

    fn validate(&self) -> Result<(), Error> {
        let mut ids = HashSet::new();
        for e in &self.endpoints {
            if !ids.insert(e.id) {
                return Err(Error::Duplicate);
            }
            if e.id.is_empty() || !e.url.starts_with("wss://") || e.control != Encoding::Json {
                return Err(Error::InvalidEndpoint);
            }
        }
        let mut keys = HashSet::new();
        for f in &self.feeds {
            let e = self.endpoint(f.endpoint_id)?;
            if !keys.insert((f.name, e.data, f.depth, f.interval_ms)) {
                return Err(Error::Duplicate);
            }
            if f.name.is_empty()
                || f.depth == Some(0)
                || f.interval_ms == Some(0)
                || f.template_id == Some(0)
                || (f.template_id.is_some() != matches!(e.data, Encoding::Sbe { .. }))
                || self.gap(f.name, e.data).is_some()
            {
                return Err(Error::InvalidVariant);
            }
        }
        let mut names = HashSet::new();
        for r in &self.rest {
            if !names.insert(r.name) {
                return Err(Error::Duplicate);
            }
            if !self.rest_base.starts_with("https://")
                || !r.path.starts_with('/')
                || r.name.is_empty()
                || r.limit.is_empty()
            {
                return Err(Error::InvalidRest);
            }
        }
        Ok(())
    }

    /// Family-level documentation status. Individual parameters still require exact selection.
    pub fn availability(&self, name: &str, encoding: Encoding) -> Option<Access> {
        self.gap(name, encoding).or_else(|| {
            self.feeds
                .iter()
                .any(|f| {
                    f.name == name
                        && self
                            .endpoint(f.endpoint_id)
                            .is_ok_and(|e| e.data == encoding)
                })
                .then_some(Access::Documented)
        })
    }

    fn gap(&self, name: &str, encoding: Encoding) -> Option<Access> {
        self.gaps
            .iter()
            .find(|g| {
                g.binary == matches!(encoding, Encoding::Sbe { .. })
                    && (g.name == name || g.name == "*")
            })
            .map(|g| g.access)
    }
}

#[derive(Debug)]
pub struct Catalog(Vec<Profile>);

impl Catalog {
    /// Expand the finite, reviewed profiles and reject inconsistent references.
    pub fn load() -> Result<Self, Error> {
        let mut profiles = Vec::new();
        for market in [Market::Spot, Market::Linear, Market::Inverse] {
            for make in [
                binance::profile,
                bybit::profile,
                bitget::profile,
                okx::profile,
                gateio::profile,
            ] {
                let profile = make(market);
                profile.validate()?;
                profiles.push(profile);
            }
        }
        let mut ids = HashSet::new();
        if profiles.iter().any(|p| !ids.insert((p.exchange, p.market))) {
            return Err(Error::Duplicate);
        }
        Ok(Self(profiles))
    }

    pub fn profiles(&self) -> &[Profile] {
        &self.0
    }

    pub fn profile(&self, exchange: Exchange, market: Market) -> Result<&Profile, Error> {
        self.0
            .iter()
            .find(|p| p.exchange == exchange && p.market == market)
            .ok_or(Error::UnknownMarket)
    }

    /// Exact match. None means no fixed value is specified, never a wildcard.
    pub fn websocket(
        &self,
        exchange: Exchange,
        market: Market,
        name: &str,
        encoding: Encoding,
        depth: Option<u16>,
        interval_ms: Option<u32>,
    ) -> Result<ExperimentalFeed<'_>, Error> {
        let p = self.profile(exchange, market)?;
        if let Some(access) = p.gap(name, encoding) {
            return Err(Error::Unavailable(access));
        }
        for f in &p.feeds {
            if (f.name, f.depth, f.interval_ms) == (name, depth, interval_ms) {
                let endpoint = p.endpoint(f.endpoint_id)?;
                if endpoint.data == encoding {
                    return Ok(ExperimentalFeed { endpoint, feed: f });
                }
            }
        }
        Err(Error::NoExactMatch)
    }

    pub fn rest(
        &self,
        exchange: Exchange,
        market: Market,
        name: &str,
    ) -> Result<ExperimentalGet<'_>, Error> {
        let p = self.profile(exchange, market)?;
        let definition = p
            .rest
            .iter()
            .find(|r| r.name == name)
            .ok_or(Error::NoExactMatch)?;
        Ok(ExperimentalGet {
            base: p.rest_base,
            path: definition.path,
            method: "GET",
            encoding: Encoding::Json,
            definition,
            status: p.rest_status,
        })
    }
}

fn endpoint(id: &'static str, url: &'static str, protocol: Protocol, data: Encoding) -> Endpoint {
    Endpoint {
        id,
        url,
        protocol,
        data,
        control: Encoding::Json,
    }
}

fn feed(
    endpoint_id: &'static str,
    name: &'static str,
    depth: Option<u16>,
    interval_ms: Option<u32>,
    delivery: Delivery,
    semantics: &'static str,
) -> Feed {
    Feed {
        endpoint_id,
        name,
        depth,
        interval_ms,
        delivery,
        semantics,
        template_id: None,
    }
}

fn get(
    name: &'static str,
    path: &'static str,
    required: &'static str,
    optional: &'static str,
    pagination: &'static str,
    limit: &'static str,
) -> Rest {
    Rest {
        name,
        path,
        required,
        optional,
        pagination,
        limit,
    }
}

fn gap(name: &'static str, binary: bool, access: Access, reason: &'static str) -> Gap {
    Gap {
        name,
        binary,
        access,
        reason,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject_invalid_resources() {
        let mut p = bybit::profile(Market::Spot);
        p.endpoints.push(p.endpoints[0]);
        assert_eq!(p.validate(), Err(Error::Duplicate));
        p.endpoints.pop();
        p.rest.push(p.rest[0]);
        assert_eq!(p.validate(), Err(Error::Duplicate));
        p.rest.pop();
        p.feeds.push(p.feeds[0]);
        assert_eq!(p.validate(), Err(Error::Duplicate));
        p.feeds.pop();
        p.feeds[0].endpoint_id = "missing";
        assert_eq!(p.validate(), Err(Error::MissingEndpoint));
    }

    #[test]
    fn reject_invalid_templates_and_controls() {
        let mut p = bitget::profile(Market::Linear);
        p.endpoints[1].control = p.endpoints[1].data;
        assert_eq!(p.validate(), Err(Error::InvalidEndpoint));
        p.endpoints[1].control = Encoding::Json;
        p.feeds[0].template_id = Some(1);
        assert_eq!(p.validate(), Err(Error::InvalidVariant));
    }
}
