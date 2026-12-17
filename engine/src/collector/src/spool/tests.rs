//! Filesystem protocol tests. Also runnable with rustc --test on spool.rs.
use super::*;
use std::{
    env,
    process::{self, Command},
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::{Duration, Instant},
};

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let root = env::temp_dir().join(format!("marketforge-spool-{}-{id}", process::id()));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Err(e) = fs::remove_dir_all(&self.0) {
            assert!(thread::panicking(), "temporary spool cleanup: {e}");
        }
    }
}

const SOURCE: &[u8] = b"offline-test/1";

#[test]
fn fresh_and_restart_are_distinct_and_bound() {
    let dir = Scratch::new();
    let root = &dir.0;
    assert!(Spool::open(root, Start::Restart, SOURCE).is_err());
    let first = Spool::open(root, Start::Fresh, SOURCE).unwrap();
    assert_eq!(first.epoch, 1);
    drop(first);
    assert!(Spool::open(root, Start::Fresh, SOURCE).is_err());
    assert!(Spool::open(root, Start::Restart, b"offline-test").is_err());
    assert!(Spool::open(root, Start::Restart, b"offline-test/2").is_err());
    let next = Spool::open(root, Start::Restart, SOURCE).unwrap();
    assert_eq!(next.epoch, 2);
    assert!(root.join("committed/1").is_dir());
    assert!(!root.join("staging/1").exists());
    drop(next);
    fs::remove_dir(root.join("committed/1")).unwrap();
    assert!(Spool::open(root, Start::Restart, SOURCE).is_err());
    assert!(root.join("staging/2").is_dir());
}

#[test]
#[cfg(unix)]
fn transient_descriptor_copy_cannot_extend_a_released_lease() {
    let dir = Scratch::new();
    let writer = Spool::open(&dir.0, Start::Fresh, SOURCE).unwrap();
    // Model the duplicate open file description between fork and exec.
    let inherited = writer._writer.0.try_clone().unwrap();
    drop(writer);
    let next = Spool::open(&dir.0, Start::Restart, SOURCE).unwrap();
    assert_eq!(next.epoch, 2);
    drop(inherited);
    assert!(
        matches!(Spool::open(&dir.0, Start::Restart, SOURCE), Err(e) if e.kind()==io::ErrorKind::WouldBlock)
    );
}

#[test]
fn invalid_staging_is_never_adopted_or_erased() {
    let dir = Scratch::new();
    let root = &dir.0;
    let spool = Spool::open(root, Start::Fresh, SOURCE).unwrap();
    let stage = spool.stage(1).unwrap();
    fs::write(stage.join("payload"), b"pending").unwrap();
    drop(spool);
    let extra = root.join("staging/01");
    fs::create_dir(&extra).unwrap();
    assert!(Spool::open(root, Start::Restart, SOURCE).is_err());
    fs::remove_dir(&extra).unwrap();
    fs::create_dir(root.join("trash/staging-1")).unwrap();
    assert!(Spool::open(root, Start::Restart, SOURCE).is_err());
    assert_eq!(fs::read(stage.join("payload")).unwrap(), b"pending");
    assert!(!root.join("committed/2").exists());
}

#[test]
fn publication_does_not_replace_an_occupied_directory() {
    let dir = Scratch::new();
    let spool = Spool::open(&dir.0, Start::Fresh, SOURCE).unwrap();
    let stage = spool.stage(1).unwrap();
    let existing = dir.0.join("committed/1/1");
    fs::create_dir(&existing).unwrap();
    assert_eq!(
        spool.publish(1).unwrap_err().kind(),
        io::ErrorKind::AlreadyExists
    );
    assert!(stage.is_dir() && existing.is_dir());
}

