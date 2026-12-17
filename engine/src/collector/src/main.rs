//! Offline fixture only. Do not retain a spool or accept a native feed.
use std::io;

fn main() -> io::Result<()> {
    if std::env::args_os().nth(1).is_some() {
        return Err(io::Error::other("expected no arguments"));
    }
    let spool = tempfile::tempdir()?;
    let (accepted, committed) = marketforge_collector::fixture(spool.path())?;
    println!(
        "fixture drained: accepted={accepted} committed={committed} coverage=unknown durable=false"
    );
    spool.close()
}
