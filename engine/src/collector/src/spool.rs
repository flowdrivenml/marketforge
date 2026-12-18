//! Single-stream offline spools on a private local Linux filesystem.
//! Advisory locks coordinate cooperating processes. No crash durability claim.
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

#[derive(Clone, Copy)]
pub(crate) enum Start {
    Fresh,
    Restart,
}

pub(crate) struct Spool {
    root: PathBuf,
    pub(crate) epoch: u64,
    // Preserve this exact open file description until the writer is dropped.
    _writer: Lease,
}

pub(crate) struct Lease(pub(crate) File);

impl Drop for Lease {
    fn drop(&mut self) {
        // Close alone can leave a transient lock if another thread has forked
        // a child that has yet to exec. File drop still closes on unlock error.
        let _ = self.0.unlock();
    }
}

pub(crate) fn directory(path: &Path) -> io::Result<()> {
    if !path.symlink_metadata()?.is_dir() {
        return Err(io::Error::other("expected a spool directory"));
    }
    Ok(())
}

pub(crate) fn existing_lock(path: &Path) -> io::Result<File> {
    if !path.symlink_metadata()?.is_file() {
        return Err(io::Error::other("expected a spool lock file"));
    }
    let file = File::options().read(true).write(true).open(path)?;
    // A second open of the writer inode as inventory.lock would wait
    // forever on the lease held by this very process on Linux.
    #[cfg(unix)]
    if std::os::unix::fs::MetadataExt::nlink(&file.metadata()?) != 1 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "aliased spool lock",
        ));
    }
    Ok(file)
}

pub(crate) fn vacant(path: &Path) -> io::Result<()> {
    match path.symlink_metadata() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
        Ok(_) => Err(io::ErrorKind::AlreadyExists.into()),
    }
}

// Reservations are permanent even when retention removes the last segment.
// Reserving before staging means a killed writer can leave an empty epoch.
pub(crate) fn last_epoch(root: &Path) -> io::Result<u64> {
    last_epoch_bounded(root, u64::MAX)
}

pub(crate) fn last_epoch_bounded(root: &Path, limit: u64) -> io::Result<u64> {
    let mut count = 0_u64;
    let mut max = 0;
    for entry in fs::read_dir(root.join("committed"))? {
        if count == limit {
            return Err(io::Error::other(
                "startup epoch count exceeds fixture budget",
            ));
        }
        let entry = entry?;
        let name = entry.file_name();
        let n = name
            .to_str()
            .and_then(|s| s.parse::<u64>().ok())
            .filter(|n| *n > 0 && name == n.to_string().as_str())
            .ok_or_else(|| io::Error::other("invalid epoch name"))?;
        if !entry.file_type()?.is_dir() {
            return Err(io::Error::other("invalid epoch directory"));
        }
        max = max.max(n);
        count += 1;
    }
    if max != count {
        return Err(io::Error::other("missing epoch reservation"));
    }
    Ok(max)
}

// Only the most recent writer may have staging. Detach its unpublished
// prefix without inspecting, promoting or recursively deleting its files.
fn retire_staging(root: &Path, previous: u64) -> io::Result<()> {
    let mut entries = fs::read_dir(root.join("staging"))?;
    let Some(entry) = entries.next().transpose()? else {
        return Ok(());
    };
    if previous == 0
        || !entry.file_type()?.is_dir()
        || entry.file_name() != previous.to_string().as_str()
        || entries.next().transpose()?.is_some()
    {
        return Err(io::Error::other("unexpected staging inventory"));
    }
    if fs::read_dir(entry.path())?.next().transpose()?.is_none() {
        fs::remove_dir(entry.path())
    } else {
        let destination = root.join("trash").join(format!("staging-{previous}"));
        vacant(&destination)?;
        fs::rename(entry.path(), destination)
    }
}

pub(crate) fn inventory_lock(root: &Path) -> io::Result<Lease> {
    let file = existing_lock(&root.join("inventory.lock"))?;
    file.lock()?;
    checked_inventory(file)
}

