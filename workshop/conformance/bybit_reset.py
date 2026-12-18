"""One-generation Bybit full recovery scripts. Positions are (update ID, engine sequence)."""

import json
from dataclasses import dataclass
from types import MappingProxyType
from typing import Literal

from workshop.builder.depth import Depth, Units
from workshop.builder.depth_peers import frame
from workshop.builder.plan import Plan
from workshop.conformance.sources import LoadedSource

SOURCE = LoadedSource(__file__)

Position = tuple[int, int]
INITIAL = (12, 30)
RESET = (1, 34)
ROUTE = "/v5/market/full_orderbook?category=spot&symbol=X"


@dataclass(frozen=True)
class Reset:
    image: Position | None
    delta: Position | None
    error: str | None


SCRIPTS = MappingProxyType(
    {
        "reset": Reset((2, 34), (2, 34), None),
        "stale_reset": Reset((20, 33), (20, 33), "Integrity(Unmatched)"),
        "mismatched_delta": Reset((2, 34), (3, 34), "Integrity(Unmatched)"),
        "reset_refused": Reset(None, None, "Budget"),
    }
)


HANDOFF = MappingProxyType(
    {
        "incremental_handoff": Reset((2, 34), (2, 34), None),
        "replacement_close": Reset(None, None, "Transport(Closed)"),
    }
)


def fixture(mode: Literal["direct", "prefix"], weight: int = 2) -> Depth:
    return Depth(
        venue="bybit",
        market="spot",
        feed="orderbook.full",
        interval_ms=200,
        symbol="X",
        revision=7,
        native="base",
        price=Units(scale=2),
        quantity=Units(scale=2),
        storage="btree",
        capacity=10000,
        snapshot=10000,
        weight=weight,
        changes=True,
        analytics=mode,
        quote_scale=2,
        ack_ms=3000,
        frame_limit=2,
    )


def handoff_fixture(mode: Literal["direct", "prefix"]) -> Depth:
    return fixture(mode, 2).model_copy(update={"frame_limit": 3})


def supported(direct: Plan, prefix: Plan, weight: int, *, queued: bool = False) -> tuple[str, ...]:
    if weight not in (1, 2):
        raise ValueError("Expected Bybit recovery weight 1 or 2")
    handoff = isinstance(direct.specification, Depth) and direct.specification.frame_limit == 3
    if queued and (weight != 2 or handoff):
        raise ValueError("Queued comparison requires weight two and cap two")
    expected_prefix = handoff_fixture("prefix") if handoff else fixture("prefix", weight)
    if queued:
        expected_prefix = expected_prefix.model_copy(update={"placement": "writer"})
    for plan, expected in (
        (direct, handoff_fixture("direct") if handoff else fixture("direct", weight)),
        (prefix, expected_prefix),
    ):
        actual = plan.specification
        if not isinstance(actual, Depth) or actual != expected.model_copy(
            update={
                "limits": actual.limits,
                "require_verified": actual.require_verified,
            }
        ):
            raise ValueError("Expected matching direct and prefix Bybit fixtures")
        config = plan.nodes["session"].candidate.binding.configuration
        if config.get("policy") != "BybitFull" or config.get("request_weight") != 1:
            raise ValueError("Expected BybitFull recovery at one unit per image")
    if queued:
        return ("reset", "replacement_close")
    if handoff:
        return tuple(HANDOFF)
    return tuple(n for n, s in SCRIPTS.items() if (s.image is None) == (weight == 1))


def delta(position: Position, *, bid: str | None = None) -> bytes:
    update, seq = position
    return frame(
        json.dumps(
            {
                "topic": "orderbook.full.X",
                "type": "delta",
                "ts": 71,
                "data": {
                    "s": "X",
                    "u": update,
                    "seq": seq,
                    "b": [["10", bid]] if bid is not None else [],
                    "a": [],
                },
            }
        )
    )


def image(position: Position) -> bytes:
    update, seq = position
    size = "2" if position == INITIAL else "5"
    return json.dumps(
        {
            "retCode": 0,
            "result": {
                "s": "X",
                "ts": 70,
                "u": update,
                "seq": seq,
                "b": [["10", size]],
                "a": [["12", "4"]],
            },
        }
    ).encode()
