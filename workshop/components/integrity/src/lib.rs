//! D08 stream-local integrity for catalog-bound D02 messages. No recovery I/O.
//! An invalidation is a request for the owner to start a fresh generation.
mod bridge;
mod checksum;
mod policy;
pub use bridge::{Bridge, Limits, RestImage};
pub use checksum::{Checksum, Current, HistoricalCrc};
use marketforge_books::Error as BookError;
use marketforge_depth::{Batch, Context, Coverage, Flat, Header, Level, Sequence};
use marketforge_depth_decoding::{
    Depth, Exchange, Field, Instrument, Kind, Native, Route, Settings,
};
use marketforge_sdk::depth::{Absolute, Apply, Side, Snapshot};
pub use policy::{Baseline, Policy, adjacency};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Binding,
    Generation,
    Invalid,
    MissingImage,
    Sequence,
    Reset,
    Conflict,
    Gap,
    Checksum,
    Decode,
    Mutation(BookError),
    Expired,
    Overflow,
    Interrupted,
    Unmatched,
}
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Empty,
    Pending,
    Valid,
    Unverified,
    Invalid(Error),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Image,
    Update,
    LinkedReset,
    Keepalive,
    Duplicate,
    Stale,
}

pub type Binding<'a, P, Q> = Context<Instrument<'a>, P, Q>;
type Entry = (Side, Level<i64, i64>);
type Rows = Flat<Vec<Entry>>;
pub type Message<'a, O, P, Q> = Batch<O, Header<Binding<'a, P, Q>, i64>, Rows>;

