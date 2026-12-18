//! Optional, bounded C04 composition for a single synthetic trace.
#[expect(
    dead_code,
    reason = "C04 stays private to enforce loopback. Use its observed entry point."
)]
#[path = "../../live/live_trades.rs"]
mod live_trades;

use super::*;
mod capture;
pub use capture::{Capture, WriterStatus};
mod limits;
pub use limits::{AcquisitionLimits, Limit, Usage};
pub mod variable;
use std::{
    net::SocketAddr,
    sync::{Arc, Condvar, Mutex},
    time::{Duration, Instant},
};
use tokio::sync::watch;

const TRACE: [u64; 7] = [u64::MAX, 17, 82, 3, 101, 66, 8];
const AGE: u64 = 1_000_000_000;
fn binding() -> Identity {
    Identity {
        stream_id: "fixture.loopback.binance.trade".into(),
        generation: 7,
        ..source()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Retirement {
    Closed,
    Stopped,
    StopSenderDropped,
    /// An opt-in processing limit stopped this acquisition.
    Limit(Limit),
    Capacity,
    Binding,
    Admission,
    Sink(String),
    Protocol(String),
}

#[derive(Clone, Debug)]
pub struct Outcome {
    /// Writer reservation for this run, including empty or failed epochs.
    /// `None` means the writer never reserved an epoch.
    pub epoch: Option<u64>,
    pub reason: Retirement,
    pub early_rows: usize,
    pub accepted: usize,
    pub committed: u64,
    pub suppressed: usize,
    pub peak_events: usize,
    pub peak_bytes: usize,
    /// Callback admission until the writer observes successful publication.
    pub max_commit_lag: Option<Duration>,
    /// C04 receipt evidence, in accepted order, independent of stored bytes.
    pub receipts: Vec<i64>,
}

#[derive(Debug, PartialEq, Eq)]
enum Admission {
    Accepted(usize),
    Suppressed,
    WriterFailed,
}

struct State {
    queue: VecDeque<Pending>,
    charged: usize,
    flight: bool,
    closing: bool,
    failed: bool,
    accepted_at: Vec<Instant>,
    outcome: Outcome,
    #[cfg(test)]
    hold: bool,
    #[cfg(test)]
    hold_reservation: bool,
    #[cfg(test)]
    manual: Option<u64>,
}

struct Handoff {
    state: Mutex<State>,
    wake: Condvar,
    origin: Instant,
    limits: Limits,
    #[cfg(test)]
    changed: tokio::sync::Notify,
}

impl Handoff {
    fn new(events: usize, bytes: usize) -> Self {
        Self {
            origin: Instant::now(),
            limits: Limits {
                events,
                bytes,
                age_ns: AGE,
                // Four maximum-size rows fit. The fifth crosses this target.
                segment_bytes: 4 * (size_of::<Pending>() + 64) + 1,
                row_group_bytes: 512,
                file_bytes: 1 << 20,
            },
            wake: Condvar::new(),
            state: Mutex::new(State {
                queue: VecDeque::with_capacity(events),
                charged: 0,
                flight: false,
                closing: false,
                failed: false,
                accepted_at: Vec::with_capacity(variable::MAX_ROWS),
                outcome: Outcome {
                    epoch: None,
                    reason: Retirement::Closed,
                    early_rows: 0,
                    accepted: 0,
                    committed: 0,
                    suppressed: 0,
                    peak_events: 0,
                    peak_bytes: 0,
                    max_commit_lag: None,
                    receipts: Vec::with_capacity(variable::MAX_ROWS),
                },
                #[cfg(test)]
                hold: false,
                #[cfg(test)]
                hold_reservation: false,
                #[cfg(test)]
                manual: None,
            }),
            #[cfg(test)]
            changed: tokio::sync::Notify::new(),
        }
    }

    fn admit<const VARIABLE: bool>(
        &self,
        gate: &mut SpotGate,
        source: &Identity,
        generation: u64,
        index: usize,
        batch: &projection::Batch<'_>,
    ) -> Result<Admission, Retirement> {
        if generation != source.generation || index != 0 {
            return Err(Retirement::Binding);
        }
        let trade = projection::Binding {
            instrument: source
                .settings()
                .map_err(|_| Retirement::Binding)?
                .instrument(),
            instrument_id: source.instrument_id,
            stream_id: &source.stream_id,
        }
        .project(batch)
        .map_err(|_| Retirement::Binding)?;
        let receipt = batch
            .received_ns
            .and_then(|t| i64::try_from(t).ok())
            .ok_or(Retirement::Binding)?;
        // Applicability follows exchange execution time, including on
        // repeated IDs. No refusal here can change the gate or queue.
        if trade.envelope.system_timestamp_ns != Some(receipt)
            || !source.allows_event(trade.envelope.event_timestamp_ns)
        {
            return Err(Retirement::Binding);
        }
        let marketforge_trades::Id::Number(id) = batch.frame().trades[0].metadata.id else {
            return Err(Retirement::Binding);
        };
        let bytes = charge(&trade);
        // Only accounting and transfer share this lock. The writer never
        // holds it across encoding, filesystem operations or publication.
        let mut s = self.state.lock().unwrap();
        let events = s.queue.len() + usize::from(s.flight);
        if s.failed {
            return Ok(Admission::WriterFailed);
        }
        if s.closing
            || events >= self.limits.events
            || bytes > self.limits.bytes - s.charged
            || s.outcome.accepted
                == if VARIABLE {
                    variable::MAX_ROWS
                } else {
                    TRACE.len()
                }
        {
            return Err(Retirement::Capacity);
        }
        // A new ID must extend the predeclared synthetic trace. C07 owns
        // duplicate and conflict decisions for the retained prefix.
        let next = s.outcome.accepted;
        if !VARIABLE && !TRACE[..next].contains(&id) {
            use marketforge_engine::canonical::TradeSide;
            use marketforge_numerical::Decimal;
            let side = if next.is_multiple_of(2) {
                TradeSide::Sell
            } else {
                TradeSide::Buy
            };
            if id != TRACE[next]
                || trade.side != side
                || trade.envelope.event_timestamp_ns != 1_700_000_000_123_000_000
                || trade.price != Decimal::new(1_234_567, 2)
                || trade.quantity_base != Some(Decimal::new(1, 28))
            {
                return Err(Retirement::Binding);
            }
        }
        let decision = gate
            .admit(generation, batch)
            .map_err(|_| Retirement::Admission)?[0]
            .action;
        match decision {
            Action::Suppress => {
                s.outcome.suppressed = s.outcome.suppressed.saturating_add(1);
                return Ok(Admission::Suppressed);
            }
            Action::Accept => {}
            _ => return Err(Retirement::Admission),
        }
        s.accepted_at.push(Instant::now());
        s.outcome.receipts.push(receipt);
        s.outcome.accepted += 1;
        let position = s.outcome.accepted as u64;
        s.queue.push_back(Pending {
            trade,
            bytes,
            position,
        });
        s.charged += bytes;
        s.outcome.peak_bytes = s.outcome.peak_bytes.max(s.charged);
        s.outcome.peak_events = s.outcome.peak_events.max(events + 1);
        self.wake.notify_one();
        #[cfg(test)]
        self.changed.notify_one();
        Ok(Admission::Accepted(s.outcome.accepted))
    }

    fn now(&self, _s: &State) -> u64 {
        #[cfg(test)]
        if let Some(t) = _s.manual {
            return t;
        }
        self.origin.elapsed().as_nanos().min(u128::from(u64::MAX)) as u64
    }

    fn write(&self, mut writer: storage::Writer) -> io::Result<()> {
        let mut s = self.state.lock().unwrap();
        loop {
            let now = self.now(&s);
            let deadline = writer.deadline();
            let batch = s.queue.pop_front();
            let finish = batch.is_none() && s.closing;
            if batch.is_none() && !finish && deadline.is_none_or(|t| t > now) {
                s = if let Some(t) = deadline {
                    self.wake
                        .wait_timeout(s, Duration::from_nanos(t - now))
                        .unwrap()
                        .0
                } else {
                    self.wake.wait(s).unwrap()
                };
                continue;
            }
            s.flight = batch.is_some();
            #[cfg(test)]
            {
                self.changed.notify_one();
                while s.hold && !s.closing {
                    s = self.wake.wait(s).unwrap();
                }
            }
            let now = self.now(&s);
            drop(s);
            let bytes = batch.as_ref().map_or(0, |b| b.bytes);
            let result = match batch {
                Some(b) => writer.append(b.trade, b.position, b.bytes, now),
                None if finish => writer.seal(),
                None => writer.tick(now),
            };
            let published = Instant::now();
            s = self.state.lock().unwrap();
            s.flight = false;
            s.charged -= bytes;
            let previous = s.outcome.committed;
            if writer.committed() > previous {
                let lag = published.duration_since(s.accepted_at[previous as usize]);
                s.outcome.max_commit_lag =
                    Some(lag.max(s.outcome.max_commit_lag.unwrap_or_default()));
                s.outcome.committed = writer.committed();
            }
            #[cfg(test)]
            self.changed.notify_one();
            if result.is_err() {
                s.failed = true;
            }
            result?;
            if finish {
                return Ok(());
            }
        }
    }
}

// Cancellation also closes the producer. A blocking task cannot be aborted
// safely once it owns an open Parquet segment.
struct Producer(Arc<Handoff>);
impl Drop for Producer {
    fn drop(&mut self) {
        self.0.state.lock().unwrap().closing = true;
        self.0.wake.notify_one();
    }
}

/// Connect only to an explicitly supplied literal loopback socket.
/// A new private temporary root is required. No command-line entry point.
/// Dropping the future before the worker starts cancels queued initialization.
/// Once it starts, keep the root alive until the writer exits. Await this
/// future to observe the committed prefix and preserve receipt evidence.
pub async fn run(root: &Path, peer: Option<SocketAddr>) -> io::Result<Outcome> {
    run_with(root, peer, Arc::new(Handoff::new(7, 8192))).await
}

async fn run_with(
    root: &Path,
    peer: Option<SocketAddr>,
    shared: Arc<Handoff>,
) -> io::Result<Outcome> {
    run_bound::<false>(
        root,
        peer,
        shared,
        binding(),
        Start::Fresh,
        std::future::pending(),
    )
    .await
}

async fn run_bound<const VARIABLE: bool>(
    root: &Path,
    peer: Option<SocketAddr>,
    shared: Arc<Handoff>,
    identity: Identity,
    mode: Start,
    stop: impl Future<Output = Retirement>,
) -> io::Result<Outcome> {
    Ok(run_session::<VARIABLE>(
        root,
        peer,
        shared,
        identity,
        mode,
        stop,
        (live_trades::Unobserved, |_, _: &[u8]| {}, &mut ()),
    )
    .await?
    .outcome)
}

struct Completion {
    outcome: Outcome,
    started: bool,
    acquisition: Option<Retirement>,
    delivered: usize,
    writer: WriterStatus,
}

async fn run_session<const VARIABLE: bool>(
    root: &Path,
    peer: Option<SocketAddr>,
    shared: Arc<Handoff>,
    identity: Identity,
    mode: Start,
    stop: impl Future<Output = Retirement>,
    (confirmed, mut accepted, policy): (
        impl live_trades::Confirmations<1>,
        impl FnMut(usize, &[u8]),
        &mut impl limits::Control,
    ),
) -> io::Result<Completion> {
    let addr = peer
        .filter(|a| a.ip().is_loopback() && a.port() != 0)
        .ok_or_else(|| io::Error::other("explicit loopback socket required"))?;
    let settings = identity.settings()?;
    let mut gate = identity.gate(settings)?;
    let (active, rx) = watch::channel(identity.generation);
    let config = live_trades::Config {
        generation: identity.generation,
        peer: Some(addr),
        active: Some(rx),
        ..Default::default()
    };
    let producer = Producer(shared.clone());
    let mut report = live_trades::Report::default();
    let mut started = false;
    let mut reason = None;
    let mut task = None;
    let acquisition = async {
        let deadline = policy.budget().map(|b| b.deadline);
        let owner = shared.clone();
        let path = root.to_owned();
        let writer_identity = identity.clone();
        let (ready, start) = tokio::sync::oneshot::channel();
        task = Some(tokio::task::spawn_blocking(move || {
            // Stop or cancellation can leave this closure queued. Once
            // initialization starts, never roll back a reserved epoch.
            if ready.is_closed() {
                return Ok(WriterStatus::NotStarted);
            }
            // The pool can free a slot before expiry wakes the async owner.
            if deadline.is_some_and(|t| tokio::time::Instant::now() >= t) {
                let _ = ready.send(Err(Limit::Deadline));
                return Ok(WriterStatus::NotStarted);
            }
            let writer = storage::Writer::new_with_reservation(
                &path,
                writer_identity,
                owner.limits,
                mode,
                |epoch| {
                    let mut state = owner.state.lock().unwrap();
                    state.outcome.epoch = Some(epoch);
                    #[cfg(test)]
                    {
                        owner.changed.notify_one();
                        while state.hold_reservation && !state.closing {
                            state = owner.wake.wait(state).unwrap();
                        }
                    }
                },
            )?;
            if ready.send(Ok(())).is_err() {
                return Ok(WriterStatus::Finished);
            }
            let result = owner.write(writer);
            drop(active);
            result.map(|()| WriterStatus::Finished)
        }));
        match start.await {
            Ok(Ok(())) => {}
            Ok(Err(limit)) => {
                reason = Some(Retirement::Limit(limit));
                return;
            }
            Err(_) => return,
        }
        if !policy.active() {
            reason = Some(Retirement::Limit(Limit::Deadline));
            return;
        }
        started = true;
        let result = live_trades::run_controlled::<Binance, _, _, 1>(
            config,
            [settings],
            &mut report,
            confirmed,
            policy,
            |generation, index, batch| match shared
                .admit::<VARIABLE>(&mut gate, &identity, generation, index, batch)
            {
                Ok(Admission::Accepted(position)) => {
                    accepted(position, batch.frame().bytes);
                    true
                }
                Ok(Admission::Suppressed) => true,
                Ok(Admission::WriterFailed) => false,
                Err(e) => {
                    reason = Some(e);
                    false
                }
            },
        )
        .await;
        // Only this writer owns the generation sender. Its loss (or
        // observing its failure at admission) supplies no peer diagnosis.
        match result {
            Ok(()) => reason = Some(Retirement::Closed),
            Err(live_trades::Error::Retired) => {
                reason = policy.budget().and_then(|b| b.hit).map(Retirement::Limit);
            }
            Err(
                live_trades::Error::Interrupted { retired: true, .. }
                | live_trades::Error::Backpressure,
            ) => {}
            Err(e) => reason = Some(Retirement::Protocol(e.to_string())),
        }
    };
    // Stop wins before spawn and drops the startup receiver or socket
    // before closing the producer. Always join a submitted writer.
    tokio::select! {
        biased;
        stopped = stop => reason = Some(stopped),
        () = acquisition => {}
    }
    drop(producer);
    let result = match task {
        Some(task) => task.await.map_err(io::Error::other)?,
        None => Ok(WriterStatus::NotStarted),
    };
    let mut outcome = shared.state.lock().unwrap().outcome.clone();
    outcome.early_rows = report.early_rows;
    let writer = match result {
        Err(e) => {
            outcome.reason = Retirement::Sink(e.to_string());
            WriterStatus::Failed
        }
        Ok(status) => {
            outcome.reason = reason
                .clone()
                .ok_or_else(|| io::Error::other("missing acquisition outcome"))?;
            status
        }
    };
    Ok(Completion {
        outcome,
        started,
        acquisition: reason,
        delivered: report.rows,
        writer,
    })
}

/// Pin the complete committed loopback prefix using original callback
/// receipts from this run. Fixed-receipt E04.2 fixtures have a separate binding.
pub fn pin_trace(root: &Path, receipts: &[i64]) -> io::Result<Pinned> {
    if receipts.is_empty() || receipts.len() > TRACE.len() {
        return Err(io::Error::other("expected bounded receipt evidence"));
    }
    let identity = binding();
    pin_rows(
        root,
        &identity,
        receipts.len(),
        |i| TRACE[i],
        |path, offset, rows| {
            replay::verify_trace_file(path, offset, rows, &identity, &TRACE, |i| {
                i128::from(receipts[i])
            })
        },
    )
}

fn pin_rows(
    root: &Path,
    identity: &Identity,
    count: usize,
    id: impl Fn(usize) -> u64,
    verify: impl Fn(&Path, usize, usize) -> io::Result<()>,
) -> io::Result<Pinned> {
    let (guard, epoch) = replay::inventory_for(root, identity)?;
    if epoch != 1 {
        return Err(io::Error::other("unexpected loopback epoch"));
    }
    let dir = root.canonicalize()?.join("committed/1");
    let mut pins = Vec::new();
    let mut files = Vec::new();
    let mut first = 0;
    for entry in std::fs::read_dir(&dir)? {
        entry?;
        let ordinal = pins.len() as u64 + 1;
        let segment = dir.join(ordinal.to_string());
        let m = manifest::validate_for(&segment, 1, ordinal, identity)?;
        if m.first != first + 1
            || m.last > count as u64
            || m.first_id != id(first as usize).to_string()
            || m.last_id != id(m.last as usize - 1).to_string()
        {
            return Err(io::Error::other("loopback segment interval mismatch"));
        }
        let lock = spool::existing_lock(&segment.join("pin.lock"))?;
        lock.try_lock_shared()?;
        pins.push(spool::Lease(lock));
        for file in m.files {
            files.push((segment.join(file.path), file.rows as usize));
        }
        first = m.last;
    }
    if first != count as u64 {
        return Err(io::Error::other("missing loopback rows"));
    }
    drop(guard);
    let mut paths = Vec::new();
    let mut offset = 0;
    for (path, rows) in files {
        verify(&path, offset, rows)?;
        paths.push(path);
        offset += rows;
    }
    Ok(Pinned { paths, _pins: pins })
}

#[cfg(test)]
mod oracle;
#[cfg(test)]
mod tests;

pub mod walkthrough;
