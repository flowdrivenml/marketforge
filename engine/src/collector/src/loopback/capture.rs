//! Optional evidence for one finite, awaited v2 capture.
use super::*;
use crate::evidence::Source;
use std::path::PathBuf;
use tokio::sync::oneshot;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WriterStatus {
    /// Initialization was never entered, even if a worker was queued.
    NotStarted,
    /// The writer exited successfully, possibly with an empty reservation.
    Finished,
    /// See [`Outcome::reason`] for the sink error.
    Failed,
}

/// Observations belong to one run in the original private spool. Keep the
/// spool alive through verification. Dropping the outer future loses this report.
pub struct Capture {
    pub outcome: Outcome,
    /// Present only on an explicitly limited attempt.
    pub limits: Option<AcquisitionLimits>,
    /// Processing charges for that attempt. Zero when limits were disabled.
    pub usage: Usage,
    /// C04 was entered. The connection may still have failed.
    pub started: bool,
    /// The peer accepted this subscription on this connection.
    pub confirmed: bool,
    /// C04 rows consumed successfully, including suppressed duplicates.
    pub delivered: usize,
    /// Observed stop, peer close, protocol error or callback refusal. Absent
    /// if the writer failed without an independent acquisition outcome.
    pub acquisition: Option<Retirement>,
    pub writer: WriterStatus,
    root: PathBuf,
    source: Source,
    inputs: Messages,
}

impl Capture {
    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn source(&self) -> &Source {
        &self.source
    }

    pub fn generation(&self) -> u64 {
        self.source.0.generation
    }

    /// The entire allocated payload capacity, including unused bytes.
    pub fn byte_limit(&self) -> usize {
        self.inputs.bytes.capacity()
    }

    pub fn retained_bytes(&self) -> usize {
        self.inputs.bytes.len()
    }

    /// One-based accepted position of the first unavailable input.
    pub fn first_missing(&self) -> Option<usize> {
        (self.inputs.len < self.outcome.accepted).then_some(self.inputs.len + 1)
    }

    /// Complete original messages in accepted order, aligned with the same
    /// prefix of [`Outcome::receipts`]. May include unpublished admissions.
    pub fn messages(&self) -> impl ExactSizeIterator<Item = &[u8]> {
        let mut start = 0;
        self.inputs.ends[..self.inputs.len].iter().map(move |&end| {
            let bytes = &self.inputs.bytes[start..end];
            start = end;
            bytes
        })
    }
}

// One allocation before writer submission. Only offsets occupy fixed storage.
struct Messages {
    bytes: Vec<u8>,
    ends: [usize; variable::MAX_ROWS],
    len: usize,
}

impl Messages {
    fn new(limit: usize) -> io::Result<Self> {
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(limit).map_err(io::Error::other)?;
        if bytes.capacity() != limit {
            return Err(io::Error::other(
                "verification allocation exceeds byte limit",
            ));
        }
        Ok(Self {
            bytes,
            ends: [0; variable::MAX_ROWS],
            len: 0,
        })
    }

    fn record(&mut self, position: usize, raw: &[u8]) {
        // After the first omission no later position can extend this prefix.
        if position != self.len + 1
            || position > self.ends.len()
            || self
                .bytes
                .len()
                .checked_add(raw.len())
                .is_none_or(|end| end > self.bytes.capacity())
        {
            return;
        }
        self.bytes.extend_from_slice(raw);
        self.ends[self.len] = self.bytes.len();
        self.len += 1;
    }
}

impl Source {
    /// As [`Source::run`], reserving `byte_limit` bytes for complete original
    /// JSON messages and a fixed table of [`variable::MAX_ROWS`] end offsets.
    /// Zero disables payload retention. Exhaustion never retires acquisition.
    pub async fn run_observed(
        &self,
        root: &Path,
        peer: Option<SocketAddr>,
        stop: oneshot::Receiver<()>,
        byte_limit: usize,
    ) -> io::Result<Capture> {
        self.observe(
            root,
            peer,
            stop,
            byte_limit,
            Start::Fresh,
            variable::handoff(),
        )
        .await
    }

