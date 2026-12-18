"""Version 1 Rust report contracts for untrusted process output."""

from typing import Annotated, Literal

from pydantic import BaseModel, ConfigDict, Field, model_validator

U32 = Annotated[int, Field(ge=0, lt=2**32)]
U64 = Annotated[int, Field(ge=0, lt=2**64)]
Price = Annotated[int, Field(gt=0, lt=2**63)]
Amount = Annotated[int, Field(ge=0, lt=2**127)]


class _Record(BaseModel):
    model_config = ConfigDict(extra="forbid", strict=True)


class Event(_Record):
    time_ms: U64
    available_ms: U64
    action: Literal[
        "place", "fill", "cancel", "cancelled", "uncertain", "refused", "pause", "resume", "stop"
    ]
    order: Annotated[U32, Field(gt=0)] | None
    quantity: U32
    price: U32
    reserved: U32

    @model_validator(mode="after")
    def check_time(self) -> "Event":
        if self.available_ms < self.time_ms:
            raise ValueError("An event cannot be available before it occurs.")
        return self


class Paper(_Record):
    version: Literal[1]
    mode: Literal["replay", "paper"]
    trace: list[Event]
    filled: U32
    reserved: U32
    spent: U64
    fee_1e4: Annotated[int, Field(ge=0, lt=2**128)]
    status: Literal["waiting", "working", "paused", "stopped", "uncertain", "filled", "refused"]


class Bar(_Record):
    first_ns: U64
    last_ns: U64
    available_ns: U64 | None
    open: Price
    high: Price
    low: Price
    close: Price
    ticks: Annotated[U64, Field(gt=0)]
    volume: Annotated[Amount, Field(gt=0)]
    buy_volume: Amount
    sell_volume: Amount
    delta: Annotated[int, Field(ge=-(2**127), lt=2**127)]
    notional: Annotated[Amount, Field(gt=0)]

    @model_validator(mode="after")
    def check_units(self) -> "Bar":
        if (
            self.first_ns > self.last_ns
            or (self.available_ns is not None and self.available_ns < self.last_ns)
            or not self.low <= self.open <= self.high
            or not self.low <= self.close <= self.high
            or self.buy_volume + self.sell_volume != self.volume
            or self.buy_volume - self.sell_volume != self.delta
            or not self.low * self.volume <= self.notional <= self.high * self.volume
        ):
            raise ValueError("Inconsistent bar.")
        return self


class Spectra(_Record):
    version: Literal[1]
    stream: str
    price_scale: Annotated[int, Field(ge=0, le=18)]
    quantity_scale: Annotated[int, Field(ge=0, le=18)]
    sampling: Literal[
        "ticks",
        "volume",
        "notional",
        "time_ns",
        "tick_imbalance",
        "volume_imbalance",
        "notional_imbalance",
    ]
    threshold: Annotated[U64, Field(gt=0)]
    bars: list[Bar]
    partial: Bar | None

    @model_validator(mode="after")
    def check_closure(self) -> "Spectra":
        if any(bar.available_ns is None for bar in self.bars) or (
            self.partial is not None and self.partial.available_ns is not None
        ):
            raise ValueError("Inconsistent bar closure.")
        return self
