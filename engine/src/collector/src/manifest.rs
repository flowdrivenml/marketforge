//! Revalidate a complete fixture segment while the caller owns inventory.lock.
use std::{
    fs::{self, File},
    io::{self, Read},
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
};

use serde::Deserialize;
use serde_json::Value;

const MAX_MANIFEST: u64 = 64 * 1024;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Payload {
    pub path: String,
    pub rows: u64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Manifest {
    version: u64,
    pub epoch: u64,
    ordinal: u64,
    pub(crate) identity: crate::Identity,
    feed: String,
    symbol: String,
    granularity: String,
    schema: String,
    normalization: String,
    integrity: String,
    coverage: String,
    durable: bool,
    pub first: u64,
    pub last: u64,
    pub rows: u64,
    pub first_id: String,
    pub last_id: String,
    pub files: Vec<Payload>,
    // Snapshot evidence for discovery-to-selection equality. Never read these
    // fields from the wire or rely on metadata to prove financial contents.
    #[serde(skip)]
    original: Vec<u8>,
    #[serde(skip)]
    members: Vec<Member>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Member {
    device: u64,
    inode: u64,
    size: u64,
    changed: (i64, i64),
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid fixture segment")
}

fn member(path: &Path, device: u64) -> io::Result<Member> {
    let m = path.symlink_metadata()?;
    if !m.is_file() || m.nlink() != 1 || m.dev() != device {
        return Err(invalid());
    }
    Ok(Member {
        device,
        inode: m.ino(),
        size: m.len(),
        changed: (m.ctime(), m.ctime_nsec()),
    })
}

impl Manifest {
    pub fn paths(&self, dir: &Path) -> Vec<PathBuf> {
        self.files.iter().map(|file| dir.join(&file.path)).collect()
    }

    fn check(&self, identity: &crate::Identity, epoch: u64, ordinal: u64) -> io::Result<()> {
        if self.version != identity.version()
            || epoch == 0
            || ordinal == 0
            || self.epoch != epoch
            || self.ordinal != ordinal
            || &self.identity != identity
            || self.feed != "BinanceTrade"
            || self.symbol != "BTCUSDT"
            || self.granularity != "individual"
            || self.schema != "trade/1"
            || self.normalization != "spot-json/1"
            || self.integrity != "TradeGate/1"
            || self.coverage != "unknown"
            || self.durable
            || self.first < ordinal
            || (ordinal == 1 && self.first != 1)
            || self.rows == 0
            || self.first.checked_add(self.rows - 1) != Some(self.last)
            || (self.rows == 1 && self.first_id != self.last_id)
        {
            return Err(invalid());
        }
        for id in [&self.first_id, &self.last_id] {
            if id.parse::<u64>().map_err(|_| invalid())?.to_string() != *id {
                return Err(invalid());
            }
        }
        let mut total = 0u64;
        for (i, file) in self.files.iter().enumerate() {
            if file.path != format!("part-{i:06}.parquet") || file.rows == 0 {
                return Err(invalid());
            }
            total = total.checked_add(file.rows).ok_or_else(invalid)?;
        }
        if total != self.rows {
            return Err(invalid());
        }
        Ok(())
    }
}

pub(crate) fn validate(dir: &Path, epoch: u64, ordinal: u64) -> io::Result<Manifest> {
    validate_for(dir, epoch, ordinal, &crate::source())
}

pub(crate) fn validate_for(
    dir: &Path,
    epoch: u64,
    ordinal: u64,
    identity: &crate::Identity,
) -> io::Result<Manifest> {
    let meta = dir.symlink_metadata()?;
    if !meta.is_dir() {
        return Err(invalid());
    }
    let path = dir.join("manifest.json");
    let descriptor = member(&path, meta.dev())?;
    if descriptor.size > MAX_MANIFEST {
        return Err(invalid());
    }
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_MANIFEST + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 != descriptor.size {
        return Err(invalid());
    }
    // Derived structs also accept positional arrays. Check shape separately,
    // then decode typed fields from original bytes to catch repeated keys.
    let shape: Value = serde_json::from_slice(&bytes)?;
    // An explicit null would otherwise deserialize as absent in v1.
    let evidence = shape["identity"].get("evidence");
    if !shape["identity"].is_object()
        || evidence.map(Value::is_object) != (identity.version() == 2).then_some(true)
        || !shape["files"]
            .as_array()
            .is_some_and(|files| files.iter().all(Value::is_object))
    {
        return Err(invalid());
    }
    let mut manifest: Manifest = serde_json::from_slice(&bytes)?;
    manifest.check(identity, epoch, ordinal)?;
    let pin = member(&dir.join("pin.lock"), meta.dev())?;
    if pin.size != 0 {
        return Err(invalid());
    }
    manifest.original = bytes;
    manifest.members.extend([descriptor, pin]);
    for file in &manifest.files {
        let payload = member(&dir.join(&file.path), meta.dev())?;
        if payload.size == 0 {
            return Err(invalid());
        }
        manifest.members.push(payload);
    }
    // Every expected name was checked above, so one more entry is enough.
    let mut entries = fs::read_dir(dir)?;
    for _ in &manifest.members {
        entries.next().transpose()?.ok_or_else(invalid)?;
    }
    if entries.next().transpose()?.is_some() {
        return Err(invalid());
    }
    Ok(manifest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reject_ambiguous_malformed_and_unbounded_manifests() {
        let temp = tempfile::tempdir().unwrap();
        crate::fixture(temp.path()).unwrap();
        let dir = temp.path().join("committed/1/1");
        let path = dir.join("manifest.json");
        let raw = fs::read_to_string(&path).unwrap();
        let check = |bytes: &str| {
            fs::write(&path, bytes).unwrap();
            assert!(validate(&dir, 1, 1).is_err());
        };
        validate(&dir, 1, 1).unwrap();
        for field in ["version", "revision", "rows"] {
            let key = format!(r#""{field}":"#);
            check(&raw.replacen(&key, &format!("{key}0,{key}"), 1));
        }
        check(&raw[..raw.len() - 1]);
        check(&format!("{raw}{}", " ".repeat(MAX_MANIFEST as usize)));
        for (pointer, value) in [
            ("/version", json!(2)),
            ("/durable", json!(true)),
            ("/coverage", json!("verified")),
            ("/epoch", json!(2)),
            ("/ordinal", json!(2)),
            ("/first", json!(0)),
            ("/last", json!(u64::MAX)),
            ("/rows", json!(0)),
            ("/first_id", json!("01")),
            ("/identity/revision", json!(9)),
            ("/integrity", json!("other")),
            ("/identity", json!(["fixture.binance.spot.trade", 41, 7, 1])),
            ("/files/0", json!(["part-000000.parquet", 1])),
            ("/files/0/path", json!("../part-000000.parquet")),
            ("/files/0/rows", json!(u64::MAX)),
        ] {
            let mut v: Value = serde_json::from_str(&raw).unwrap();
            *v.pointer_mut(pointer).unwrap() = value;
            check(&v.to_string());
        }
    }

    #[test]
    fn reject_unlisted_and_aliased_members() {
        let temp = tempfile::tempdir().unwrap();
        crate::fixture(temp.path()).unwrap();
        let dir = temp.path().join("committed/1/1");
        let extra = dir.join("extra");
        File::create_new(&extra).unwrap();
        assert!(validate(&dir, 1, 1).is_err());
        fs::remove_file(extra).unwrap();
        for file in ["part-000000.parquet", "pin.lock", "manifest.json"] {
            let p = dir.join(file);
            let original = temp.path().join(file);
            fs::rename(&p, &original).unwrap();
            std::os::unix::fs::symlink(&original, &p).unwrap();
            assert!(validate(&dir, 1, 1).is_err());
            fs::remove_file(&p).unwrap();
            fs::hard_link(&original, &p).unwrap();
            assert!(validate(&dir, 1, 1).is_err());
            fs::remove_file(original).unwrap();
            validate(&dir, 1, 1).unwrap();
        }
    }
}
