"""Fixed E08 experimental subjects."""

from workshop.builder.depth import Depth, Units
from workshop.builder.plan import Trades
from workshop.conformance.trade_driver import selection

FIXED = Units(scale=2)
BASE = Depth(
    venue="bybit",
    market="spot",
    feed="orderbook",
    depth=50,
    interval_ms=20,
    symbol="X",
    revision=7,
    native="base",
    price=FIXED,
    quantity=FIXED,
    storage="btree",
    capacity=50,
)
OBS = BASE.model_copy(update={"depth": 1, "interval_ms": 10, "storage": "none", "capacity": None})
OKX = BASE.model_copy(
    update={
        "venue": "okx",
        "feed": "books",
        "depth": 400,
        "interval_ms": 100,
        "storage": "dense-bitmap",
        "grid": (900, 1300, 1),
        "capacity": 401,
        "analytics": "direct",
        "quote_scale": 2,
    }
)
BYBIT_TOTALS = {
    mode: BASE.model_copy(update={"analytics": mode, "quote_scale": 2})
    for mode in ("direct", "prefix")
}
SPECS: dict[str, Trades | Depth] = {
    "bitget-json": selection("json", True, 1),
    "bitget-sbe": selection("sbe", True, 1),
    "bybit-observe": OBS,
    "bybit-book": BASE,
    "bybit-direct": BYBIT_TOTALS["direct"],
    "bybit-prefix": BYBIT_TOTALS["prefix"],
    "okx-reset": OKX,
}
