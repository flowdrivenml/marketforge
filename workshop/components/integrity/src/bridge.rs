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

struct Progress {
    base: Baseline,
    buffered: Option<(i128, u64)>,
    matched: bool,
}

/// Dropping an unfinished attempt cancels it. Only this guard can access the
/// private store until the entire reconciliation has succeeded.
pub struct Bridge<'s, 'a, 'f, B, P, Q, K> {
    stream: &'s mut Stream<'a, B, P, Q, K>,
    frames: Vec<Retained<'f>>,
    remaining: Limits,
    progress: Option<Progress>,
    now: Instant,
}

impl<B, P, Q, K> Drop for Bridge<'_, '_, '_, B, P, Q, K> {
    fn drop(&mut self) {
        if self.stream.status == Status::Pending {
            self.stream.status = Status::Invalid(Error::Interrupted);
            self.stream.baseline = None;
            self.stream.coverage = None;
            self.stream.previous.clear();
        }
    }
}

impl<'a, B, P, Q, K> Stream<'a, B, P, Q, K> {
    // Bybit full update IDs can restart while the matching engine sequence
    // advances. Other REST bridges order by their final update ID alone.
    fn recovery_position(&self) -> Option<(u64, i128)> {
        self.position(self.baseline?)
    }

    fn position(&self, baseline: Baseline) -> Option<(u64, i128)> {
        let epoch = if self.policy == Policy::BybitFull {
            baseline.cross?
        } else {
            0
        };
        Some((epoch, baseline.last))
    }

    // A validated wire position can rule out an older replacement even if
    // its mutations could not be applied. It never advances the book baseline.
    pub(super) fn observe_position(&mut self, next: Baseline) {
        self.recovery_floor = self.recovery_floor.max(self.position(next));
    }

