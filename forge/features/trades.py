"""Explicit conversion from an individual-trade ResearchRows selection to Spectra ticks."""

from decimal import Decimal
from typing import Any

from forge.lab.research import ResearchRows


def _units(value: object, scale: int) -> int:
    if not isinstance(value, Decimal) or not value.is_finite() or value <= 0:
        raise ValueError("Expected positive decimal price and base quantity.")
    numerator, denominator = value.as_integer_ratio()
    units, remainder = divmod(numerator * 10**scale, denominator)
    if remainder or units >= 2**63:
        raise ValueError("Amount is not exactly representable at the requested scale.")
    return units


def individual_trades(
    rows: ResearchRows, *, price_scale: int, quantity_scale: int, sampling: str, threshold: int
) -> dict[str, Any]:
    """Use only when the selected feed records individual executions with aggressor side."""
    if rows.request.kind != "trades" or rows.request.time_field != "event_timestamp_ns":
        raise ValueError("Spectra requires a trade selection on the event clock.")
    if any(type(s) is not int or not 0 <= s <= 18 for s in (price_scale, quantity_scale)):
        raise ValueError("Expected decimal scales from 0 to 18.")
    if type(threshold) is not int or not 0 < threshold < 2**64:
        raise ValueError("Expected a positive u64 sampling threshold.")
    trades: list[dict[str, Any]] = []
    for batch in rows.batches(batch_size=1024):
        for row in batch.to_pylist():
            if len(trades) >= 65_536:
                raise ValueError("Narrow the selection to at most 65,536 trades.")
            trade = row.get("trade", row)
            if (
                row.get("stream_id") != rows.request.stream_id
                or trade is None
                or trade.get("side") not in ("buy", "sell")
            ):
                raise ValueError("Expected the selected stream and a known aggressor side.")
            trades.append(
                {
                    "time_ns": row["event_timestamp_ns"],
                    "price": _units(trade["price"], price_scale),
                    "quantity": _units(trade.get("quantity_base"), quantity_scale),
                    "side": trade["side"],
                }
            )
    return {
        "version": 1,
        "stream": rows.request.stream_id,
        "price_scale": price_scale,
        "quantity_scale": quantity_scale,
        "sampling": sampling,
        "threshold": threshold,
        "trades": trades,
    }
