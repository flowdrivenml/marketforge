"""Version 1 Rust report contracts for untrusted process output."""

from typing import Annotated, Any, Literal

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

    def verify(self, request: dict[str, Any]) -> None:
        """Reconcile the receipt against admitted quotes without repeating the strategy."""
        events = {event["time_ms"]: event for event in request["events"]}
        filled = spent = reserved = limit = 0
        ceiling = min(request["goal"], request["max_position"])
        eligible = placed = 0
        order = None
        last_fill = previous = -1
        for row in self.trace:
            quote = events[row.time_ms]
            if row.time_ms < previous or row.available_ms != quote["available_ms"]:
                raise ValueError("Unrelated trace.")
            previous = row.time_ms
            if row.action == "place":
                if (
                    reserved
                    or not row.quantity
                    or not 0 < row.price <= request["max_price"]
                    or row.order is None
                ):
                    raise ValueError("Invalid placement.")
                reserved, limit, order = row.quantity, row.price, row.order
                placed = row.time_ms
                eligible = row.available_ms + request["latency_ms"]
            elif row.action == "fill":
                if (
                    last_fill == row.time_ms
                    or not 0 < row.quantity <= quote["size"]
                    or row.price != quote["ask"]
                    or row.price > limit
                    or row.order != order
                    or row.time_ms <= placed
                    or row.time_ms < eligible
                    or quote.get("signal", "quote") != "quote"
                ):
                    raise ValueError("Invalid fill.")
                last_fill = row.time_ms
                reserved -= row.quantity
                filled += row.quantity
                spent += row.quantity * row.price
            elif row.action == "cancelled":
                if row.quantity != reserved:
                    raise ValueError("Invalid withdrawal.")
                reserved = 0
            if reserved != row.reserved or filled + reserved > ceiling:
                raise ValueError("Invalid exposure.")
        if (
            not self.trace
            or self.reserved != reserved
            or self.filled != filled
            or self.spent != spent
            or self.fee_1e4 != spent * request["fee_bps"]
            or (self.status == "filled") != (filled == request["goal"])
        ):
            raise ValueError("Inconsistent execution totals.")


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

    def verify(self, request: dict[str, Any]) -> None:
        """Reconcile whole trades in order, including any incomplete tail."""
        ticks = request["trades"]
        offset = 0
        for bar in [*self.bars, *([self.partial] if self.partial else [])]:
            end = offset + bar.ticks
            if end > len(ticks):
                raise ValueError("Extra trades.")
            group = ticks[offset:end]
            prices = [tick["price"] for tick in group]
            if (
                bar.first_ns != group[0]["time_ns"]
                or bar.last_ns != group[-1]["time_ns"]
                or (bar.open, bar.high, bar.low, bar.close)
                != (prices[0], max(prices), min(prices), prices[-1])
                or bar.volume != sum(t["quantity"] for t in group)
                or bar.buy_volume != sum(t["quantity"] for t in group if t["side"] == "buy")
                or bar.notional != sum(t["quantity"] * t["price"] for t in group)
            ):
                raise ValueError("Bar does not match trade inputs.")
            if bar.available_ns is not None:
                closing = end if self.sampling == "time_ns" else end - 1
                if closing >= len(ticks) or bar.available_ns != ticks[closing]["time_ns"]:
                    raise ValueError("Bar availability does not match trade inputs.")
            offset = end
        if offset != len(ticks):
            raise ValueError("Missing trades.")
