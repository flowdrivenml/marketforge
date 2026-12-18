//! Optional single-session reporting. Only fixed-size facts cross the writer boundary.
use crate::live_trades::Report;
use marketforge_observability::{FrameMetrics, Health};
use marketforge_sdk::observability::{Observe, Signal};
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::mpsc::{self, RecvTimeoutError},
    time::{Duration, Instant, SystemTime},
};
use tokio::sync::watch;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Info,
    Warning,
}

#[derive(Clone, Copy)]
pub struct Outputs {
    pub component: &'static str,
    pub interval: Duration,
    pub metrics: bool,
    pub health: bool,
    pub shutdown: bool,
    pub terminal: bool,
    pub connectivity: Option<Severity>,
    pub integrity: Option<Severity>,
}

impl Outputs {
    pub fn trades() -> Self {
        Self {
            component: "trades",
            interval: Duration::from_secs(1),
            metrics: true,
            health: true,
            shutdown: true,
            terminal: false,
            connectivity: Some(Severity::Info),
            integrity: Some(Severity::Warning),
        }
    }

    fn accepts(self, signal: Signal) -> Option<Severity> {
        use Severity::*;
        let (threshold, level) = match signal {
            Signal::Connected | Signal::Disconnected => (self.connectivity, Info),
            Signal::Stalled => (self.connectivity, Warning),
            Signal::Invalidated | Signal::Rejected => (self.integrity, Warning),
            Signal::Activity | Signal::Progress => return None,
        };
        (level >= threshold?).then_some(level)
    }
}

#[derive(Clone, Copy, Default)]
struct Snapshot {
    connected: bool,
    live: bool,
    valid: bool,
    degraded: bool,
    frames: usize,
    rows: usize,
    early: usize,
    lost: u64,
}

pub struct Session {
    pub report: Report,
    health: Health,
    outputs: Outputs,
    lost: u64,
    events: mpsc::SyncSender<(Signal, Severity, Instant)>,
    latest: watch::Sender<Snapshot>,
    done: mpsc::Receiver<io::Result<()>>,
}

impl Session {
    pub fn start(root: &Path, outputs: Outputs) -> io::Result<Self> {
        if outputs.component.is_empty()
            || outputs.component.len() > 128
            || outputs.interval < Duration::from_millis(1)
            || outputs.interval > Duration::from_secs(86400)
        {
            return Err(io::Error::other(
                "expected a component name and an interval from 1 ms to one day",
            ));
        }
        let writer = Writer::new(root, outputs)?;
        let (events, rx) = mpsc::sync_channel(64);
        let (latest, snapshots) = watch::channel(Snapshot::default());
        let (completion, done) = mpsc::channel();
        std::thread::Builder::new()
            .name("live-reports".into())
            .spawn(move || {
                let _ = completion.send(writer.run(rx, snapshots));
            })?;
        Ok(Self {
            report: Report::default(),
            health: Health::default(),
            outputs,
            lost: 0,
            events,
            latest,
            done,
        })
    }

    /// Retire the writer outside the async session, even on a failed connection.
    pub fn finish(self) -> io::Result<Report> {
        drop(self.events);
        self.done
            .recv_timeout(Duration::from_secs(2))
            .map_err(|error| match error {
                RecvTimeoutError::Disconnected => io::Error::other("writer stopped"),
                RecvTimeoutError::Timeout => {
                    io::Error::new(io::ErrorKind::TimedOut, "report drain")
                }
            })??;
        Ok(self.report)
    }
}

impl FrameMetrics for Session {
    type Receipt = ();
    type Start = Instant;
    type Decoded = Duration;
    type Call = Instant;
    fn signal(&mut self, signal: Signal) {
        self.health.observe(signal);
        if let Some(level) = self.outputs.accepts(signal)
            && self
                .events
                .try_send((signal, level, Instant::now()))
                .is_err()
        {
            self.lost = self.lost.saturating_add(1);
        }
        // The reader copies the entire value before it does any formatting or I/O.
        self.latest.send_replace(Snapshot {
            connected: self.health.connected,
            live: self.health.live,
            valid: self.health.valid,
            degraded: self.health.degraded,
            frames: self.report.frames,
            rows: self.report.rows,
            early: self.report.early_rows,
            lost: self.lost,
        });
    }
    fn received(&mut self) {}
    fn begin(&mut self) -> Instant {
        self.report.begin()
    }
    fn decoded(&self, start: Instant) -> Duration {
        self.report.decoded(start)
    }
    fn early(&mut self, rows: usize) {
        self.report.early(rows);
        self.latest
            .send_modify(|s| s.early = self.report.early_rows);
    }
    fn calling(&mut self) -> Instant {
        self.report.calling()
    }
    fn delivered(&mut self, receipt: (), decoded: Duration, call: Instant, rows: usize) {
        self.report.delivered(receipt, decoded, call, rows);
        self.signal(Signal::Progress);
    }
}

// A full destination is retired separately. Never split a record at the limit.
struct Log {
    file: File,
    remaining: usize,
}

impl Log {
    fn append(&mut self, data: &Value) -> io::Result<()> {
        let line = format!("{data}\n");
        self.remaining = self
            .remaining
            .checked_sub(line.len())
            .ok_or_else(|| io::Error::other("report file limit reached"))?;
        self.file.write_all(line.as_bytes())
    }
}

