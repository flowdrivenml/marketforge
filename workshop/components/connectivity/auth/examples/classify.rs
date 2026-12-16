//! Classification-only control for the lifecycle example.
mod support;
use support::*;

fn main() {
    let p = prepared();
    run("classify", 0, |_| {
        drop(classify(&p));
    });
}