#[test]
fn exclusive_writer_and_exit_on_both_sides_of_rename() {
    const CHILD: &str = "MARKETFORGE_SPOOL_TEST_CHILD";
    if let Some(mode) = env::var_os(CHILD) {
        let attempt = Spool::open(Path::new("."), Start::Restart, SOURCE);
        if mode == "busy" {
            assert!(matches!(attempt, Err(e) if e.kind() == io::ErrorKind::WouldBlock));
        } else if mode == "alias" {
            assert!(matches!(attempt, Err(e) if e.kind() == io::ErrorKind::InvalidData));
        } else {
            let spool = attempt.unwrap();
            let path = spool.stage(1).unwrap();
            fs::write(path.join("payload"), b"fixture").unwrap();
            if mode == "published" {
                spool.publish(1).unwrap();
            }
            // Terminate without running a single Rust destructor.
            process::exit(86);
        }
        process::exit(86);
    }
    let dir = Scratch::new();
    let root = &dir.0;
    let run = |mode: &str| {
        let mut child = Command::new(env::current_exe().unwrap())
            .args(["--exact", thread::current().name().unwrap(), "--nocapture"])
            .env(CHILD, mode)
            .current_dir(root)
            .spawn()
            .unwrap();
        let limit = Instant::now() + Duration::from_secs(8);
        loop {
            if let Some(status) = child.try_wait().unwrap() {
                assert_eq!(status.code(), Some(86), "{mode}");
                break;
            }
            if Instant::now() >= limit {
                let _ = child.kill();
                child.wait().unwrap();
                panic!("spool child timed out: {mode}");
            }
            thread::sleep(Duration::from_millis(5));
        }
    };
    let writer = Spool::open(root, Start::Fresh, SOURCE).unwrap();
    run("busy");
    assert!(!root.join("committed/2").exists());
    drop(writer);
    run("pending");
    assert!(!root.join("committed/2/1").exists());
    assert!(root.join("staging/2/1/payload").is_file());
    run("published");
    assert!(root.join("trash/staging-2/1/payload").is_file());
    let writer = Spool::open(root, Start::Restart, SOURCE).unwrap();
    assert_eq!(writer.epoch, 4);
    assert_eq!(
        fs::read(root.join("committed/3/1/payload")).unwrap(),
        b"fixture"
    );
    drop(writer);
    #[cfg(unix)]
    {
        fs::remove_file(root.join("inventory.lock")).unwrap();
        fs::hard_link(root.join("writer.lock"), root.join("inventory.lock")).unwrap();
        run("alias");
        assert!(!root.join("committed/5").exists());
    }
}

#[test]
fn incomplete_initialization_preserves_staging() {
    let dir = Scratch::new();
    let root = &dir.0;
    let spool = Spool::open(root, Start::Fresh, SOURCE).unwrap();
    let pending = spool.stage(1).unwrap();
    drop(spool);
    fs::write(root.join("writer.lock"), &SOURCE[..3]).unwrap();
    for mode in [Start::Fresh, Start::Restart] {
        assert!(Spool::open(root, mode, SOURCE).is_err());
    }
    assert!(pending.is_dir());
    assert!(!root.join("committed/2").exists());
}

#[test]
fn damaged_inventory_never_publishes_or_moves_staging() {
    let dir = Scratch::new();
    let root = &dir.0;
    let spool = Spool::open(root, Start::Fresh, SOURCE).unwrap();
    let pending = spool.stage(1).unwrap();
    fs::write(root.join("inventory.lock"), b"invalid").unwrap();
    drop(spool);
    assert!(Spool::open(root, Start::Restart, SOURCE).is_err());
    assert!(pending.is_dir());
    fs::write(root.join("inventory.lock"), b"").unwrap();
    let spool = Spool::open(root, Start::Restart, SOURCE).unwrap();
    let stage = spool.stage(1).unwrap();
    fs::write(root.join("inventory.lock"), b"x").unwrap();
    assert!(spool.publish(1).is_err());
    assert!(stage.is_dir());
}

#[test]
fn failed_staging_setup_consumes_the_reservation() {
    let dir = Scratch::new();
    let root = &dir.0;
    let mut reserved = None;
    let result = Spool::open_with(root, Start::Fresh, SOURCE, |epoch| {
        reserved = Some(epoch);
        fs::create_dir(root.join("staging/1")).unwrap();
    });
    assert!(matches!(result, Err(e) if e.kind() == io::ErrorKind::AlreadyExists));
    assert_eq!(reserved, Some(1));
    fs::remove_dir(root.join("staging/1")).unwrap();
    assert_eq!(Spool::open(root, Start::Restart, SOURCE).unwrap().epoch, 2);
}
