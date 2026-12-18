"""Controlled synthetic Bitget bindings and locked independent C04 driver."""

import json
from pathlib import Path
from typing import Literal

from workshop.builder.inputs import ROOT
from workshop.builder.plan import Hybrid, Subscription, Trades
from workshop.conformance import processes
from workshop.conformance.sources import LoadedSource

SOURCE = LoadedSource(__file__)


def selection(
    encoding: Literal["json", "sbe"], fixed: bool, n: int, *, isolated: int | None = None
) -> Trades:
    return Trades(
        feed="bitget",
        market="spot",
        encoding=encoding,
        allocation=Hybrid(isolated=isolated) if isolated is not None else "one_connection",
        frame_limit=2 if isolated is not None else n,
        subscriptions=tuple(
            Subscription(
                symbol=symbol,
                revision=scale if fixed else 7,
                native="base",
                price_scale=scale if fixed else None,
                quantity_scale=scale + 1 if fixed else None,
                signed_size=not fixed,
            )
            for symbol, scale in (("BTCUSDT", 2), ("ETHUSDT", 4), ("SOLUSDT", 6))[:n]
        ),
    )


def driver_path() -> Path:
    # Capture the actual independent test executable as well as all fixture sources.
    metadata = processes.run(
        [
            "cargo",
            "test",
            "--locked",
            "--offline",
            "-p",
            "marketforge-live",
            "--features",
            "live-trades",
            "--test",
            "live_trades",
            "--no-run",
            "--message-format=json",
        ],
        check=True,
        cwd=ROOT,
        timeout=300,
    )
    messages = [json.loads(line) for line in metadata.stdout.splitlines()]
    (driver,) = (
        m["executable"]
        for m in messages
        if m.get("executable") and m["target"]["name"] == "live_trades"
    )
    return Path(driver)
