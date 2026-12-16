"""Offline cross-check of one pinned synthetic trace. No adapter or wire semantics."""

import hashlib
import json
from copy import deepcopy
from decimal import Decimal as D
from decimal import Inexact, localcontext
from pathlib import Path
from typing import Any

Row = dict[str, Any]


def grid(price: str, size: str) -> bool:
    p, q = D(price).normalize(), D(size).normalize()
    return (
        p > 0
        and q > 0
        and q * 1000 == (q * 1000).to_integral_value()
        and (
            p == p.to_integral_value()
            or (len(p.as_tuple().digits) <= 5 and p * 1000 == (p * 1000).to_integral_value())
        )
    )


def matches(scope: Row) -> bool:
    expected: Row = {
        "environment": "HyperliquidTestnet",
        "account": "acct-A",
        "signer": "signer-B",
        "delegated_authority": "grant-C",
        "subaccount": None,
        "market": "standard",
        "product": "perpetual",
        "asset_index": 37,
        "symbol": "SYN",
        "instrument_revision": 7,
        "szDecimals": 3,
        "quantity_unit": "base",
        "multiplier": "1",
        "settlement": "USDC",
        "min_notional": "10",
        "attempt": "P1",
        "slot": 0,
        "order_id": "901",
    }
    return scope == expected and all(type(scope[k]) is type(v) for k, v in expected.items())


def admit(book: dict[int, Row], row: Row, buy_limit: D) -> bool:
    key = row["tid"]
    if key in book:
        return book[key] == row
    if (row["oid"], row["coin"], row["side"], row["feeToken"]) != (901, "SYN", "buy", "USDC"):
        return False
    if not grid(row["px"], row["sz"]) or D(row["px"]) > buy_limit:
        return False
    book[key] = row
    return True


def check(data: Row) -> None:
    assert data["schema"] == "marketforge.g08.synthetic.v1"
    assert data["origin"] == "synthetic" and data["native_capture"] is False
    assert data["repository_revision"] == "2c312da91dea577591698d022c4a0c8720512701"
    scope = data["scope"]
    assert matches(scope)
    for k, v in (
        ("environment", "BybitTestnet"),
        ("environment", "OkxDemo"),
        ("account", "signer-B"),
        ("instrument_revision", 6),
        ("slot", False),
    ):
        assert not matches({**scope, k: v})
    for p, q, valid in data["grid_cases"]:
        assert grid(p, q) == valid
    for p, valid in (
        ("999.99", True),
        ("1000.01", False),
        ("1000.1", True),
        ("1234.500", True),
        ("-1", False),
    ):
        assert grid(p, "1") == valid
    assert grid("1.2345e3", "1.0010")
    minimum = D(scope["min_notional"])
    for p, q, valid in [*data["notional_cases"], ("12.5", "0.8", True), ("12.5", "0.799", False)]:
        assert (D(p) * D(q) * D(scope["multiplier"]) >= minimum) == valid
    book: dict[int, Row] = {}
    outbound = 0
    bound = effect = terminal = False
    cumulative = None
    gap = "Incomplete"
    total = buy_limit = D(0)
    revision = 0
    assert (
        data["columns"]
        == "outbound bound effect_proven cumulative distinct identified net_fee_USDC execution_gap unfilled executable".split()
    )
    for event, expected in zip(data["events"], data["expected"], strict=True):
        match event["kind"]:
            case "dispatch":
                assert (
                    event["send"] == "Uncertain"
                    and event["limit"] == "GTC"
                    and event["side"] == "buy"
                )
                assert grid(event["price"], event["size"])
                total = D(event["size"])
                buy_limit = D(event["price"])
                assert total * buy_limit * D(scope["multiplier"]) >= minimum
                outbound += 1
            case "associate":
                assert event["proof"] == "independent placement lookup"
                bound = str(event["oid"]) == scope["order_id"]
            case "fill":
                assert bound and admit(book, data["fills"][event["row"]], buy_limit)
            case "report":
                assert bound and event["order_revision"] > revision
                assert not terminal and event["status"] in ("PartiallyFilled", "Filled"), "status"
                revision = event["order_revision"]
                reported = D(event["cumulative"])
                assert 0 < reported <= total and (cumulative is None or reported >= cumulative)
                cumulative = reported
                terminal = event["status"] == "Filled"
                assert (cumulative == total) == terminal
                if gap != "Interrupted":
                    gap = None
            case "prove_placement":
                effect = bound and event["effect_revision"] == revision
            case "lose_continuity":
                assert event["family"] == "fills"
                gap = "Interrupted"
            case "history":
                staged: dict[int, Row] = {}
                for name in event["rows"]:
                    assert admit(staged, data["fills"][name], buy_limit), "history fill"
                gap = "Incomplete"
                assert type(event["complete"]) is bool
                if event["complete"]:
                    assert book.items() <= staged.items()
                    assert (event["origin"], event["through"], event["proof"]) == (
                        0,
                        2,
                        "synthetic complete membership",
                    )
                    assert sum(D(r["sz"]) for r in staged.values()) == cumulative
                    book = staged
                    gap = None
            case _:
                raise ValueError(event)
        qty = sum((D(r["sz"]) for r in book.values()), D(0))
        fee = sum(D(r["fee"]) for r in book.values()) if book else None
        if gap is None and qty != cumulative:
            gap = "Incomplete"
        residual = total - qty if effect and gap is None else None
        actual = [
            outbound,
            bound,
            effect,
            cumulative,
            len(book),
            qty,
            fee,
            gap,
            residual,
            D(0) if terminal else residual,
        ]
        assert actual == [
            D(x) if i in (3, 5, 6, 8, 9) and x is not None else x for i, x in enumerate(expected)
        ], actual
    assert outbound == 1 and len(book) == 2 and book[51]["time"] == book[52]["time"]
    for field, value in (
        ("px", "1234.4"),
        ("sz", "0.5"),
        ("fee", "0"),
        ("feeToken", "USD"),
        ("time", 999),
        ("side", "sell"),
        ("coin", "OTHER"),
        ("oid", 902),
    ):
        prior = book.copy()
        assert not admit(book, {**book[51], field: value}, buy_limit) and book == prior


def controls(data: Row) -> None:
    # Each variation preserves all ten expected rows. A partial page can
    # omit fill 51 and must not publish fill 52. Order and history clocks differ.
    partial = deepcopy(data)
    partial["events"][8]["rows"] = ["b"]
    check(partial)
    independent = deepcopy(data)
    independent["events"][7]["order_revision"] = 11
    check(independent)

    cancelled = deepcopy(data)
    cancelled["events"][4]["status"] = "Cancelled"
    overpriced = deepcopy(data)
    overpriced["fills"]["b"]["px"] = "1234.6"
    for label, invalid in (("status", cancelled), ("history fill", overpriced)):
        try:
            check(invalid)
        except AssertionError as error:
            if error.args != (label,):
                raise
            continue
        raise AssertionError(f"accepted {label}")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Enable assertions")
    raw = Path(__file__).with_name("fixture.json").read_bytes()
    digest = hashlib.sha256(raw).hexdigest()
    assert digest == "d0e534cfa90e2f853651e26dfdebf6e112f934b02b6d54922e713ddcf6c27a34"
    with localcontext() as ctx:
        ctx.traps[Inexact] = True
        data: Row = json.loads(raw)
        check(data)
        controls(data)
    print(digest, "10 prefixes, 14 grid, 4 minimum, 5 scope, 8 fill and 4 replay controls passed")
