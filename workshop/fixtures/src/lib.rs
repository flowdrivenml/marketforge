//! Development-only, single-attempt public market-data acquisition.
//! Complete payloads are persisted before any optional interpretation.
mod http;
mod socket;
pub use http::{derivative_sample, get, instrument, ticker_url};
pub use socket::websocket;

use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use tokio::time::Instant;

const MAX_BYTES: usize = 128 << 20;
const MAX_RECORDS: usize = 4096;
const MAX_METADATA: usize = 16 << 20;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid acquisition configuration")]
    Configuration,
    #[error("cannot establish UTC timestamp")]
    Clock,
    #[error("invalid or corrupted capture")]
    Integrity,
    #[error("fixture storage: {0}")]
    Storage(#[from] std::io::Error),
    #[error("manifest serialization: {0}")]
    Json(#[from] serde_json::Error),
    #[error("subscription: {0}")]
    Subscription(#[from] marketforge_subscription::Error),
}

pub struct Capture {
    /// Fresh directory, one physical connection attempt per directory.
    pub directory: PathBuf,
    /// Caller-supplied run identity, source revision and acquisition parameters.
    pub provenance: Value,
    pub duration: Duration,
    pub max_messages: usize,
    /// Total payload budget across both directions. Metadata is separately bounded.
    pub max_bytes: usize,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Manifest {
    pub version: u8,
    pub catalog: String,
    pub endpoint: String,
    pub provenance: Value,
    pub started_utc_ns: u64,
    pub duration_ns: u64,
    pub max_messages: usize,
    pub max_bytes: usize,
    pub connected: bool,
    pub status: Option<u16>,
    pub outcome: String,
    pub states: Vec<String>,
    pub records: Vec<Record>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Record {
    pub ordinal: usize,
    pub utc_ns: u64,
    pub elapsed_ns: u64,
    pub direction: String,
    pub kind: String,
    pub bytes: usize,
    pub sha256: String,
    pub annotation: Value,
}

fn unix_time() -> Result<Duration, Error> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Error::Clock)
}

fn nanos(d: Duration) -> Result<u64, Error> {
    d.as_nanos().try_into().map_err(|_| Error::Clock)
}

fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn create(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    File::create_new(path)?.write_all(bytes)?;
    Ok(())
}

struct Journal {
    directory: PathBuf,
    start: Instant,
    end: Instant,
    remaining: usize,
    manifest: Manifest,
}

impl Journal {
    fn open(c: Capture, endpoint: &str) -> Result<Self, Error> {
        if c.duration.is_zero()
            || c.duration > Duration::from_secs(600)
            || !(2..=MAX_RECORDS).contains(&c.max_messages)
            || !(1..=MAX_BYTES).contains(&c.max_bytes)
            || !c.provenance.is_object()
            || serde_json::to_vec(&c.provenance)?.len() > 64 << 10
            || endpoint.len() > 64 << 10
        {
            return Err(Error::Configuration);
        }
        let start = Instant::now();
        let manifest = Manifest {
            version: 1,
            catalog: marketforge_exchanges::REVISION.into(),
            endpoint: endpoint.into(),
            provenance: c.provenance,
            started_utc_ns: nanos(unix_time()?)?,
            duration_ns: nanos(c.duration)?,
            max_messages: c.max_messages,
            max_bytes: c.max_bytes,
            connected: false,
            status: None,
            outcome: "incomplete".into(),
            states: vec![],
            records: vec![],
        };
        fs::create_dir(&c.directory)?;
        create(
            &c.directory.join("pending.json"),
            &serde_json::to_vec(&manifest)?,
        )?;
        Ok(Self {
            directory: c.directory,
            start,
            end: start + c.duration,
            remaining: c.max_bytes,
            manifest,
        })
    }

    fn exhausted(&self) -> Option<&'static str> {
        if self.manifest.records.len() >= self.manifest.max_messages {
            Some("message_limit")
        } else if self.remaining == 0 {
            Some("byte_limit")
        } else if Instant::now() >= self.end {
            Some("duration")
        } else {
            None
        }
    }

    fn record(&mut self, direction: &str, kind: &str, data: &[u8]) -> Result<usize, Error> {
        let ordinal = self.manifest.records.len();
        if ordinal >= self.manifest.max_messages || data.len() > self.remaining {
            return Err(Error::Configuration);
        }
        let utc_ns = nanos(unix_time()?)?;
        let elapsed_ns = nanos(self.start.elapsed())?;
        create(&self.directory.join(format!("{ordinal}.bin")), data)?;
        self.remaining -= data.len();
        self.manifest.records.push(Record {
            ordinal,
            utc_ns,
            elapsed_ns,
            direction: direction.into(),
            kind: kind.into(),
            bytes: data.len(),
            sha256: digest(data),
            annotation: Value::Null,
        });
        Ok(ordinal)
    }

    fn finish(mut self, outcome: impl Into<String>) -> Result<Manifest, Error> {
        self.manifest.outcome = outcome.into();
        let bytes = serde_json::to_vec(&self.manifest)?;
        if bytes.len() > MAX_METADATA {
            return Err(Error::Configuration);
        }
        create(&self.directory.join("manifest.json"), &bytes)?;
        create(
            &self.directory.join("manifest.sha256"),
            digest(&bytes).as_bytes(),
        )?;
        fs::remove_file(self.directory.join("pending.json"))?;
        Ok(self.manifest)
    }
}

fn bounded_read(path: &Path, limit: usize) -> Result<Vec<u8>, Error> {
    if !path.symlink_metadata()?.is_file() {
        return Err(Error::Integrity);
    }
    let mut bytes = Vec::new();
    File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(Error::Integrity);
    }
    Ok(bytes)
}

/// Authenticate local integrity before handing any complete records to callers.
/// Retain the manifest digest separately when provenance must be pinned.
pub fn replay(directory: &Path) -> Result<(Manifest, Vec<Vec<u8>>), Error> {
    if directory.join("pending.json").try_exists()? {
        return Err(Error::Integrity);
    }
    let bytes = bounded_read(&directory.join("manifest.json"), MAX_METADATA)?;
    if digest(&bytes).as_bytes() != bounded_read(&directory.join("manifest.sha256"), 64)? {
        return Err(Error::Integrity);
    }
    let m: Manifest = serde_json::from_slice(&bytes)?;
    if m.version != 1
        || m.max_bytes > MAX_BYTES
        || m.max_messages > MAX_RECORDS
        || m.records.len() > m.max_messages
        || m.outcome == "incomplete"
    {
        return Err(Error::Integrity);
    }
    let mut left = m.max_bytes;
    let mut last = 0;
    let mut records = Vec::new();
    for (i, r) in m.records.iter().enumerate() {
        if r.ordinal != i || r.elapsed_ns < last || r.bytes > left {
            return Err(Error::Integrity);
        }
        let data = bounded_read(&directory.join(format!("{i}.bin")), r.bytes)?;
        if data.len() != r.bytes || digest(&data) != r.sha256 {
            return Err(Error::Integrity);
        }
        left -= r.bytes;
        last = r.elapsed_ns;
        records.push(data);
    }
    Ok((m, records))
}
