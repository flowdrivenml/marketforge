"""Version 1 Rust report contracts for untrusted process output."""

from collections.abc import Iterator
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
        """Check the ordered ledger against admitted events and the outstanding child."""
        rows = iter(self.trace)
        filled = spent = reserved = limit = eligible = 0
        order = cancel_due = None
        status = "waiting"
        latency = request["latency_ms"]
        goal = request["goal"]

        def consume(action: str, quantity: int = 0, price: int = 0) -> None:
            row = next(rows, None)
            if (
                row is None
                or row.time_ms != now
                or row.available_ms != available
                or row.action != action
                or row.order != order
                or row.quantity != quantity
                or row.price != price
                or row.reserved != reserved
            ):
                raise ValueError("Invalid execution transition.")

        for number, quote in enumerate(request["events"], 1):
            now, available = quote["time_ms"], quote["available_ms"]
            signal, ask = quote.get("signal", "quote"), quote["ask"]
            if status in {"stopped", "uncertain", "filled"}:
                break
            if signal in {"gap", "stop"}:
                status = "paused" if signal == "gap" else "stopped"
                consume("pause" if signal == "gap" else "stop")
                if reserved:
                    if cancel_due is None:
                        consume("cancel", reserved, limit)
                    rest, reserved = reserved, 0
                    consume("cancelled", rest)
                    order = cancel_due = None
                continue
            if status == "paused":
                if signal != "resume":
                    continue
                consume("resume")
            elif signal == "resume":
                raise ValueError("Unexpected resume.")

            if reserved:
                if signal != "quote":
                    raise ValueError("Unexpected signal while working.")
                if now >= eligible and ask <= limit and (cancel_due is None or now <= cancel_due):
                    qty = min(quote["size"], reserved)
                    if qty:
                        reserved -= qty
                        filled += qty
                        spent += qty * ask
                        consume("fill", qty, ask)
                    if not reserved:
                        status = "filled"
                        break
                if cancel_due is not None and now >= cancel_due:
                    rest, reserved = reserved, 0
                    consume("cancelled", rest)
                    order = cancel_due = None
                elif cancel_due is None and request["policy"] == "reprice" and ask != limit:
                    consume("cancel", reserved, limit)
                    cancel_due = available + latency
            if not reserved:
                if ask > request["max_price"] or goal > request["max_position"]:
                    if signal == "lose_placement":
                        raise ValueError("Uncertain order was never admitted.")
                    status = "refused"
                    consume("refused", goal - filled, ask)
                    continue
                reserved, limit, order = goal - filled, ask, number
                eligible = available + latency
                consume("place", reserved, limit)
                status = "working"
                if signal == "lose_placement":
                    consume("uncertain", reserved, limit)
                    status = "uncertain"

        if (
            not self.trace
            or next(rows, None) is not None
            or self.reserved != reserved
            or self.filled != filled
            or self.spent != spent
            or self.fee_1e4 != spent * request["fee_bps"]
            or self.status != status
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

    def _closures(self, ticks: list[dict[str, Any]]) -> Iterator[tuple[int, int | None]]:
        """Yield exclusive ends with the first instant each window is observable."""
        threshold = self.threshold
        sampling = self.sampling.removesuffix("_imbalance")
        signed = sampling != self.sampling
        measure = end = 0
        previous = -1
        for index, tick in enumerate(ticks):
            now = tick["time_ns"]
            if (
                now < previous
                or tick["price"] <= 0
                or tick["side"] not in ("buy", "sell")
                or tick["quantity"] <= 0
            ):
                raise ValueError("Invalid trade.")
            if sampling == "time_ns":
                # Epoch bins are right-closed. A new bin reveals the previous close.
                if index and (previous - 1) // threshold != (now - 1) // threshold:
                    end = index
                    yield end, now
            else:
                amount = 1 if sampling in {"tick", "ticks"} else tick["quantity"]
                if sampling == "notional":
                    amount *= tick["price"]
                measure += -amount if signed and tick["side"] == "sell" else amount
                if abs(measure) >= threshold:
                    end = index + 1
                    yield end, now
                    measure = 0
            previous = now
        if end < len(ticks):
            yield len(ticks), None

    def verify(self, request: dict[str, Any]) -> None:
        """Reconcile whole trades in order, including any incomplete tail."""
        ticks = request["trades"]
        offset = 0
        bars = [*self.bars, *([self.partial] if self.partial else [])]
        for bar, (end, available) in zip(bars, self._closures(ticks), strict=True):
            if bar.ticks != end - offset or bar.available_ns != available:
                raise ValueError("Invalid bar boundary.")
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
            offset = end
