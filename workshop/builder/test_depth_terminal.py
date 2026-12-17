"""Force terminal refusal without depending on kernel pipe capacity or scheduling."""

import socket
import subprocess
from contextlib import ExitStack
from pathlib import Path

import pytest

from workshop.builder import compile
from workshop.builder.choice import Store
from workshop.builder.inputs import ROOT
from workshop.builder.test_choice import DENSE, TREE
from workshop.builder.test_depth_pair import accept, ack, data, paired

# Hold one accepted publication without reading it until both futures stop.
# The terminal callback is then guaranteed to encounter a full queue.
HELD_WRITER = b"""
use tokio::sync::{mpsc, oneshot};
use std::io;

pub struct Diagnostics {
    pub frames: mpsc::Sender<String>,
    pub finished: oneshot::Receiver<io::Result<()>>,
    held: mpsc::Receiver<String>,
    _done: oneshot::Sender<io::Result<()>>,
}
impl Diagnostics {
    pub fn start() -> io::Result<Self> {
        let (frames, held) = mpsc::channel(1);
        let (_done, finished) = oneshot::channel();
        Ok(Self { frames, finished, held, _done })
    }
    pub async fn drain(mut self, _: Option<String>) -> io::Result<()> {
        drop(self.frames);
        assert!(self.held.try_recv().unwrap().starts_with("published "));
        assert!(self.held.recv().await.is_none());
        Err(io::Error::other("secondary drain failure"))
    }
}
"""


@pytest.mark.parametrize(
    "store", [None, TREE, DENSE, Store(storage="dense-linear", capacity=401, grid=DENSE.grid)]
)
def test_terminal_refusal(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, store: Store | None
) -> None:
    pair = paired("prefix", limit=1)
    single = store is not None
    spec = store.single(pair.ordinary).model_copy(update={"placement": "writer"}) if store else pair
    files = compile.sources(spec)
    files["src/diagnostics.rs"] = HELD_WRITER
    # Observe the actual Prefix on both sides of synchronous revocation.
    main = files["src/main.rs"]
    marker = b"Event::Invalidated(id)=>{prefix.invalidate();"
    assert main.count(marker) == 1
    files["src/main.rs"] = main.replace(
        marker,
        b"""Event::Invalidated(id)=>{
            if id.subscription == 0 { assert!(prefix.last_publication().is_some()); }
            prefix.invalidate();
            assert!(prefix.last_publication().is_none());
            eprintln!("revoked {}", id.subscription);""",
    )

    # Compile a private fixture without publishing a C06 artifact or assessment.
    def fixture_sources(selection: object) -> dict[str, bytes]:
        assert selection == spec
        return files

    monkeypatch.setattr(compile, "sources", fixture_sources)
    recipe = compile.prepare(tmp_path, spec)
    exe = compile.compile_release(tmp_path, recipe, ROOT / "target/workshop/terminal-fixture")
    with socket.create_server(("127.0.0.1", 0)) as listener, ExitStack() as stack:
        listener.settimeout(5)
        peer = f"127.0.0.1:{listener.getsockname()[1]}"
        with subprocess.Popen(
            [exe, peer, "10000", "1"], cwd="/", env={}, stderr=subprocess.PIPE
        ) as child:
            try:
                peers = accept(listener, stack, (0,) if single else (0, 1))
                peers[0].ws.sendall(ack(0) + data(0, 10, -1))
                _, errors = child.communicate(timeout=5)
                assert child.returncode == 1 and errors.splitlines() == [
                    b"revoked 0",
                    *([] if single else [b"revoked 1"]),
                    b'Error: "stream 0: terminal diagnostic refused"',
                ], errors
            finally:
                if child.poll() is None:
                    child.kill()
                child.wait(timeout=5)
