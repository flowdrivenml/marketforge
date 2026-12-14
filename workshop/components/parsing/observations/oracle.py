"""Generate D12 expectations from B06 application bytes, independent of Rust.

Each JSON line identifies its immutable source and every ordered observation. Input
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

Record = dict[str, Any]
getcontext().prec = 100
PINS = {
    "b06-cf1a31d8-derivatives": "7e39c7be7e12ddcb29069d38d0648d329e2e5e5c9919403a598fef6980face10",
    "b04-19d8a39d": "a1524d197511cb48c1cd59c4dbcd01447f19ef588bc557d07afac81d16bdd935",
    "b04-a46269e1-bitget": "156557219357611c6df10ece709ec43b29e46a8208c4a835a9a854676fe1aa76",
    "b06-b0ccf1f6-rest": "c5f2fe5566a532445ffa64b9fccb1658dcbe300b50f5f18cbab4e568098ce3e7",
    "b06-b0ccf1f6-stream": "aebb7c76576f6e385f6714dc0e4cd12d04fa7aece5ecf698655f82c7fc8e0f5c",
}
XML = {
    "Bitget": "ca3c54ec37ffa790314df48b9e9c995710a7f35a59542987d5e8c92b51a8e99f",
    "GateIo": "0d781bcc0959c200edbbb5b99f6e6909022ad8a5f9280511872f24c49ec36b06",
}


def checked(path: Path, expected: str) -> bytes:
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != expected:
        raise ValueError(f"unverified fixture {path}")
    return data


def binary(data: bytes, route: Record) -> list[Record]:
    width, template, schema, version = struct.unpack_from("<4H", data)
    if (template, schema, version) != (
        route["request"]["template"],
        1,
        5 if route["exchange"] == "Bitget" else 1,
    ):
        raise ValueError("unexpected template")
    offset = 8 + width

    def string() -> str:
        nonlocal offset
        start = offset + 1
        offset = start + data[offset]
        return data[start:offset].decode("ascii")

    rows: list[Record] = []
    if template == 9:
        sent, event, block, count = struct.unpack_from("<qbHH", data, 8)
        offset += 4
        if block != 122 or event != 2:
            raise ValueError("unexpected Gate ticker layout")
        for _ in range(count):
            time, px, *prices = struct.unpack_from("<qb4q", data, offset)
            values = {
                name: [value, px]
                for name, value in zip(("Last", "Change", "Low", "High"), prices, strict=True)
            }
            for i, name in enumerate(
                (
                    "Mark",
                    "Index",
                    "ChangeRatio",
                    "Funding",
                    "OpenInterest",
                    "Volume",
                    "BaseVolume",
                    "Turnover",
                    "SettlementVolume",
                )
            ):
                exp, value = struct.unpack_from("<bq", data, offset + 41 + 9 * i)
                values[name] = [value, exp]
            offset += block
            symbol = string()
            string()
            string()
            string()
            rows.append(dict(symbol=symbol, fields=values, time_us=time, sent_us=sent))
        if string() != "futures.tickers":
            raise ValueError("wrong channel")
    else:
        if template == 1:
            sent, _, time, _, px, sz, ap, aq, bp, bq = struct.unpack_from("<qbqqbb4q", data, 8)
            if string() != "futures.book_ticker":
                raise ValueError("wrong channel")
        elif template == 1002:
            time, bp, bq, ap, aq, px, sz, _, sent, _ = struct.unpack_from("<Q4qbbQQB", data, 8)
        else:
            raise ValueError(template)
        rows.append(
            dict(
                symbol=string(),
                time_us=time,
                sent_us=sent,
                fields=dict(Bid=[bp, px], BidSize=[bq, sz], Ask=[ap, px], AskSize=[aq, sz]),
            )
        )
    if offset != len(data):
        raise ValueError("trailing or missing SBE bytes")
    return rows


# Native keys retain their wire units. No fractional value passes through float.
COMMON = {
    "Last": "last lastPrice",
    "Open": "open24h openPrice24h prevPrice24h openPrice",
    "Low": "low24h lowPrice24h low_24h lowPrice",
    "High": "high24h highPrice24h high_24h highPrice",
    "Volume": "vol24h volume24h volume_24h base_volume volume",
    "Turnover": "volCcy24h turnover24h volume_24h_quote quote_volume quoteVolume",
    "Bid": "bid1Price highest_bid bidPx bidPrice",
    "BidSize": "bid1Size highest_size bidSz bidQty",
    "Ask": "ask1Price lowest_ask askPx askPrice",
    "AskSize": "ask1Size lowest_size askSz askQty",
    "ChangeRatio": "price24hPcnt change_percentage priceChangePercent",
    "Change": "change_price priceChange",
    "Index": "idxPx index_price indexPrice",
    "Mark": "markPx mark_price markPrice",
    "Funding": "fundingRate funding_rate",
    "SettledFunding": "settFundingRate",
    "IndicativeFunding": "funding_rate_indicative",
    "OpenInterest": "openInterest oi total_size open_interest",
    "OpenInterestBase": "oiCcy",
    "OpenInterestUsd": "oiUsd open_interest_usd",
    "BaseVolume": "volume_24h_base",
    "SettlementVolume": "volume_24h_settle",
    "LongLiquidations": "long_liq_size",
    "ShortLiquidations": "short_liq_size",
}


def as_object(value: Any) -> Record:
    return cast(Record, value) if isinstance(value, dict) else {}


def text(data: bytes, route: Record) -> list[Record]:
    raw: Any = json.loads(data, parse_float=str)
    venue, name = route["exchange"], route["name"]
    rest = "get" in route["request"]
    envelope: Record = as_object(raw)
    sent = envelope.get(
        {
            "Binance": "E",
            "GateIo": "time_ms",
            "Bybit": "time" if rest else "ts",
            "Bitget": "requestTime" if rest else "ts",
            "Okx": "-",
        }[venue]
    )
    columns = COMMON.copy()
    if name == "liquidations-rest":
        columns = {
            "PositionSize": "size",
            "Size": "order_size",
            "ExecutionPrice": "fill_price",
            "OrderPrice": "order_price",
        }
    if name == "contract_stats":
        columns.pop("Mark")  # interval totals, not a quoted mark price
    if name == "public_liquidates":
        columns = {"OrderPrice": "price", "Size": "size"}
    if venue == "Bybit":
        columns["SingleOpenInterest"] = "singleOpenInterest"
    if venue == "Binance":
        if name == "markPrice":
            columns = {"Mark": "p", "Funding": "r", "Index": "i"}
        elif name == "forceOrder":
            columns = {"OrderPrice": "p", "ExecutionPrice": "ap", "Size": "q", "ExecutedSize": "z"}
            raw = raw["o"]
        elif not rest:
            columns = {
                "Bid": "b",
                "BidSize": "B",
                "Ask": "a",
                "AskSize": "A",
                "Last": "c",
                "Open": "o",
                "High": "h",
                "Low": "l",
                "Volume": "v",
                "Turnover": "q",
                "Change": "p",
                "ChangeRatio": "P",
            }
        else:
            columns["Turnover"] = "quoteVolume baseVolume"
    elif venue == "Bybit":
        raw = raw["result"]["list"] if rest else raw["data"]
        if name == "allLiquidation":
            columns = {"BankruptcyPrice": "p", "Size": "v"}
    elif venue == "GateIo":
        if not rest:
            raw = raw["result"]
        if name == "book_ticker":
            columns = {"Bid": "b", "BidSize": "B", "Ask": "a", "AskSize": "A"}
    else:
        raw = raw["data"]
        if name == "liquidation-orders":
            raw = [
                dict(entry, instId=group["instId"]) for group in raw for entry in group["details"]
            ]
            columns = {"LiquidationMark": "bkPx", "Size": "sz"}
        if name == "liquidation":
            columns = {"LiquidationPrice": "price", "Size": "amount"}
    results: list[Record] = []
    for item in cast(list[Record], raw) if isinstance(raw, list) else [cast(Record, raw)]:
        symbol = next(
            (item[k] for k in ("symbol", "instId", "s", "currency_pair", "contract") if k in item),
            route["symbol"],
        )
        fields: dict[str, str] = {}
        for field, keys in columns.items():
            for key in keys.split():
                if key in item and item[key] not in ("", None):
                    fields[field] = str(item[key])
        if route["request"].get("depth") == 1 and name not in ("bookTicker", "book_ticker"):
            for side, key in (("Bid", "b"), ("Ask", "a")):
                levels = item.get(key, item.get(side.lower() + "s", []))
                if levels:
                    row = levels[0]
                    fields[side] = row[0]
                    fields[side + "Size"] = row[1]
                    if name == "rpi-books1":
                        fields[side + "Rpi"] = row[2]
        if not fields and name != "tickers":
            raise ValueError((route["variant"], item))
        event = sent
        if venue == "GateIo":
            if name in {"contract_stats", "liquidations-rest"}:
                event = int(item["time"]) * 1000
            elif name == "public_liquidates":
                event = item["time"]
            else:
                event = item.get("cur_time" if rest else "t", sent)
        if venue == "Binance":
            if rest:
                event = item["time"] if name == "interest-rest" else item["closeTime"]
            elif name in {"bookTicker", "forceOrder"}:
                event = item.get("T", sent)
        if venue == "Bybit":
            event = item.get("T", envelope.get("cts", sent))
        if venue in {"Okx", "Bitget"}:
            event = item.get("ts", sent)
        settlement = item.get("fundingTime", item.get("nextFundingTime"))
        if venue == "Binance" and name == "markPrice":
            settlement = item.get("T")
        if "funding_next_apply" in item:
            settlement = int(item["funding_next_apply"]) * 1000
        results.append(
            dict(
                symbol=symbol,
                fields=fields,
                time_ms=int(event) if event is not None else None,
                sent_ms=sent,
                settlement_ms=int(settlement) if settlement else None,
            )
        )
    return results


def selected(route: Record) -> bool:
    return route["name"] in {
        "forceOrder",
        "allLiquidation",
        "liquidation",
        "liquidation-orders",
        "public_liquidates",
        "contract_stats",
        "ticker-rest",
        "interest-rest",
        "liquidations-rest",
        "ticker",
        "tickers",
        "miniTicker",
        "markPrice",
        "mark-price",
        "index-tickers",
        "open-interest",
        "funding-rate",
        "bbo-tbt",
        "bbo-rpi-tbt",
        "book_ticker",
        "bookTicker",
        "books1",
        "rpi-books1",
    } or (
        route["exchange"] == "Bybit"
        and route["name"] == "orderbook"
        and route["request"].get("depth") == 1
    )


def normalized(value: Any, percent: bool) -> str:
    if isinstance(value, list):
        pair = cast(list[int], value)
        number = Decimal(pair[0]).scaleb(pair[1])
    else:
        number = Decimal(value)
    return format(number.scaleb(-2 if percent else 0).normalize(), "f") if number else "0"


def main(root: Path) -> None:
    for venue, digest in XML.items():
        name = "gate" if venue == "GateIo" else "bitget"
        checked(root / "b04-schemas" / f"mfd-{name}.xml", digest)
    counts: Counter[str] = Counter()
    variants: dict[str, list[str]] = {}
    for run, digest in PINS.items():
        directory = root / run
        for route in json.loads(checked(directory / "matrix.json", digest)):
            if not selected(route) or "connection" not in route:
                continue
            path = directory / route["connection"]
            manifest = json.loads(checked(path / "manifest.json", route["fixture_sha256"]))
            key = route["variant"]
            matched = 0
            for entry in manifest["records"]:
                if entry["direction"] != "in" or not (
                    entry["kind"] == "body" or entry["annotation"].get("count")
                ):
                    continue
                file = path / f"{entry['ordinal']}.bin"
                data = checked(file, entry["sha256"])
                expected = binary(data, route) if entry["kind"] == "binary" else text(data, route)
                for row in expected:
                    row["normalized"] = {
                        key: normalized(
                            val, key == "ChangeRatio" and route["exchange"] in {"GateIo", "Binance"}
                        )
                        for key, val in row["fields"].items()
                    }
                print(
                    json.dumps(
                        dict(path=str(file), route=route, expected=expected), separators=(",", ":")
                    )
                )
                matched += bool(expected)
                counts["frames"] += 1
                counts["rows"] += len(expected)
            variants.setdefault(key, []).append(f"{run}/{path.name}={matched}")
    for key, refs in sorted(variants.items()):
        matched = any(not ref.endswith("=0") for ref in refs)
        counts[
            ("REST" if key.endswith("get") else "SBE" if "-sbe-" in key else "JSON")
            if matched
            else "unverified"
        ] += 1
        print(key, *refs, file=sys.stderr)
    print("verified source inventory", counts, file=sys.stderr)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
