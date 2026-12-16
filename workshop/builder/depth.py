"""One loopback D10 subscription with an exact native i64 representation."""

import subprocess
from typing import Literal, Self

from pydantic import Field, StrictBool, StrictInt, model_validator

from workshop.builder.inputs import Inputs, current
from workshop.registry.catalog import Binding, Inventory, Record


class Units(Record):
    scale: StrictInt = Field(ge=0, le=28)
    # A missing coefficient selects fixed point. Otherwise quantum = coefficient * 10^-scale.
    tick: StrictInt | None = Field(default=None, gt=0, le=2**63 - 1)


class Depth(Record):
    venue: Literal["bitget", "bitget-usdc", "binance", "bybit", "gate", "okx"]
    market: Literal["spot", "linear", "inverse"]
    feed: str
    encoding: Literal["json", "sbe"] = "json"
    symbol: str
    revision: StrictInt = Field(ge=0, le=2**64 - 1)
    native: Literal["base", "quote", "contracts"]
    depth: StrictInt | None = Field(default=None, gt=0, le=65535)
    interval_ms: StrictInt | None = Field(default=None, gt=0, le=2**32 - 1)
    price: Units
    quantity: Units
    storage: Literal["none", "btree", "dense-linear", "dense-bitmap", "vec-linear", "vec-binary"]
    capacity: StrictInt | None = Field(default=None, gt=0, le=(2**63 - 1) // 128)
    grid: tuple[StrictInt, StrictInt, StrictInt] | None = None
    changes: StrictBool = False
    analytics: Literal["none", "direct", "prefix"] = "none"
    quote_scale: StrictInt | None = Field(default=None, ge=0, le=28)
    contract: Units | None = None
    snapshot: StrictInt | None = Field(default=None, gt=0, le=65535)
    weight: StrictInt = Field(default=0, ge=0, le=65535)
    ack_ms: StrictInt = Field(default=10000, gt=0, le=2**64 - 1)
    frame_limit: StrictInt = Field(default=1, gt=0, le=2**64 - 1)
    require_verified: tuple[str, ...] = ()

    @property
    def features(self) -> str:
        return "live-depth" if self.snapshot else "live-depth-ws"

    @model_validator(mode="after")
    def compatible(self) -> Self:
        if self.storage == "none":
            if self.changes or self.analytics != "none" or self.capacity is not None:
                raise ValueError("observation cannot supply book capabilities")
        elif self.capacity is None:
            raise ValueError("positive per-side capacity required")
        elif self.capacity < max(self.depth or 0, self.snapshot or 0):
            raise ValueError("capacity cannot retain declared image")
        if self.storage.startswith("dense-") != (self.grid is not None):
            raise ValueError("only dense stores require a grid")
        if self.grid:
            lo, hi, step = self.grid
            if (
                not 0 < lo <= hi < 2**63
                or not 0 < step < 2**63
                or lo % step
                or hi % step
                or self.capacity != (hi - lo) // step + 1
            ):
                raise ValueError("invalid dense grid or span")
        if (self.snapshot is None) != (self.weight == 0):
            raise ValueError("snapshot and budget must be paired")
        if (self.analytics == "none") != (self.quote_scale is None):
            raise ValueError("analytics require a quote scale")
        if (self.native == "contracts" and self.analytics != "none") != (self.contract is not None):
            raise ValueError("contract valuation requires terms")
        if self.contract and self.contract.tick is None:
            raise ValueError("contract amount requires a positive coefficient")
        return self


def inspect_depth(spec: Depth) -> tuple[Inputs, dict[str, Binding]]:
    before = current(spec.features, analytics=spec.analytics != "none")
    try:
        rows = list(
            Inventory(depth=spec.model_dump_json(exclude={"require_verified", "frame_limit"}))
        )
    except subprocess.CalledProcessError as e:
        if e.stderr.strip().startswith("Error:"):
            raise ValueError(f"incompatible D10 settings: {e.stderr.strip()}") from e
        raise
    if before != current(spec.features, analytics=spec.analytics != "none"):
        raise ValueError("D10 inputs changed during discovery")

    def one(contract: str) -> Binding:
        (binding,) = (b for b in rows if b.declaration.contract == contract)
        return binding

    session = one("depth.session")
    (feed,) = (
        b
        for b in rows
        if b.declaration.contract == "exchanges.websocket"
        and b.configuration == session.configuration["catalog"]
    )
    selected = {"0.feed": feed, "socket": one("websocket.transport"), "session": session}
    if spec.snapshot:
        selected["snapshot"] = one("http.transport")
    return before, selected