/// One connection/subscription generation and one immutable financial binding.
/// P and Q independently select exact fixed units or tick grids.
pub struct Stream<'a, B, P, Q, K = Current> {
    book: B,
    context: Binding<'a, P, Q>,
    settings: Settings<P, Q>,
    policy: Policy,
    generation: u64,
    checksum: K,
    status: Status,
    baseline: Option<Baseline>,
    recovery_floor: Option<(u64, i128)>,
    coverage: Option<Coverage<i64>>,
    previous: Vec<u8>,
}
impl<'a, B, P, Q, K> Stream<'a, B, P, Q, K>
where
    P: Field<Value = i64>,
    Q: Field<Value = i64>,
    K: Checksum,
    B: Apply<Message<'a, Snapshot, P, Q>, Error = BookError>
        + Apply<Message<'a, Absolute, P, Q>, Error = BookError>,
{
    pub fn new(book: B, context: Binding<'a, P, Q>, generation: u64) -> Result<Self> {
        let i = context.instrument;
        let policy = Policy::select(i.route)?;
        if policy == Policy::Observation
            || K::HISTORICAL && !(policy == Policy::OkxChain && i.route.name == "books")
        {
            return Err(Error::Binding);
        }
        let settings = Settings::new(i.revision, i.native, context.price, context.quantity)
            .convert(context.denomination, i.contract)
            .map_err(|_| Error::Binding)?;
        Ok(Self {
            book,
            context,
            settings,
            policy,
            generation,
            checksum: K::default(),
            status: Status::Empty,
            baseline: None,
            recovery_floor: None,
            coverage: None,
            previous: Vec::new(),
        })
    }
    pub fn status(&self) -> Status {
        self.status
    }
    pub fn authoritative(&self) -> Option<&B> {
        (self.status == Status::Valid).then_some(&self.book)
    }
    /// A separately requested less restrictive read, never available on failure.
    pub fn unverified(&self) -> Option<&B> {
        (self.status == Status::Unverified).then_some(&self.book)
    }
    /// Last successful commit for diagnostics, even after invalidation.
    pub fn baseline(&self) -> Option<Baseline> {
        if self.status == Status::Pending {
            return None;
        }
        self.baseline
    }
    pub fn restart(&mut self, generation: u64) -> Result<()> {
        if generation <= self.generation {
            return Err(Error::Generation);
        }
        self.generation = generation;
        self.recovery_floor = None;
        self.baseline = None;
        self.coverage = None;
        self.previous.clear();
        self.checksum = K::default();
        self.status = Status::Empty;
        Ok(())
    }
    pub fn interrupt(&mut self, generation: u64) -> Result<()> {
        self.check(generation)?;
        if self.status == Status::Pending {
            self.baseline = None;
            self.coverage = None;
            self.previous.clear();
        }
        self.status = Status::Invalid(Error::Interrupted);
        Ok(())
    }
    fn check(&self, generation: u64) -> Result<()> {
        if generation != self.generation {
            return Err(Error::Generation);
        }
        if matches!(self.status, Status::Invalid(_)) {
            return Err(Error::Invalid);
        }
        Ok(())
    }
    /// Pass complete unmodified D02 results, including decode failures.
    /// The caller fences messages from other subscriptions before decoding.
    pub fn receive(
        &mut self,
        generation: u64,
        frame: std::result::Result<Native<'_>, marketforge_depth_decoding::Error>,
        received_ns: i128,
    ) -> Result<Decision> {
        self.check(generation)?;
        if self.status == Status::Pending {
            return Err(Error::Invalid);
        }
        let frame = frame.map_err(|_| Error::Decode);
        if frame
            .as_ref()
            .is_ok_and(|f| f.metadata.route != self.context.instrument.route)
        {
            return Err(Error::Binding);
        }
        let result = frame.and_then(|f| self.process(&f, received_ns));
        if let Err(e) = result {
            self.status = Status::Invalid(e)
        }
        result
    }
    fn process(&mut self, f: &Native<'_>, received: i128) -> Result<Decision> {
        let m = f.metadata;
        let next = Baseline::from_meta(m)?;
        if self.baseline == Some(next) && self.previous == m.bytes {
            return Ok(Decision::Duplicate);
        }
        let decision = match m.kind {
            Kind::Observation => return Err(Error::Binding),
            Kind::Snapshot => {
                self.policy.snapshot(m)?;
                if self.policy == Policy::BybitCross
                    && let Some(old) = self.baseline
                {
                    if next.bybit_image(old)? == Decision::Stale {
                        return Ok(Decision::Stale);
                    }
                    // Ordinary and RPI images replace depth, including resends.
                    // An unchanged restart identity cannot grant new authority.
                    if next.last == 1 && old.last == 1 && next.cross == old.cross {
                        return Ok(Decision::Stale);
                    }
                }
                if matches!(
                    self.policy,
                    Policy::GateImage | Policy::GateRange | Policy::GateObu
                ) && self.baseline.is_some_and(|old| next.last < old.last)
                {
                    return Ok(Decision::Stale);
                }
                Decision::Image
            }
            Kind::Absolute => {
                let old = self.baseline.ok_or(Error::MissingImage)?;
                let decision = self.policy.delta(old, next, f.rows.is_empty());
                if matches!(decision, Err(Error::Gap | Error::Reset))
                    && matches!(
                        self.policy,
                        Policy::SpotRange
                            | Policy::FuturesRange
                            | Policy::GateRange
                            | Policy::BybitFull
                    )
                {
                    self.observe_position(next);
                }
                decision?
            }
        };
        if decision == Decision::Stale {
            return Ok(decision);
        }
        if decision == Decision::Keepalive {
            self.checksum.transaction(f, &[], || Ok(()))?;
            return Ok(decision);
        }
        self.commit(f, received, next, decision)?;
        Ok(decision)
    }
    fn commit(
        &mut self,
        f: &Native<'_>,
        received: i128,
        next: Baseline,
        d: Decision,
    ) -> Result<()> {
        let normalized = f
            .normalize(&self.settings.received(received))
            .map_err(|_| Error::Decode)?;
        let (source_ns, coverage, rows) = match normalized {
            Depth::Snapshot(b) => (b.header.source_ns, b.header.coverage, b.rows),
            Depth::Absolute(b) => (
                b.header.source_ns,
                self.coverage.ok_or(Error::MissingImage)?,
                b.rows,
            ),
            Depth::Observation(_) => return Err(Error::Binding),
        };
        // REST headers are rebound only by the explicit compatibility gate.
        let header = Header {
            context: self.context,
            coverage,
            sequence: next.sequence,
            source_ns,
            received_ns: Some(received),
            extra: (),
        };
        if d == Decision::Image {
            let b = Batch::new(Snapshot, header, rows);
            self.checksum.transaction(f, &b.rows.0, || {
                self.book.apply(&b).map(|_| ()).map_err(Error::Mutation)
            })?;
        } else {
            let b = Batch::new(Absolute, header, rows);
            self.checksum.transaction(f, &b.rows.0, || {
                self.book.apply(&b).map(|_| ()).map_err(Error::Mutation)
            })?;
        }
        self.baseline = Some(next);
        self.coverage = Some(coverage);
        self.previous.clear();
        // A provisional REST image cannot repeat as a WebSocket frame.
        // Release its backing storage before waiting for a matching delta.
        if !f.metadata.route.rest {
            self.previous.extend_from_slice(f.metadata.bytes);
        }
        self.status = self.policy.status(d);
        Ok(())
    }
}

