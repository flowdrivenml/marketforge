"""Loopback comparison at production probe cadence, without exchange access."""

import asyncio
import json
import subprocess
from pathlib import Path

import pytest

from workshop.builder.artifact import build
from workshop.builder.depth_peers import probe_timeout, trade_close
from workshop.builder.inputs import ROOT
from workshop.builder.plan import resolve
from workshop.builder.test_artifact import BASE as TRADES
from workshop.builder.test_depth import BASE as DEPTH
from workshop.builder.test_depth import STORE


@pytest.mark.asyncio
async def test_probe_timeout() -> None:
    metadata = await asyncio.to_thread(
        subprocess.check_output,
        [
            "cargo",
            "build",
            "--locked",
            "--offline",
            "-p",
            "marketforge-live",
            "--features",
            "live-trades,live-depth",
            # Trade-only test drivers also build the unhashed Live executable.
            # Keep the dual-feature control stable while generated builds run.
            "--target-dir",
            str(ROOT / "target/workshop/session-timing"),
            "--message-format=json",
        ],
        text=True,
        timeout=300,
    )
    messages = [json.loads(line) for line in metadata.splitlines()]
    (live,) = (
        Path(m["executable"])
        for m in messages
        if m.get("executable") and m["target"]["name"] == "marketforge-live"
    )
    trades = await build(await resolve(TRADES))
    depth = await build(await resolve(DEPTH), store=STORE)
    await asyncio.gather(
        *(
            asyncio.to_thread(
                probe_timeout,
                binary,
                depth=is_depth,
                generated=binary != live,
                fresh=fresh,
                early_ack=early_ack,
            )
            for is_depth, artifact in [(True, depth), (False, trades)]
            for binary in (live, artifact.executable)
            for fresh, early_ack in [(False, False), (True, False), (False, True)]
        )
    )
    for binary in (live, trades.executable):
        for confirmed in (False, True):
            await asyncio.to_thread(
                trade_close, binary, generated=binary != live, confirmed=confirmed
            )