struct Writer {
    outputs: Outputs,
    root: PathBuf,
    metrics: Option<Log>,
    events: Option<Log>,
    start: Instant,
    failure: Option<io::Error>,
}

fn publish(root: &Path, name: &str, data: &Value) -> io::Result<()> {
    let tmp = root.join(format!(".{name}.tmp"));
    let mut file = File::create_new(&tmp)?;
    writeln!(file, "{data}")?;
    file.sync_all()?;
    fs::rename(tmp, root.join(name))
}

impl Writer {
    fn new(root: &Path, outputs: Outputs) -> io::Result<Self> {
        fs::create_dir(root)?;
        let open = |name| {
            File::create_new(root.join(name)).map(|file| Log {
                file,
                remaining: 16 * 1024 * 1024,
            })
        };
        let diagnostics = outputs.connectivity.is_some() || outputs.integrity.is_some();
        Ok(Self {
            outputs,
            root: root.into(),
            metrics: outputs.metrics.then(|| open("metrics.jsonl")).transpose()?,
            events: diagnostics.then(|| open("events.jsonl")).transpose()?,
            start: Instant::now(),
            failure: None,
        })
    }

    fn snapshot(&mut self, s: Snapshot, running: bool) {
        let mut data = json!({
            "version": 1, "component": self.outputs.component, "pid": std::process::id(),
            "interval_ns": self.outputs.interval.as_nanos(),
            "elapsed_ns": self.start.elapsed().as_nanos(),
            "unix_ms": SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).ok().map(|t| t.as_millis()),
            "running": running, "connected": running && s.connected,
            "live": running && s.live, "valid": running && s.valid,
            "ready": running && s.live && s.valid && !s.degraded,
            "degraded": s.degraded, "frames": s.frames, "rows": s.rows,
            "early_rows": s.early, "lost_events": s.lost,
        });
        if self.outputs.terminal
            && let Err(error) = writeln!(io::stderr(), "{data}")
        {
            self.failure.get_or_insert(error);
            self.outputs.terminal = false;
        }
        if let Some(file) = &mut self.metrics
            && let Err(error) = file.append(&data)
        {
            self.failure.get_or_insert(error);
            self.metrics = None;
        }
        if self.outputs.health
            && let Err(error) = publish(&self.root, "health.json", &data)
        {
            self.failure.get_or_insert(error);
            self.outputs.health = false;
        }
        if !running && self.outputs.shutdown {
            data["reporting_error"] = self.failure.is_some().into();
            if let Err(error) = publish(&self.root, "shutdown.json", &data) {
                self.failure.get_or_insert(error);
            }
        }
    }

    fn run(
        mut self,
        rx: mpsc::Receiver<(Signal, Severity, Instant)>,
        latest: watch::Receiver<Snapshot>,
    ) -> io::Result<()> {
        let mut next = self.start;
        loop {
            if Instant::now() >= next {
                let snapshot = *latest.borrow();
                self.snapshot(snapshot, true);
                next = Instant::now() + self.outputs.interval;
            }
            match rx.recv_timeout(next.saturating_duration_since(Instant::now())) {
                Ok((signal, level, at)) => {
                    if let Some(file) = &mut self.events {
                        let event = json!({
                            "version": 1, "component": self.outputs.component,
                            "elapsed_ns": at.duration_since(self.start).as_nanos(),
                            "severity": if level == Severity::Warning { "warning" } else { "info" },
                            "event": format!("{signal:?}"),
                        });
                        if let Err(error) = file.append(&event) {
                            self.failure.get_or_insert(error);
                            self.events = None;
                        }
                    }
                }
                Err(RecvTimeoutError::Timeout) => (),
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        let final_state = *latest.borrow();
        self.snapshot(final_state, false);
        self.failure.map_or(Ok(()), Err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn independently_selected_outputs_survive_a_sink_failure() {
        let root = std::env::temp_dir().join(format!("mf-sink-{}", std::process::id()));
        let mut outputs = Outputs::trades();
        outputs.connectivity = None;
        outputs.metrics = false;
        assert!(outputs.accepts(Signal::Stalled).is_none());
        assert!(outputs.accepts(Signal::Rejected) == Some(Severity::Warning));
        let mut writer = Writer::new(&root, outputs).unwrap();
        assert!(!root.join("metrics.jsonl").exists());
        fs::create_dir(root.join("health.json")).unwrap();
        let log = writer.events.as_mut().unwrap();
        log.remaining = 3;
        log.append(&json!({})).unwrap();
        assert!(log.append(&json!({})).is_err());
        assert_eq!(fs::read(root.join("events.jsonl")).unwrap(), b"{}\n");
        writer.snapshot(
            Snapshot {
                frames: 2,
                rows: 4,
                valid: true,
                live: true,
                ..Snapshot::default()
            },
            false,
        );
        assert!(writer.failure.is_some());
        let report: Value =
            serde_json::from_slice(&fs::read(root.join("shutdown.json")).unwrap()).unwrap();
        assert_eq!(report["rows"], 4);
        assert_eq!(report["reporting_error"], true);
        assert_eq!(report["ready"], false);
        assert_eq!(report["valid"], false);
        fs::remove_dir_all(root).unwrap();
    }
}