    /// As [`Source::restart`], with fresh evidence and the same bounds as
    /// [`Source::run_observed`]. Await the result to observe writer exit.
    pub async fn restart_observed(
        &self,
        root: &Path,
        peer: Option<SocketAddr>,
        stop: oneshot::Receiver<()>,
        byte_limit: usize,
    ) -> io::Result<Capture> {
        self.observe(
            root,
            peer,
            stop,
            byte_limit,
            Start::Restart,
            variable::handoff(),
        )
        .await
    }

    pub(super) async fn observe(
        &self,
        root: &Path,
        peer: Option<SocketAddr>,
        stop: oneshot::Receiver<()>,
        byte_limit: usize,
        mode: Start,
        shared: Arc<Handoff>,
    ) -> io::Result<Capture> {
        self.capture_with(
            root,
            peer,
            variable::retirement(stop),
            byte_limit,
            (mode, shared),
            (),
        )
        .await
    }

    /// Start a fresh observed v2 run with independent processing and JSON
    /// storage limits. The deadline covers startup and acquisition. Await
    /// the writer even after retirement to account for the final publication.
    pub async fn run_limited(
        &self,
        root: &Path,
        peer: Option<SocketAddr>,
        stop: oneshot::Receiver<()>,
        byte_limit: usize,
        limits: AcquisitionLimits,
    ) -> io::Result<Capture> {
        self.observe_limited(
            root,
            peer,
            stop,
            byte_limit,
            (Start::Fresh, variable::handoff()),
            limits,
        )
        .await
    }

    /// Like [`Source::run_limited`] in a matching initialized spool.
    /// All input accounting and the deadline start anew.
    pub async fn restart_limited(
        &self,
        root: &Path,
        peer: Option<SocketAddr>,
        stop: oneshot::Receiver<()>,
        byte_limit: usize,
        limits: AcquisitionLimits,
    ) -> io::Result<Capture> {
        self.observe_limited(
            root,
            peer,
            stop,
            byte_limit,
            (Start::Restart, variable::handoff()),
            limits,
        )
        .await
    }

    pub(super) async fn observe_limited(
        &self,
        root: &Path,
        peer: Option<SocketAddr>,
        stop: oneshot::Receiver<()>,
        byte_limit: usize,
        writer: (Start, Arc<Handoff>),
        limits: AcquisitionLimits,
    ) -> io::Result<Capture> {
        let budget = limits::Budget::new(limits)?;
        self.capture_with(
            root,
            peer,
            limits::until(stop, budget.deadline),
            byte_limit,
            writer,
            budget,
        )
        .await
    }

    async fn capture_with(
        &self,
        root: &Path,
        peer: Option<SocketAddr>,
        stop: impl Future<Output = Retirement>,
        byte_limit: usize,
        (mode, shared): (Start, Arc<Handoff>),
        mut policy: impl limits::Control,
    ) -> io::Result<Capture> {
        let root = std::path::absolute(root)?;
        let mut inputs = Messages::new(byte_limit)?;
        let mut confirmed = false;
        let run = run_session::<true>(
            &root,
            peer,
            shared,
            self.0.clone(),
            mode,
            stop,
            (
                |_: usize| confirmed = true,
                |pos, raw: &[u8]| inputs.record(pos, raw),
                &mut policy,
            ),
        )
        .await?;
        Ok(Capture {
            outcome: run.outcome,
            limits: policy.budget().map(|b| b.limits),
            usage: policy.budget().map(|b| b.usage).unwrap_or_default(),
            started: run.started,
            confirmed,
            delivered: run.delivered,
            acquisition: run.acquisition,
            writer: run.writer,
            root,
            source: self.clone(),
            inputs,
        })
    }
}
