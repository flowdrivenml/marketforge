use super::*;
use marketforge_depth_decoding::Encoding;
use std::time::Instant;

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub frames: usize,
    /// Retained raw frames plus decoded rows and slots.
    pub bytes: usize,
    pub deadline: Instant,
}

/// The caller verifies request identity, HTTP success, completeness, actual
/// requested limit and instrument specification against its request ledger.
pub struct RestImage<'a, P, Q> {
    pub context: Binding<'a, P, Q>,
    pub limit: u16,
    pub frame: Native<'a>,
    pub received_ns: i128,
}

struct Retained<'a> {
    frame: Native<'a>,
    received: i128,
}

/// Dropping an unfinished attempt cancels it. Only this guard can access the
/// private store until the entire reconciliation has succeeded.
pub struct Bridge<'s, 'a, 'f, B, P, Q, K> {
    stream: &'s mut Stream<'a, B, P, Q, K>,
    frames: Vec<Retained<'f>>,
    remaining: Limits,
    now: Instant,
}

impl<B, P, Q, K> Drop for Bridge<'_, '_, '_, B, P, Q, K> {
    fn drop(&mut self) {
        if self.stream.status == Status::Pending {
            self.stream.status = Status::Invalid(Error::Interrupted);
        }
    }
}

impl<'a, B, P, Q, K> Stream<'a, B, P, Q, K> {
    pub fn bridge<'s, 'f>(
        &'s mut self,
        generation: u64,
        now: Instant,
        limits: Limits,
    ) -> Result<Bridge<'s, 'a, 'f, B, P, Q, K>> {
        if generation != self.generation {
            return Err(Error::Generation);
        }
        if self.status != Status::Empty {
            return Err(Error::Invalid);
        }
        if now >= limits.deadline {
            self.status = Status::Invalid(Error::Expired);
            return Err(Error::Expired);
        }
        self.status = Status::Pending;
        Ok(Bridge {
            stream: self,
            frames: Vec::new(),
            remaining: limits,
            now,
        })
    }
}

