"""Generate D02 expectations from B06 application bytes, independent of Rust.

Each JSON line identifies its immutable source and every ordered level. Input
selection comes from the original capture matrices, never the decoder.
"""

import hashlib
import json
import struct
import sys
from collections import Counter
from decimal import Decimal, getcontext
from pathlib import Path
from typing import Any, cast

getcontext().prec = 80
Record = dict[str, Any]
PINS = {
    "b04-19d8a39d": "a1524d197511cb48c1cd59c4dbcd01447f19ef588bc557d07afac81d16bdd935",
    "b04-a46269e1-bitget": "156557219357611c6df10ece709ec43b29e46a8208c4a835a9a854676fe1aa76",
}
XML = {
    "Bitget": "ca3c54ec37ffa790314df48b9e9c995710a7f35a59542987d5e8c92b51a8e99f",
    "GateIo": "0d781bcc0959c200edbbb5b99f6e6909022ad8a5f9280511872f24c49ec36b06",
}
FEEDS = {
    "Binance": {"depth", "partialDepth", "rpiDepth"},
    "Bybit": {"orderbook", "orderbook.full", "orderbook.rpi", "full_orderbook"},
    "Okx": {"books", "books5", "books-full", "books-rpi"},
    "GateIo": {"order_book", "order_book_update", "rpi_order_book", "obu", "rpi_obu"},
    "Bitget": {
        "orderbook",
        "rpi-orderbook",
        "books",
        "books1",
        "books5",
        "books50",
        "rpi-books",
        "rpi-books1",
        "rpi-books5",
        "rpi-books50",
    },
}


def checked(path: Path, expected: str) -> bytes:
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != expected:
        raise ValueError(f"unverified fixture {path}")
    return data


def binary(data: bytes, route: Record) -> Record:
    """XML field order, signed byte exponents and little-endian wire types."""
    width, template, schema, version = struct.unpack_from("<HHHH", data)
    expected = route["request"]["template"]
    if (schema, version, template) != (1, 5 if route["exchange"] == "Bitget" else 1, expected):
        raise ValueError("unexpected template")
    prev, first = None, None
    levels: list[tuple[str, int, int]] = []
    if template == 1001:
        engine, last, px, sz, sent, _, prev, action = struct.unpack_from("<QQbbQBQB4x", data, 8)
        kind = "Absolute" if action else "Snapshot"
    elif template == 1002:
        engine, bp, bq, ap, aq, px, sz, last, sent, _ = struct.unpack_from("<QqqqqbbQQB5x", data, 8)
        kind = "Observation"
        levels.extend([("Bid", bp, bq), ("Ask", ap, aq)])
    elif template == 3:
        sent, _, engine, full, first, last, px, sz = struct.unpack_from("<qbqBqqbb", data, 8)
        kind = "Snapshot" if full else "Absolute"
    elif template == 4:
        sent, event, engine, last, px, sz, _ = struct.unpack_from("<qbqqbbB", data, 8)
        kind = (
            "Observation"
            if route["name"] == "rpi_order_book"
            else "Snapshot"
            if event == 3
            else "Absolute"
        )
    elif template == 5:
        sent, event, engine, first, last, px, sz, _ = struct.unpack_from("<qbqqqbbB", data, 8)
        kind = "Snapshot" if event == 3 else "Absolute"
    else:
        raise ValueError(template)
    if template != 1002:
        offset = 8 + width
        for side in ("Bid", "Ask") if template == 3 else ("Ask", "Bid"):
            block, count = struct.unpack_from("<HH", data, offset)
            if block != 16:
                raise ValueError("group width")
            offset += 4
            for _ in range(count):
                price, amount = struct.unpack_from("<qq", data, offset)
                levels.append((side, price, amount))
                offset += block
    return dict(
        kind=kind,
        first=first,
        last=last,
        previous=prev,
        engine=engine * 1000,
        service=sent * 1000,
        levels=[
            [
                side,
                format(Decimal(price).scaleb(px), "f"),
                format(Decimal(amount).scaleb(sz), "f"),
                None,
            ]
            for side, price, amount in levels
        ],
    )


def millis(value: Any) -> int | None:
    return None if value is None else int(value) * 1_000_000