    /// Invalidate this subscription for a new REST attempt. The transport
    /// generation is unchanged. Connection changes still require restart().
    pub fn recover<'s, 'f>(
        &'s mut self,
        generation: u64,
        now: Instant,
        limits: Limits,
    ) -> Result<Bridge<'s, 'a, 'f, B, P, Q, K>>
    where
        K: Checksum,
    {
        if generation != self.generation {
            return Err(Error::Generation);
        }
        // Pending data may belong to a forgotten guard. Failed attempts
        // discard their candidate and retain the prior publication floor.
        if self.status != Status::Pending && self.baseline.is_some() {
            self.recovery_floor = self.recovery_floor.max(self.recovery_position());
        }
        self.baseline = None;
        self.coverage = None;
        self.previous = Vec::new();
        self.checksum = K::default();
        self.status = Status::Empty;
        self.bridge(generation, now, limits)
    }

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
            progress: None,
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
    pub fn binding(&self) -> Binding<'a, P, Q> {
        self.stream.context
    }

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
        if self.progress.is_some() {
            return self.fail(Error::Invalid);
        }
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
        if self.progress.is_some() {
            return self.fail(Error::Invalid);
        }
        let mut linked = false;
        for item in &self.frames {
            match self.stream.process(&item.frame, item.received) {
                Ok(Decision::Image) => linked = false,
                Ok(Decision::Update | Decision::LinkedReset) => linked = true,
                Ok(_) => {}
                Err(e) => return self.fail(e),
            }
        }
        if !linked || self.stream.recovery_position() < self.stream.recovery_floor {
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
        self.begin_rest(generation, now, image)?;
        self.finish(generation, now)
    }

    /// Install a private REST candidate, replay any already retained frames
    /// and return whether the bridge has linked. Keep the guard until the
    /// entire buffered tail has passed, even if an earlier frame linked.
    pub fn begin_rest(
        &mut self,
        generation: u64,
        now: Instant,
        image: RestImage<'_, P, Q>,
    ) -> Result<bool> {
        self.poll(generation, now)?;
        if self.progress.is_some() {
            return self.fail(Error::Invalid);
        }
        let base = match self.install(image) {
            Ok(b) => b,
            Err(e) => return self.fail(e),
        };
        let mut progress = Progress {
            base,
            buffered: None,
            matched: false,
        };
        for item in std::mem::take(&mut self.frames) {
            if let Err(e) = self.step(&mut progress, &item.frame, item.received) {
                return self.fail(e);
            }
        }
        self.stream.status = Status::Pending;
        let matched = progress.matched;
        self.progress = Some(progress);
        Ok(matched)
    }

    /// Replay one borrowed update without retaining references to its owner.
    /// The caller bounds its own queue. This guard also bounds cumulative
    /// replay count and payload bytes until publication.
    pub fn advance(
        &mut self,
        generation: u64,
        now: Instant,
        frame: Native<'_>,
        received: i128,
    ) -> Result<bool> {
        self.poll(generation, now)?;
        if frame.metadata.route != self.stream.context.instrument.route {
            return self.fail(Error::Binding);
        }
        let bytes = frame.metadata.bytes.len();
        if self.remaining.frames == 0 || bytes > self.remaining.bytes {
            return self.fail(Error::Overflow);
        }
        self.remaining.frames -= 1;
        self.remaining.bytes -= bytes;
        let Some(mut progress) = self.progress.take() else {
            return self.fail(Error::Invalid);
        };
        if let Err(e) = self.step(&mut progress, &frame, received) {
            return self.fail(e);
        }
        self.stream.status = Status::Pending;
        let matched = progress.matched;
        self.progress = Some(progress);
        Ok(matched)
    }

    pub fn finish(&mut self, generation: u64, now: Instant) -> Result<()> {
        self.poll(generation, now)?;
        if !self.progress.take().is_some_and(|p| p.matched)
            || self.stream.recovery_position() < self.stream.recovery_floor
        {
            return self.fail(Error::Unmatched);
        }
        if Instant::now() >= self.remaining.deadline {
            return self.fail(Error::Expired);
        }
        self.stream.status = Status::Valid;
        Ok(())
    }

    fn install(&mut self, image: RestImage<'_, P, Q>) -> Result<Baseline> {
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
        self.stream
            .commit(&image.frame, image.received_ns, base, Decision::Image)?;
        Ok(base)
    }

    fn step(&mut self, p: &mut Progress, f: &Native<'_>, received: i128) -> Result<()> {
        if self.stream.policy == Policy::GateRange && f.metadata.kind == Kind::Snapshot {
            // A fresh full push supersedes the REST baseline, even before the first link.
            if self.stream.process(f, received)? == Decision::Image {
                self.stream
                    .observe_position(self.stream.baseline.ok_or(Error::Sequence)?);
                p.matched = true;
            }
            return Ok(());
        }
        if f.metadata.kind != Kind::Absolute {
            return Err(Error::Sequence);
        }
        let n = Baseline::from_meta(f.metadata)?;
        // A subsequent attempt on this socket must also cover the updates
        // observed during a failed reconciliation.
        self.stream.observe_position(n);
        if self.stream.policy == Policy::BybitFull && !p.matched {
            if n.last == 1 {
                return Err(Error::Reset);
            }
            let (ref_seq, seq) = p.base.cross.zip(n.cross).ok_or(Error::Sequence)?;
            if let Some((u, s)) = p.buffered {
                if seq < s {
                    return Ok(());
                }
                if n.last != u + 1 {
                    return Err(Error::Gap);
                }
            }
            p.buffered = Some((n.last, seq));
            if seq < ref_seq {
                return Ok(());
            }
            if seq != ref_seq || n.last != p.base.last {
                return Err(Error::Unmatched);
            }
            self.stream.previous.clear();
            self.stream.previous.extend_from_slice(f.metadata.bytes);
            p.matched = true;
            return Ok(());
        }
        if p.matched {
            self.stream.process(f, received)?;
            return Ok(());
        }
        let start = n.first()?;
        if self.stream.policy == Policy::SpotRange && p.buffered.is_none() && p.base.last < start {
            return Err(Error::Unmatched);
        }
        p.buffered = Some((n.last, 0));
        let futures = self.stream.policy == Policy::FuturesRange;
        let target = p.base.last + i128::from(!futures);
        if n.last < target {
            return Ok(());
        }
        if start > target {
            return Err(Error::Gap);
        }
        if futures && n.sequence.previous.is_none_or(|p| p < 0 || p >= start) {
            return Err(Error::Sequence);
        }
        self.stream.commit(f, received, n, Decision::Update)?;
        p.matched = true;
        Ok(())
    }
}
