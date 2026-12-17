"""Loopback D10 subscriptions with exact native i64 representations."""

import subprocess
from typing import Literal, Self

from pydantic import ConfigDict, Field, StrictBool, StrictInt, model_validator

from workshop.builder.compatibility import Limits
from workshop.builder.inputs import Inputs, current
from workshop.registry.catalog import Binding, Inventory, Record


class _DepthInput(Record):
    # Validate nested copies before JSON serialization can coerce invalid values.
    model_config = ConfigDict(revalidate_instances="always")


class Units(_DepthInput):
    scale: StrictInt = Field(ge=0, le=28)
    # A missing coefficient selects fixed point. Otherwise quantum = coefficient * 10^-scale.
    tick: StrictInt | None = Field(default=None, gt=0, le=2**63 - 1)


Placement = Literal["inline", "writer"]


class Depth(_DepthInput):
    placement: Placement = Field(default="inline", exclude_if=lambda value: value == "inline")
    limits: Limits = Field(default=Limits(), exclude_if=Limits.unconstrained)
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
    def members(self) -> tuple[Self]:
        return (self,)

    @property
    def features(self) -> str:
        return "live-depth" if self.snapshot else "live-depth-ws"

    @property
    def writer_fixture(self) -> bool:
        common = (
            self.market == "spot"
            and self.encoding == "json"
            and self.symbol == "X"
            and self.revision == 7
            and self.native == "base"
            and self.price == self.quantity == Units(scale=2)
            and self.changes
            and self.analytics == "prefix"
            and self.quote_scale == 2
        )
        return common and (
            (
                self.venue == "okx"
                and self.feed == "books"
                and self.depth == 400
                and self.interval_ms == 100
                and self.snapshot is None
            )
            or (
                self.venue == "bybit"
                and self.feed == "orderbook.full"
                and self.depth is None
                and self.interval_ms == 200
                and self.snapshot == 10000
                and self.weight in (1, 2)
                and self.frame_limit == 2
                and self.ack_ms == 3000
            )
        )

    @property
    def supports_writer(self) -> bool:
        if not self.writer_fixture:
            return False
        if self.venue == "bybit":
            return self.storage == "btree" and self.capacity == 10000
        return (self.storage == "btree" and self.capacity == 400) or self.storage in (
            "dense-linear",
            "dense-bitmap",
        )

    @model_validator(mode="after")
    def compatible(self) -> Self:
        if self.placement == "writer" and not self.supports_writer:
            raise ValueError("Dedicated writer requires a supported prefix fixture")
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


class Store(Record):
    """An explicit permission, including the dense coordinate domain where applicable."""

    model_config = ConfigDict(revalidate_instances="always")
    storage: Literal["btree", "vec-linear", "vec-binary", "dense-linear", "dense-bitmap"]
    capacity: StrictInt = Field(gt=0)
    grid: tuple[StrictInt, StrictInt, StrictInt] | None = None

    def single(self, original: Depth) -> Depth:
        return Depth.model_validate(
            original.model_copy(
                update={
                    "storage": self.storage,
                    "capacity": self.capacity,
                    "grid": self.grid,
                }
            ),
            strict=True,
        )

    def apply(self, base: "Depth | DepthPair") -> "Depth | DepthPair":
        if isinstance(base, DepthPair) and base.rpi_store is not None:
            raise ValueError("Uniform choice cannot discard the RPI store")
        member = self.single(base.members[0])
        return (
            DepthPair(ordinary=member, limits=base.limits, reconnect=base.reconnect)
            if isinstance(base, DepthPair)
            else member
        )


class DepthPair(_DepthInput):
    """Two independent OKX books sharing instrument terms and operational limits."""

    limits: Limits = Field(default=Limits(), exclude_if=Limits.unconstrained)
    ordinary: Depth
    reconnect: Literal["native-v2"] | None = Field(default=None, exclude_if=lambda v: v is None)
    rpi_store: Store | None = Field(default=None, exclude_if=lambda value: value is None)

    @model_validator(mode="after")
    def compatible(self) -> Self:
        d = self.ordinary
        if d.placement != "inline":
            raise ValueError("Single output placement cannot override paired output")
        if not d.limits.unconstrained():
            raise ValueError("Specify aggregate limits on DepthPair only")
        if (
            d.venue != "okx"
            or d.market != "spot"
            or d.feed != "books"
            or d.encoding != "json"
            or d.depth != 400
            or d.interval_ms != 100
            or d.native != "base"
        ):
            raise ValueError("Expected OKX spot books, JSON, depth 400 at 100 ms, native base")
        if d.storage == "none" or d.snapshot is not None:
            raise ValueError("Paired depth requires reconstructed books without REST")
        if self.rpi_store is not None and self.rpi_store.single(d) == d:
            # Normalize redundant overrides before hashing this frozen record.
            object.__setattr__(self, "rpi_store", None)
        return self

    @property
    def require_verified(self) -> tuple[str, ...]:
        return self.ordinary.require_verified

    @property
    def members(self) -> tuple[Depth, Depth]:
        rpi = self.ordinary.model_copy(update={"feed": "books-rpi"})
        return self.ordinary, self.rpi_store.single(rpi) if self.rpi_store else rpi


def _select(spec: Depth, *, reconnect: bool = False) -> dict[str, Binding]:
    from workshop.conformance.evidence import canonical

    config = spec.model_dump(
        mode="json", exclude={"require_verified", "frame_limit", "limits", "placement"}
    )
    if reconnect:
        config["v2_publication_cap"] = spec.frame_limit
    try:
        inventory = Inventory(depth=canonical(config))
    except subprocess.CalledProcessError as e:
        if e.stderr.strip().startswith("Error:"):
            raise ValueError(f"incompatible D10 settings: {e.stderr.strip()}") from e
        raise
    rows = list(inventory)

    def one(contract: str, *, catalog: object = None) -> Binding:
        matches = [
            b
            for b in rows
            if b.declaration.contract == contract
            and (catalog is None or b.configuration == catalog)
        ]
        if len(matches) != 1:
            raise ValueError(f"{contract} requires one exact binding, found {len(matches)}")
        return inventory.validate(matches[0])

    session = one("depth.session")
    feed = one("exchanges.websocket", catalog=session.configuration.get("catalog"))
    selected = {"feed": feed, "socket": one("websocket.transport"), "session": session}
    if spec.snapshot:
        selected["snapshot"] = one("http.transport")
    return selected


def inspect_depth(spec: Depth | DepthPair) -> tuple[Inputs, dict[str, Binding]]:
    paired = isinstance(spec, DepthPair)
    members = spec.members
    first = members[0]
    analytics = first.analytics != "none"
    before = current(first.features, analytics=analytics)
    bindings: dict[str, Binding] = {}
    for stream, member in enumerate(members):
        try:
            local = (
                _select(member, reconnect=True)
                if isinstance(spec, DepthPair) and spec.reconnect
                else _select(member)
            )
            if paired and (
                local["feed"].configuration.get("name") != member.feed
                or local["session"].configuration.get("feed") != member.feed
                or local["session"].configuration.get("policy") != "OkxChain"
                or local["session"].capabilities.get("reconstruction") is not True
            ):
                raise ValueError("inconsistent OKX book binding")
            if before != current(member.features, analytics=analytics):
                raise ValueError("D10 inputs changed during discovery")
        except ValueError as exc:
            raise ValueError(f"depth stream {stream}: {exc}") from exc
        for role, binding in local.items():
            name = f"{stream}.{role}" if paired or role == "feed" else role
            bindings[name] = binding
    return before, bindings