pub(crate) fn try_inventory_lock(root: &Path) -> io::Result<Lease> {
    let file = existing_lock(&root.join("inventory.lock"))?;
    file.try_lock().map_err(|error| match error {
        fs::TryLockError::WouldBlock => {
            io::Error::new(io::ErrorKind::WouldBlock, "busy bootstrap inventory")
        }
        fs::TryLockError::Error(e) => e,
    })?;
    checked_inventory(file)
}

fn checked_inventory(file: File) -> io::Result<Lease> {
    let guard = Lease(file);
    if guard.0.metadata()?.len() != 0 {
        return Err(io::Error::other("invalid inventory lock contents"));
    }
    Ok(guard)
}

pub(crate) fn check_binding(file: &File, binding: &[u8]) -> io::Result<()> {
    let mut actual = Vec::new();
    file.take(binding.len() as u64 + 1)
        .read_to_end(&mut actual)?;
    if actual != binding {
        return Err(io::Error::other("spool binding mismatch"));
    }
    Ok(())
}

impl Spool {
    #[cfg(test)]
    pub(crate) fn open(root: &Path, start: Start, binding: &[u8]) -> io::Result<Self> {
        Self::open_with(root, start, binding, |_| {})
    }

    pub(crate) fn open_with(
        root: &Path,
        start: Start,
        binding: &[u8],
        reserved: impl FnOnce(u64),
    ) -> io::Result<Self> {
        if matches!(start, Start::Fresh) {
            fs::create_dir_all(root)?;
        }
        directory(root)?;
        let root = root.canonicalize()?;
        let path = root.join("writer.lock");
        let writer = match start {
            Start::Fresh => {
                if fs::read_dir(&root)?.next().transpose()?.is_some() {
                    return Err(io::ErrorKind::AlreadyExists.into());
                }
                File::create_new(path)?
            }
            Start::Restart => existing_lock(&path)?,
        };
        writer.try_lock()?;
        let mut writer = Lease(writer);
        let inventory = root.join("inventory.lock");
        let dirs = ["committed", "staging", "trash"];
        match start {
            Start::Fresh => {
                File::create_new(&inventory)?;
                for dir in dirs {
                    fs::create_dir(root.join(dir))?;
                }
                writer.0.write_all(binding)?;
            }
            Start::Restart => {
                check_binding(&writer.0, binding)?;
                for dir in dirs {
                    directory(&root.join(dir))?;
                }
            }
        }
        let _guard = inventory_lock(&root)?;
        let previous = last_epoch(&root)?;
        if matches!(start, Start::Restart) && previous == 0 {
            return Err(io::Error::other("missing initial epoch reservation"));
        }
        let epoch = previous
            .checked_add(1)
            .ok_or_else(|| io::Error::other("epoch overflow"))?;
        retire_staging(&root, previous)?;
        fs::create_dir(root.join("committed").join(epoch.to_string()))?;
        // The reservation survives even if staging creation fails.
        reserved(epoch);
        fs::create_dir(root.join("staging").join(epoch.to_string()))?;
        Ok(Self {
            root,
            epoch,
            _writer: writer,
        })
    }

    fn segment(&self, parent: &str, ordinal: u64) -> PathBuf {
        self.root
            .join(parent)
            .join(self.epoch.to_string())
            .join(ordinal.to_string())
    }

    pub(crate) fn stage(&self, ordinal: u64) -> io::Result<PathBuf> {
        let dir = self.segment("staging", ordinal);
        fs::create_dir(&dir)?;
        Ok(dir)
    }

    // Finalization and Parquet writes happen outside this critical section.
    pub(crate) fn publish(&self, ordinal: u64) -> io::Result<()> {
        let _guard = inventory_lock(&self.root)?;
        let destination = self.segment("committed", ordinal);
        vacant(&destination)?;
        fs::rename(self.segment("staging", ordinal), destination)
    }
}

#[cfg(test)]
#[path = "spool/tests.rs"]
mod tests;
