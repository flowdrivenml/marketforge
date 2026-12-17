//! Explicit retention for cooperating users of a private fixture spool.
use std::{
    collections::BTreeSet,
    fs::{self, TryLockError},
    io,
    path::Path,
};

use crate::{
    replay::{Inventory, Selection},
    spool::{Lease, existing_lock, vacant},
};

#[derive(Debug)]
pub struct Report {
    /// An existing reader or another process still holds this pin.
    pub blocked: Vec<Selection>,
    /// Both detachment and cleanup succeeded.
    pub removed: Vec<Selection>,
}

/// Retire only explicit, still-current fixture segments. An I/O failure
/// during rename or cleanup may leave detached segments in trash. Rediscover
/// before another operation. Never restore detached data on startup.
pub fn retire(root: &Path, candidates: &[Selection]) -> io::Result<Report> {
    retire_for(&Inventory::Fixed, root, candidates)
}

pub(crate) fn retire_for(
    inventory: &Inventory,
    root: &Path,
    candidates: &[Selection],
) -> io::Result<Report> {
    retire_with(inventory, root, candidates, |path| fs::remove_dir_all(path))
}

fn retire_with(
    inventory: &Inventory,
    root: &Path,
    candidates: &[Selection],
    cleanup: impl Fn(&Path) -> io::Result<()>,
) -> io::Result<Report> {
    let mut report = Report {
        blocked: Vec::new(),
        removed: Vec::new(),
    };
    let mut eligible = Vec::new();
    let mut seen = BTreeSet::new();
    let guard = inventory.lock(root)?;
    // Validate the entire request before the first irreversible change.
    for candidate in candidates {
        let key = (candidate.epoch, candidate.ordinal);
        if !seen.insert(key) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "duplicate retention candidate",
            ));
        }
        inventory.revalidate(root, candidate)?;
        let dir = candidate.dir(root);
        let pin = existing_lock(&dir.join("pin.lock"))?;
        match pin.try_lock() {
            Ok(()) => {
                let pin = Lease(pin);
                let trash = root
                    .join("trash")
                    .join(format!("segment-{}-{}", key.0, key.1));
                vacant(&trash)?;
                eligible.push((candidate, pin, trash));
            }
            Err(TryLockError::WouldBlock) => report.blocked.push(candidate.clone()),
            Err(TryLockError::Error(error)) => return Err(error),
        }
    }
    for (segment, _pin, trash) in &eligible {
        fs::rename(segment.dir(root), trash)?;
    }
    drop(guard);
    for (segment, _pin, trash) in eligible {
        cleanup(&trash).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("cleanup of {} failed: {error}", trash.display()),
            )
        })?;
        report.removed.push(segment.clone());
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{discover, fixture, restart_fixture};
    use std::{
        env,
        process::{self, Command},
        thread,
        time::{Duration, Instant},
    };

    #[test]
    fn retention_skips_pins_and_preserves_empty_reservations() {
        let spool = tempfile::tempdir().unwrap();
        let root = spool.path();
        fixture(root).unwrap();
        let all = discover(root).unwrap();
        let pin = existing_lock(&all[0].dir(root).join("pin.lock")).unwrap();
        pin.lock_shared().unwrap();
        let report = retire(root, &all).unwrap();
        assert_eq!(report.blocked, all[..1]);
        assert_eq!(report.removed, all[1..]);
        assert_eq!(discover(root).unwrap(), all[..1]);
        pin.unlock().unwrap();
        assert!(retire(root, &all).is_err());
        assert_eq!(retire(root, &all[..1]).unwrap().removed, all[..1]);
        assert!(root.join("committed/1").is_dir());
        assert!(discover(root).unwrap().is_empty());
        restart_fixture(root).unwrap();
        assert_eq!(discover(root).unwrap()[0].epoch, 2);
    }

    #[test]
    fn retention_preflight_and_cleanup_errors_are_not_contention() {
        let spool = tempfile::tempdir().unwrap();
        let root = spool.path();
        fixture(root).unwrap();
        let all = discover(root).unwrap();
        assert!(retire(root, &[all[0].clone(), all[0].clone()]).is_err());
        let occupied = root.join("trash/segment-1-2");
        fs::create_dir(&occupied).unwrap();
        assert_eq!(
            retire(root, &all).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(discover(root).unwrap(), all);
        let error = retire_with(&Inventory::Fixed, root, &all[..1], |_| {
            let file = existing_lock(&root.join("inventory.lock"))?;
            file.try_lock().unwrap();
            Err(io::ErrorKind::PermissionDenied.into())
        })
        .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        assert!(root.join("trash/segment-1-1/manifest.json").is_file());
        assert_eq!(discover(root).unwrap(), all[1..]);
    }

    #[test]
    fn interrupted_after_rename_never_reappears() {
        const CHILD: &str = "MARKETFORGE_E042_TRASH_CHILD";
        if let Some(root) = env::var_os(CHILD) {
            let root = Path::new(&root);
            // Create a fresh fixture here, never operate on pre-existing data.
            fixture(root).unwrap();
            let all = discover(root).unwrap();
            retire_with(&Inventory::Fixed, root, &all[..1], |_| process::exit(86)).unwrap();
            panic!("cleanup hook not reached");
        }
        let spool = tempfile::tempdir().unwrap();
        let root = spool.path();
        let mut child = Command::new(env::current_exe().unwrap())
            .args(["--exact", thread::current().name().unwrap(), "--nocapture"])
            .env(CHILD, root)
            .spawn()
            .unwrap();
        let limit = Instant::now() + Duration::from_secs(8);
        loop {
            if let Some(status) = child.try_wait().unwrap() {
                assert_eq!(status.code(), Some(86));
                break;
            }
            if Instant::now() >= limit {
                let _ = child.kill();
                child.wait().unwrap();
                panic!("retention child timed out");
            }
            thread::sleep(Duration::from_millis(5));
        }
        restart_fixture(root).unwrap();
        assert!(root.join("trash/segment-1-1/manifest.json").is_file());
        let keys: Vec<_> = discover(root)
            .unwrap()
            .iter()
            .map(|s| (s.epoch, s.ordinal))
            .collect();
        assert_eq!(keys, [(1, 2), (1, 3), (2, 1), (2, 2), (2, 3)]);
    }
}