/// Snapshot-only channels have no incremental authority and need no store.
/// Read the most recent accepted row set from latest().
pub struct Observer<'a, P, Q> {
    route: Route<'a>,
    generation: u64,
    settings: Settings<P, Q>,
    last: Option<(Baseline, Rows)>,
}

impl<'a, P: Field<Value = i64>, Q: Field<Value = i64>> Observer<'a, P, Q> {
    pub fn new(route: Route<'a>, generation: u64, settings: Settings<P, Q>) -> Result<Self> {
        if Policy::select(route)? != Policy::Observation {
            return Err(Error::Binding);
        }
        Ok(Self {
            route,
            generation,
            settings,
            last: None,
        })
    }
    pub fn observe(&mut self, generation: u64, frame: &Native<'_>) -> Result<Decision> {
        if generation != self.generation {
            return Err(Error::Generation);
        }
        let m = frame.metadata;
        if m.route != self.route || m.kind != Kind::Observation {
            return Err(Error::Binding);
        }
        let n = Baseline::from_meta(m)?;
        let Depth::Observation(b) = frame.normalize(&self.settings).map_err(|_| Error::Decode)?
        else {
            return Err(Error::Binding);
        };
        let mut keys = std::collections::BTreeSet::new();
        if b.rows
            .0
            .iter()
            .any(|(s, l)| !keys.insert((*s == Side::Bid, l.price)))
        {
            return Err(Error::Conflict);
        }
        if self.route.exchange == Exchange::Bybit && n.cross.is_none() {
            return Err(Error::Sequence);
        }
        if let Some((old, rows)) = &self.last {
            let decision = if self.route.exchange == Exchange::Bybit {
                n.bybit_image(*old)?
            } else if n.last < old.last || n.cross < old.cross {
                Decision::Stale
            } else if n.last == old.last {
                Decision::Duplicate
            } else {
                Decision::Image
            };
            if decision == Decision::Stale {
                return Ok(decision);
            }
            if decision == Decision::Duplicate {
                if b.rows != *rows {
                    return Err(Error::Conflict);
                }
                // An unchanged level-one push may advance the service clock.
                if self.route.exchange == Exchange::Bybit {
                    self.last = Some((n, b.rows));
                }
                return Ok(decision);
            }
        }
        self.last = Some((n, b.rows));
        Ok(Decision::Image)
    }
    pub fn latest(&self) -> Option<(Baseline, &[Entry])> {
        self.last.as_ref().map(|(n, rows)| (*n, rows.0.as_slice()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use marketforge_books::BTreeBook;
    use marketforge_depth::Denomination::Base;
    use marketforge_depth_decoding::{Catalog, Decoder, Fixed, Market, Selection};
    use marketforge_sdk::depth::{Exact, Liquidity};

    #[test]
    fn gate_null_revokes_authority_without_changing_the_committed_book() {
        for (name, prefix) in [("obu", "ob"), ("rpi_obu", "rpi_ob")] {
            let decoder = Decoder::websocket(
                &Catalog::load().unwrap(),
                Exchange::GateIo,
                Market::Spot,
                Selection {
                    depth: Some(50),
                    interval_ms: Some(20),
                    ..Selection::new(name, "X")
                },
            )
            .unwrap();
            let context = Context {
                instrument: Instrument {
                    route: decoder.route(),
                    revision: 1,
                    native: Base,
                    contract: None,
                },
                price: Fixed::new(0).unwrap(),
                quantity: Fixed::new(0).unwrap(),
                denomination: Base,
            };
            for (missing, other) in [("a", "b"), ("b", "a")] {
                let mut stream =
                    Stream::<_, _, _, Current>::new(BTreeBook::<_>::new(context), context, 1)
                        .unwrap();
                let wire = |body: &str| {
                    format!(
                        r#"{{"channel":"spot.{name}","event":"update","result":{{"t":72,"s":"{prefix}.X.50",{body}}}}}"#
                    )
                };
                let image = wire(r#""full":true,"u":7,"a":[["12","1"]],"b":[["10","2"]]"#);
                stream
                    .receive(1, decoder.decode(image.as_bytes()), 1)
                    .unwrap();
                let price = if other == "a" { 12 } else { 10 };
                let bad = wire(&format!(
                    r#""U":8,"u":8,"{missing}":null,"{other}":[["{price}","4"]]"#
                ));
                assert_eq!(
                    stream.receive(1, decoder.decode(bad.as_bytes()), 2),
                    Err(Error::Decode)
                );
                assert!(stream.authoritative().is_none());
                assert_eq!(stream.baseline().unwrap().last, 7);
                assert_eq!(stream.book.header().unwrap().sequence.last, Some(7));
                for (side, key, qty) in [(Side::Ask, 12, 1), (Side::Bid, 10, 2)] {
                    assert!(
                        matches!(stream.book.exact(side,&key),Liquidity::Present(l) if l.quantity==qty)
                    );
                }
            }
        }
    }

    #[test]
    fn positional_depth_argument_cannot_mutate_committed_book() {
        for name in ["books", "books-rpi"] {
            let decoder = Decoder::websocket(
                &Catalog::load().unwrap(),
                Exchange::Okx,
                Market::Spot,
                Selection {
                    depth: Some(400),
                    interval_ms: Some(100),
                    ..Selection::new(name, "X")
                },
            )
            .unwrap();
            let context = Context {
                instrument: Instrument {
                    route: decoder.route(),
                    revision: 1,
                    native: Base,
                    contract: None,
                },
                price: Fixed::new(0).unwrap(),
                quantity: Fixed::new(0).unwrap(),
                denomination: Base,
            };
            let mut stream =
                Stream::<_, _, _, Current>::new(BTreeBook::<_>::new(context), context, 1).unwrap();
            let image=r#"{"arg":{"channel":"books","instId":"X"},"action":"snapshot","data":[{"asks":[],"bids":[["10","2","0","3"]],"ts":"10","seqId":10,"prevSeqId":-1}]}"#.replace("books",name);
            let bad=r#"{"arg":[null,null,null,"books","X"],"action":"update","data":[{"asks":[],"bids":[["10","5","0","3"]],"ts":"11","seqId":11,"prevSeqId":10}]}"#.replace("books",name);
            stream
                .receive(1, decoder.decode(image.as_bytes()), 1)
                .unwrap();
            assert_eq!(
                stream.receive(1, decoder.decode(bad.as_bytes()), 2),
                Err(Error::Decode)
            );
            assert!(stream.authoritative().is_none());
            assert_eq!(stream.baseline().unwrap().last, 10);
            assert!(
                matches!(stream.book.exact(Side::Bid,&10),Liquidity::Present(l) if l.quantity==2)
            );
        }
    }
}