impl<'a, 'f, B, P, Q, K> Bridge<'_, 'a, 'f, B, P, Q, K>
where
    P: Field<Value = i64>,
    Q: Field<Value = i64>,
    K: Checksum,
    B: Apply<Message<'a, Snapshot, P, Q>, Error = BookError>
        + Apply<Message<'a, Absolute, P, Q>, Error = BookError>,
{
    fn fail<T>(&mut self, e: Error) -> Result<T> {
        self.stream.status = Status::Invalid(e);
        self.stream.baseline = None;
        self.stream.coverage = None;
        self.stream.previous.clear();
        self.stream.checksum = K::default();
        self.frames.clear();
        Err(e)
    }

    pub fn poll(&mut self, generation: u64, now: Instant) -> Result<()> {
        self.stream.check(generation)?;
        if self.stream.status != Status::Pending {
            return Err(Error::Invalid);
        }
        if now < self.now || now >= self.remaining.deadline {
            return self.fail(Error::Expired);
        }
        self.now = now;
        Ok(())
    }

    pub fn retain(
        &mut self,
        generation: u64,
        now: Instant,
        frame: Native<'f>,
        received: i128,
    ) -> Result<()> {
        self.poll(generation, now)?;
        if frame.metadata.route != self.stream.context.instrument.route {
            return Err(Error::Binding);
        }
        if frame.metadata.kind == Kind::Observation {
            return self.fail(Error::Sequence);
        }
        let bytes = frame
            .metadata
            .bytes
            .len()
            .saturating_add(size_of::<Retained>())
            .saturating_add(
                frame
                    .rows
                    .capacity()
                    .saturating_mul(size_of::<marketforge_depth_decoding::Row>()),
            );
        if self.remaining.frames == 0
            || bytes > self.remaining.bytes
            || self.frames.try_reserve_exact(1).is_err()
        {
            return self.fail(Error::Overflow);
        }
        self.remaining.frames -= 1;
        self.remaining.bytes -= bytes;
        self.frames.push(Retained { frame, received });
        Ok(())
    }

    /// Optional WebSocket bridge. Hold a replacement image until at least
    /// one linked update confirms it. This never accepts a REST response.
    pub fn confirm(&mut self, generation: u64, now: Instant) -> Result<()> {
        self.poll(generation, now)?;
        let mut linked = false;
        for item in &self.frames {
            match self.stream.process(&item.frame, item.received) {
                Ok(Decision::Image) => linked = false,
                Ok(Decision::Update | Decision::LinkedReset) => linked = true,
                Ok(_) => {}
                Err(e) => return self.fail(e),
            }
        }
        if !linked {
            return self.fail(Error::Unmatched);
        }
        // A long replay can itself consume the remaining deadline.
        if Instant::now() >= self.remaining.deadline {
            return self.fail(Error::Expired);
        }
        self.frames.clear();
        Ok(())
    }

    pub fn reconcile(
        &mut self,
        generation: u64,
        now: Instant,
        image: RestImage<'_, P, Q>,
    ) -> Result<()> {
        self.poll(generation, now)?;
        if let Err(e) = self.replay(image) {
            return self.fail(e);
        }
        // A long replay can itself consume the remaining deadline.
        if Instant::now() >= self.remaining.deadline {
            return self.fail(Error::Expired);
        }
        self.frames.clear();
        Ok(())
    }

    fn replay(&mut self, image: RestImage<'_, P, Q>) -> Result<()> {
        let ws = self.stream.context;
        let r = ws.instrument.route;
        let mut rest = image.context;
        let m = image.frame.metadata;
        let source = m.route;
        let compatible = match self.stream.policy {
            Policy::SpotRange | Policy::FuturesRange => r.name == source.name,
            Policy::GateRange => {
                r.name == "order_book_update"
                    && source.name == "order_book"
                    && r.depth == Some(image.limit)
            }
            Policy::BybitFull => {
                source.name == "full_orderbook"
                    && image.limit <= 10_000
                    && !image.frame.rows.is_empty()
            }
            _ => false,
        };
        if !compatible
            || !source.rest
            || source.encoding != Encoding::Json
            || source != rest.instrument.route
            || source.symbol != r.symbol
            || source.market != r.market
            || source.exchange != r.exchange
            || source.product != r.product
            || m.kind != Kind::Snapshot
            || image.limit == 0
        {
            return Err(Error::Binding);
        }
        for side in [Side::Ask, Side::Bid] {
            if image.frame.rows.iter().filter(|l| l.side == side).count() > usize::from(image.limit)
            {
                return Err(Error::Binding);
            }
        }
        rest.instrument.route = r;
        if rest != ws {
            return Err(Error::Binding);
        }

        let base = Baseline::from_meta(m)?;
        let mut matched = false;
        let mut buffered = None;
        self.stream
            .commit(&image.frame, image.received_ns, base, Decision::Image)?;
        for item in &self.frames {
            let f = &item.frame;
            if self.stream.policy == Policy::GateRange && f.metadata.kind == Kind::Snapshot {
                // A fresh full push supersedes the REST baseline, even before the first link.
                if self.stream.process(f, item.received)? == Decision::Image {
                    matched = true;
                }
                continue;
            }
            if f.metadata.kind != Kind::Absolute {
                return Err(Error::Sequence);
            }
            let n = Baseline::from_meta(f.metadata)?;
            if self.stream.policy == Policy::BybitFull && !matched {
                if n.last == 1 {
                    return Err(Error::Reset);
                }
                let (ref_seq, seq) = base.cross.zip(n.cross).ok_or(Error::Sequence)?;
                if let Some((u, s)) = buffered {
                    if seq < s {
                        continue;
                    }
                    if n.last != u + 1 {
                        return Err(Error::Gap);
                    }
                }
                buffered = Some((n.last, seq));
                if seq < ref_seq {
                    continue;
                }
                if seq != ref_seq || n.last != base.last {
                    return Err(Error::Unmatched);
                }
                self.stream.previous.clear();
                self.stream.previous.extend_from_slice(f.metadata.bytes);
                matched = true;
                continue;
            }
            if matched {
                self.stream.process(f, item.received)?;
                continue;
            }
            let start = n.first()?;
            if self.stream.policy == Policy::SpotRange && buffered.is_none() && base.last < start {
                return Err(Error::Unmatched);
            }
            buffered = Some((n.last, 0));
            let futures = self.stream.policy == Policy::FuturesRange;
            let target = base.last + i128::from(!futures);
            if n.last < target {
                continue;
            }
            if start > target {
                return Err(Error::Gap);
            }
            if futures && n.sequence.previous.is_none_or(|p| p < 0 || p >= start) {
                return Err(Error::Sequence);
            }
            self.stream.commit(f, item.received, n, Decision::Update)?;
            matched = true;
        }
        if !matched {
            return Err(Error::Unmatched);
        }
        Ok(())
    }
}
