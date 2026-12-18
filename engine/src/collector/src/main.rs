//! Only the explicit record-fixture command retains an offline spool.
use std::io;

fn main() -> io::Result<()> {
    let mut args = std::env::args_os().skip(1);
    if let Some(command) = args.next() {
        if command == "record-fixture" {
            #[cfg(feature = "loopback")]
            if let (Some(root), None) = (args.next(), args.next()) {
                let root = std::path::Path::new(&root);
                let result = marketforge_collector::loopback::walkthrough::record_fixture(root)?;
                println!("{result}");
                return Ok(());
            }
            return Err(io::Error::other(
                "use record-fixture NEW_DIRECTORY with the loopback feature",
            ));
        }
        return Err(io::Error::other(
            "expected no arguments or record-fixture NEW_DIRECTORY",
        ));
    }
    let spool = tempfile::tempdir()?;
    let (accepted, committed) = marketforge_collector::fixture(spool.path())?;
    println!(
        "fixture drained: accepted={accepted} committed={committed} coverage=unknown durable=false"
    );
    spool.close()
}
