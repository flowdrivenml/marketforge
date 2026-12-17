//! Markers coordinate cooperating processes. Deadlines only bound failures.
use super::*;
use std::{
    env, fs,
    os::unix::process::ExitStatusExt,
    process::{self, Child, Command},
    thread,
    time::{Duration, Instant},
};

pub(crate) const MODE: &str = "MARKETFORGE_E042_PROCESS_MODE";

pub(crate) struct Peer(Child);
impl Drop for Peer {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn until(mut ready: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(12);
    while !ready() {
        assert!(
            Instant::now() < end,
            "spool synchronization deadline expired"
        );
        thread::sleep(Duration::from_millis(3));
    }
}

impl Peer {
    pub(crate) fn spawn(root: &Path, mode: &str) -> Self {
        Self(
            Command::new(env::current_exe().unwrap())
                .args(["--exact", thread::current().name().unwrap(), "--nocapture"])
                .env(MODE, mode)
                .current_dir(root)
                .spawn()
                .unwrap(),
        )
    }

    pub(crate) fn start(root: &Path, mode: &str) -> Self {
        let mut peer = Self::spawn(root, mode);
        until(|| {
            assert!(
                peer.0.try_wait().unwrap().is_none(),
                "unexpected early exit: {mode}"
            );
            root.join(mode).exists()
        });
        peer
    }
    // A panic or an early normal exit must not count as an abrupt interruption.
    pub(crate) fn interrupt(mut self) {
        assert!(self.0.try_wait().unwrap().is_none());
        self.0.kill().unwrap();
        let status = self.0.wait().unwrap();
        assert_eq!(status.signal(), Some(9), "expected SIGKILL, got {status}");
    }

    pub(crate) fn finish(mut self) {
        until(|| match self.0.try_wait().unwrap() {
            None => false,
            Some(status) => {
                assert_eq!(status.code(), Some(86));
                true
            }
        });
    }
}

pub(crate) fn signal(name: &str) {
    fs::File::create_new(name).unwrap();
}
pub(crate) fn await_signal(name: &str) {
    until(|| Path::new(name).exists());
}

fn child(mode: &str) -> ! {
    let root = Path::new(".");
    match mode {
        "reader-a" | "reader-b" => {
            let selection = discover(root).unwrap();
            let held = pin(root, &selection[..1]).unwrap();
            signal(mode);
            await_signal("read-again");
            for (i, path) in held.paths().iter().enumerate() {
                replay::verify_file(path, i, 1).unwrap();
            }
            signal(&format!("{mode}-read"));
            await_signal("release");
            drop(held);
        }
        "publish" | "interrupt" => {
            let source = source();
            let mut writer = Collector::new(root, source.clone(), LIMITS, Start::Restart).unwrap();
            for id in 1..=2 {
                writer
                    .admit(
                        &source,
                        wire(id, id == 1).as_bytes(),
                        RECEIPT + i128::from(id) - 1,
                    )
                    .unwrap();
            }
            writer.drain(0, false).unwrap();
            signal(mode);
            await_signal(&format!("{mode}-seal"));
            writer.drain(100, true).unwrap();
        }
        "exclusive" => {
            let lock = spool::existing_lock(Path::new("committed/1/2/pin.lock")).unwrap();
            lock.try_lock().unwrap();
            signal(mode);
            await_signal("release-exclusive");
        }
        _ => panic!("unknown fixture mode"),
    }
    process::exit(86)
}

#[test]
fn process_pins_publication_and_restart() {
    if let Ok(mode) = env::var(MODE) {
        child(&mode);
    }
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fixture(root).unwrap();
    let all = discover(root).unwrap();
    let signal = |name: &str| {
        fs::File::create_new(root.join(name)).unwrap();
    };

    // Failed acquisition of a later pin releases the prefix.
    let exclusive = Peer::start(root, "exclusive");
    assert_eq!(
        pin(root, &all).err().unwrap().kind(),
        io::ErrorKind::WouldBlock
    );
    spool::existing_lock(&root.join("committed/1/1/pin.lock"))
        .unwrap()
        .try_lock()
        .unwrap();
    signal("release-exclusive");
    exclusive.finish();

    let first = Peer::start(root, "reader-a");
    let second = Peer::start(root, "reader-b");
    let writer = Peer::start(root, "publish");
    assert_eq!(discover(root).unwrap(), all);
    let lock = spool::inventory_lock(root).unwrap();
    signal("publish-seal");
    until(|| manifest::validate(&root.join("staging/2/1"), 2, 1).is_ok());
    assert!(!root.join("committed/2/1").exists());
    drop(lock);
    writer.finish();
    let current = discover(root).unwrap();
    assert_eq!(current.len(), 4);
    let new = pin(root, &current[3..]).unwrap();
    let report = retire(root, &all).unwrap();
    assert_eq!(report.blocked, all[..1]);
    assert_eq!(report.removed, all[1..]);
    assert!(pin(root, &all).is_err());
    signal("read-again");
    until(|| root.join("reader-a-read").exists() && root.join("reader-b-read").exists());
    first.interrupt();
    assert_eq!(retire(root, &all[..1]).unwrap().blocked, all[..1]);
    signal("release");
    second.finish();
    assert_eq!(retire(root, &all[..1]).unwrap().removed, all[..1]);

    // Interrupt a real finalization with closed payloads and a complete
    // manifest while the publication lock remains held by the parent.
    let pending = Peer::start(root, "interrupt");
    let lock = spool::inventory_lock(root).unwrap();
    signal("interrupt-seal");
    until(|| manifest::validate(&root.join("staging/3/1"), 3, 1).is_ok());
    pending.interrupt();
    drop(lock);
    assert_eq!(discover(root).unwrap(), current[3..]);
    restart_fixture(root).unwrap();
    assert!(root.join("trash/staging-3/1/manifest.json").is_file());
    assert!(root.join("committed/3").is_dir());
    let after = discover(root).unwrap();
    assert_eq!(
        after.iter().map(|s| s.epoch).collect::<Vec<_>>(),
        [2, 4, 4, 4]
    );
    assert_eq!(retire(root, &after[..1]).unwrap().blocked, after[..1]);
    for (i, path) in new.paths().iter().enumerate() {
        replay::verify_file(path, i, 1).unwrap();
    }
}