def text(data: bytes, route: Record) -> Record:
    envelope: Record = json.loads(data, parse_float=Decimal)
    venue, feed = route["exchange"], route["name"]
    rest = "get" in route["request"]
    group: Any = envelope.get("result", envelope.get("data", envelope))
    body: Record = cast(list[Record], group)[0] if isinstance(group, list) else group
    kind = "Snapshot"
    if not rest:
        if (
            feed
            in {
                "partialDepth",
                "books1",
                "books5",
                "rpi-books1",
                "rpi-books5",
                "rpi-books50",
                "rpi_order_book",
            }
            or (feed == "orderbook" and route["request"]["depth"] == 1)
            or (feed == "order_book" and route["market"] == "Spot")
        ):
            kind = "Observation"
        elif (
            venue == "Binance"
            or envelope.get("action") == "update"
            or envelope.get("type") == "delta"
            or (venue == "GateIo" and envelope.get("event") != "all" and not body.get("full"))
        ):
            kind = "Absolute"
    result: Record = dict(kind=kind, levels=[])
    if venue == "Binance":
        result.update(
            first=body.get("U"),
            previous=body.get("pu"),
            last=body.get("u", body.get("lastUpdateId")),
            engine=millis(body.get("T")),
            service=millis(body.get("E")),
        )
    elif venue == "Bybit":
        source = body if rest else envelope
        result.update(
            last=body["u"],
            cross=body["seq"],
            engine=millis(source.get("cts")),
            service=millis(source["ts"]),
        )
    elif venue == "GateIo":
        result.update(
            first=body.get("U"), last=body.get("id", body.get("u", body.get("lastUpdateId")))
        )
        if "update_us" in body:
            result.update(engine=body["update_us"] * 1000, service=body["current_us"] * 1000)
        else:
            result.update(
                engine=millis(body.get("t", body.get("update"))),
                service=millis(envelope.get("time_ms", body.get("current"))),
            )
    elif venue == "Okx":
        result.update(
            last=body["seqId"],
            previous=body.get("prevSeqId"),
            checksum=body.get("checksum"),
            engine=millis(body["ts"]),
        )
    elif venue == "Bitget":
        result.update(
            last=body.get("seq"),
            previous=body.get("pseq"),
            engine=millis(body["ts"]),
            service=millis(envelope.get("ts", envelope.get("requestTime"))),
        )
    for k in body:
        if k not in ("asks", "bids", "a", "b"):
            continue
        side = "Bid" if k[0] == "b" else "Ask"
        for row in body[k]:
            if isinstance(row, dict):
                obj = cast(Record, row)
                price, quantity = obj["p"], obj["s"]
                count = None
            else:
                price, quantity = row[:2]
                if feed == "orderbook.rpi" or feed.startswith("rpi-"):
                    quantity = Decimal(quantity) + Decimal(row[2])
                count = int(row[-1]) if venue == "Okx" else None
            result["levels"].append([side, str(price), str(quantity), count])
    return result


def main(root: Path) -> None:
    for venue, digest in XML.items():
        name = "gate" if venue == "GateIo" else "bitget"
        checked(root / "b04-schemas" / f"mfd-{name}.xml", digest)
    variants: dict[str, tuple[Path, Record]] = {}
    for run, digest in PINS.items():
        directory = root / run
        for route in json.loads(checked(directory / "matrix.json", digest)):
            if route["name"] in FEEDS[route["exchange"]] and route.get("connection") is not None:
                variants[route["variant"]] = (directory / route["connection"], route)
    counts: Counter[str] = Counter()
    for path, route in variants.values():
        manifest = json.loads(checked(path / "manifest.json", route["fixture_sha256"]))
        req = route["request"]
        matched = 0
        for entry in manifest["records"]:
            if entry["direction"] != "in" or not (
                entry["kind"] == "body" or entry["annotation"].get("count")
            ):
                continue
            file = path / f"{entry['ordinal']}.bin"
            data = checked(file, entry["sha256"])
            expected = binary(data, route) if entry["kind"] == "binary" else text(data, route)
            print(
                json.dumps(
                    dict(path=str(file), route=route, received=entry["utc_ns"], expected=expected),
                    separators=(",", ":"),
                )
            )
            matched += 1
        counts["REST" if "get" in req else "SBE" if req.get("template") else "JSON"] += bool(
            matched
        )
        if not matched:
            print("unverified", route["variant"], file=sys.stderr)
    print("verified source inventory", counts, file=sys.stderr)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
