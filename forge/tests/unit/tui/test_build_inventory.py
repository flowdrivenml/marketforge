"""Small Builder-format metadata fixtures. No generated executable required."""

import hashlib
import json
import os
from pathlib import Path

import pytest

from forge.tui import build_inventory as inventory
from forge.tui.build_inventory import Key, detail, scan
from forge.tui.build_views import comparison, describe


def _encode(obj: object) -> bytes:
    return json.dumps(obj, sort_keys=True, separators=(",", ":")).encode()


def _receipt(root: Path, key: Key) -> Path:
    return root / "target/workshop" / key.kind / f"assessment-{key.digest}.json"


def publish(
    root: Path,
    kind: str = "trades",
    *,
    profile: str = "release",
    executable: str = "b" * 64,
    selection: str = "a" * 64,
    roles: tuple[str, ...] = ("0.feed",),
    limits: dict[str, object] | None = None,
    **plan_fields: object,
) -> Key:
    recipe = {"compiler": {"profile": profile, "target": "x86_64-unknown-linux-gnu"}}
    build = hashlib.sha256(_encode(recipe)).hexdigest()
    exe = executable
    artifact = f"{build}-{exe}"
    directory = root / "target/workshop" / kind / artifact
    directory.mkdir(parents=True, exist_ok=True)
    (directory / "manifest.json").write_bytes(
        _encode({"recipe": recipe, "build": build, "executable": exe})
    )
    node = {"identity": "c" * 64, "requirements": {"book": {"status": "declared"}}}
    plan = {
        "specification": {} if limits is None else {"limits": limits},
        "nodes": dict.fromkeys(roles, node),
        "status": "experimental",
        "composition": "unverified",
        **plan_fields,
    }
    data = _encode(
        {
            "selection": selection,
            "artifact": artifact,
            "plan": plan,
            "compiled": True,
            "composition": "unverified",
        }
    )
    key = Key(kind, hashlib.sha256(data).hexdigest())
    _receipt(root, key).write_bytes(data)
    return key


def test_history(tmp_path: Path) -> None:
    assert scan(tmp_path).total == 0
    assert not list(tmp_path.iterdir())
    first = publish(tmp_path)
    second = publish(tmp_path, selection="d" * 64)
    third = publish(tmp_path, profile="thin-lto")
    pair = publish(tmp_path, "depth", roles=("0.socket", "1.socket"), limits={"sockets": 2})
    assert first.digest == "0c96201840a27612602a99e10a1df1fdad97ec55dc687f4885bffa348c8f5699"
    assert pair.digest == "71645462bbb37a97581ba881cf4be4e1840e5258b1df32b0dcd7ca508fdd1050"
    before = {p: p.stat().st_mtime_ns for p in tmp_path.rglob("*")}
    assert [scan(tmp_path, page=i, size=1).rows[0].key for i in range(4)] == sorted(
        [first, second, third, pair]
    )
    assert scan(tmp_path, query="THIN-LTO").rows == (detail(tmp_path, third),)
    assert scan(tmp_path, query="socket").rows == (detail(tmp_path, pair),)
    assert detail(tmp_path, pair).limits == "sockets=2"
    assert detail(tmp_path, first).gaps == ("0.feed declared",)
    assert detail(tmp_path, first).limits == ""
    assert detail(tmp_path, first).build == detail(tmp_path, second).build
    assert detail(tmp_path, first).build != detail(tmp_path, third).build
    assert before == {p: p.stat().st_mtime_ns for p in tmp_path.rglob("*")}
    with pytest.raises(ValueError):
        scan(tmp_path, size=101)


@pytest.mark.parametrize(
    "damage",
    [
        "duplicate",
        "oversize",
        "digest",
        "missing",
        "fifo",
        "link",
        "folder",
        "recipe",
        "executable",
        "deep",
    ],
)
def test_damage_is_local(tmp_path: Path, damage: str) -> None:
    key = publish(tmp_path)
    other = publish(tmp_path, profile="thin-lto")
    path = _receipt(tmp_path, key)
    row = detail(tmp_path, key)
    folder = path.parent / f"{row.build}-{row.executable}"
    manifest = folder / "manifest.json"
    if damage == "duplicate":
        path.write_bytes(b'{"compiled":true,' + path.read_bytes()[1:])
    elif damage == "oversize":
        path.write_bytes(path.read_bytes() + b" " * 262144)
    elif damage == "digest":
        path.write_bytes(b"{}")
    elif damage == "missing":
        manifest.unlink()
    elif damage == "fifo":
        path.unlink()
        os.mkfifo(path)
    elif damage in ("folder", "link"):
        target = folder if damage == "folder" else manifest
        target.rename(tmp_path / "outside")
        target.symlink_to(tmp_path / "outside")
    elif damage == "recipe":
        manifest.write_bytes(manifest.read_bytes().replace(b"release", b"other"))
    elif damage == "executable":
        manifest.write_bytes(manifest.read_bytes().replace(b"b" * 64, b"a" * 64))
    else:
        path.write_bytes(b"[" * 2000 + b"]" * 2000)
    assert detail(tmp_path, key).error
    assert [item.key for item in scan(tmp_path).rows if not item.error] == [other]
    path.unlink()
    assert detail(tmp_path, key).error
    assert scan(tmp_path).total == 1


def test_unsafe_fields_and_incomplete_scan(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    for key in (Key("../bad", "a" * 64), Key("trades", "../bad")):
        with pytest.raises(ValueError):
            detail(tmp_path, key)
    for key in (
        publish(tmp_path, limits={"sockets": True}),
        publish(tmp_path, limits={"writer_threads": False}),
        publish(tmp_path, limits={"queue_lines": -1}),
        publish(tmp_path, limits={"unknown": 2}),
        publish(tmp_path, roles=("[link]",)),
        publish(tmp_path, selection="x" * 64),
    ):
        assert detail(tmp_path, key).error
    monkeypatch.setattr(inventory, "_MAX_RECORDS", 2)
    result = scan(tmp_path)
    assert result.total == 2 and result.issues == ("trades scan incomplete",)
    (tmp_path / "target/workshop/depth").symlink_to(tmp_path / "target/workshop/trades")
    assert "depth store unavailable" in scan(tmp_path).issues


@pytest.mark.parametrize(
    ("field", "value"),
    [
        ("artifact", "../" + "a" * 64 + "-" + "b" * 64),
        ("artifact", "A" * 64 + "-" + "b" * 64),
        ("compiled", 1),
        ("plan", []),
        ("composition", "verified"),
    ],
)
def test_digest_alone_cannot_validate_assessment(tmp_path: Path, field: str, value: object) -> None:
    valid = publish(tmp_path)
    receipt: dict[str, object] = json.loads(_receipt(tmp_path, valid).read_bytes())
    changed = _encode({**receipt, field: value})
    invalid = Key(valid.kind, hashlib.sha256(changed).hexdigest())
    _receipt(tmp_path, invalid).write_bytes(changed)
    row = detail(tmp_path, invalid)
    assert row.error in ("Invalid metadata", "Inconsistent assessment")
    assert not row.build and not row.selection
    assert [r.key for r in scan(tmp_path).rows if not r.error] == [valid]


def trades(allocation: object, count: int) -> dict[str, object]:
    return {
        "allocation": allocation,
        "subscriptions": [{"symbol": symbol} for symbol in "ABC"[:count]],
        "ack_ms": 1250,
        "frame_limit": 9,
    }


@pytest.mark.parametrize(
    ("allocation", "groups"),
    [
        ("one_connection", ((0,),)),
        ("one_connection", ((0, 1),)),
        ("dedicated", ((0,), (1,))),
        ({"isolated": 0}, ((1, 2), (0,))),
        ({"isolated": 1}, ((0, 2), (1,))),
        ({"isolated": 2}, ((0, 1), (2,))),
        ("dedicated_trio", ((0,), (1,), (2,))),
    ],
)
def test_mapping(tmp_path: Path, allocation: object, groups: tuple[tuple[int, ...], ...]) -> None:
    key = publish(tmp_path, specification=trades(allocation, sum(map(len, groups))))
    record = detail(tmp_path, key)
    assert record.topology and record.topology.groups == groups
    text = describe(record)
    assert "Frame limit per owner  9" in text
    assert "timeout per owner (ms)  1250" in text
    for owner, group in enumerate(groups):
        scope = "shared" if len(group) > 1 else "independent"
        assert f"Owner {owner}  {scope} allowance" in text
        for local, logical in enumerate(group):
            assert f"Logical {logical} → local {local}  {'ABC'[logical]}" in text


ORDINARY = {
    "venue": "okx",
    "market": "spot",
    "feed": "books",
    "encoding": "json",
    "depth": 400,
    "interval_ms": 100,
    "native": "base",
    "symbol": "X",
    "storage": "btree",
    "frame_limit": 2,
}


def test_depth_and_legacy(tmp_path: Path) -> None:
    for placement in ("inline", "writer"):
        spec = ORDINARY if placement == "inline" else dict(ORDINARY, placement=placement)
        text = describe(detail(tmp_path, publish(tmp_path, "depth", specification=spec)))
        assert f"Output  {placement}" in text and "Stream 0  books X" in text
        assert "Publication limit per owner  2" in text
    legacy = describe(detail(tmp_path, publish(tmp_path)))
    assert "Topology unavailable" in legacy and "Case references unavailable" in legacy
    assert "0.feed declared" in legacy
    unlimited = publish(tmp_path, specification=dict(trades("one_connection", 1), frame_limit=None))
    assert "Frame limit per owner  unlimited" in describe(detail(tmp_path, unlimited))


RESULT = "01234567-aaaa-bbbb-cccc-0123456789ab"


def test_references(tmp_path: Path) -> None:
    scope = {
        "requirement": "B03.1",
        "case": "[bold]text[/bold]",
        "configuration": {"private": "hidden"},
    }
    digest = hashlib.sha256(_encode(scope)).hexdigest()
    finding = {
        "cases": [scope],
        "status": "unresolved",
        "reason": "missing proof",
        "evidence": {RESULT: [digest, "execution_error"]},
    }
    node = {
        "identity": "c" * 64,
        "requirements": {"B03.1": finding, "B01.1": {"status": "verified"}},
    }
    key = publish(
        tmp_path,
        nodes={"projection": node},
        wiring=[{"provider": "projection", "consumer": "consumer", "value": "literal"}],
    )
    text = describe(detail(tmp_path, key))
    for value in (
        digest,
        RESULT,
        "execution_error",
        "B03.1  unresolved",
        "missing proof",
        "B01.1  verified",
        "[bold]text[/bold]",
        "consumer (callback)",
    ):
        assert value in text
    assert "hidden" not in text and "projection verified" not in text


@pytest.mark.parametrize(
    ("kind", "fields"),
    [
        ("trades", {"specification": trades("future", 2)}),
        ("trades", {"specification": trades("dedicated", 3)}),
        ("trades", {"specification": trades("dedicated_trio", 2)}),
        ("trades", {"specification": trades("one_connection", 3)}),
        ("trades", {"specification": trades({"isolated": True}, 3)}),
        ("trades", {"specification": trades({"isolated": 3}, 3)}),
        ("trades", {"specification": dict(trades("dedicated", 2), frame_limit=False)}),
        (
            "trades",
            {
                "specification": trades("dedicated", 2),
                "nodes": {
                    "2.socket": {
                        "identity": "c" * 64,
                        "requirements": {"book": {"status": "declared"}},
                    }
                },
            },
        ),
        (
            "trades",
            {
                "specification": trades({"isolated": 0}, 3),
                "nodes": dict.fromkeys(
                    ("0.feed", "0.requests"),
                    {"identity": "c" * 64, "requirements": {"book": {"status": "declared"}}},
                ),
                "wiring": [{"provider": "0.feed", "consumer": "0.requests"}],
            },
        ),
        ("trades", {"wiring": [{"provider": "0.feed", "consumer": "absent"}]}),
        ("trades", {"execution": "too long" * 100}),
        ("trades", {"dispatch": "line\nbreak"}),
        (
            "trades",
            {
                "nodes": {
                    "socket": {
                        "identity": "a" * 64,
                        "requirements": {
                            "B": {"status": "verified", "evidence": {RESULT: ["a" * 64, "passed"]}}
                        },
                    }
                }
            },
        ),
        ("depth", {"specification": {"ordinary": dict(ORDINARY, market="linear")}}),
        ("depth", {"specification": {"ordinary": dict(ORDINARY, placement="writer")}}),
        ("depth", {"specification": dict(ORDINARY, placement="future")}),
        ("depth", {"specification": {"ordinary": dict(ORDINARY, storage="future")}}),
    ],
)
def test_malformed_details(tmp_path: Path, kind: str, fields: dict[str, object]) -> None:
    good = publish(tmp_path, kind)
    path = _receipt(tmp_path, good)
    receipt = json.loads(path.read_bytes())
    receipt["plan"].update(fields)
    data = _encode(receipt)
    bad = Key(kind, hashlib.sha256(data).hexdigest())
    _receipt(tmp_path, bad).write_bytes(data)
    assert "Metadata error" in describe(detail(tmp_path, bad))
    assert [row.key for row in scan(tmp_path).rows if not row.error] == [good]


def shared_trio() -> dict[str, object]:
    return dict(
        trades("shared_trio", 3),
        feed="bitget",
        market="spot",
        encoding="sbe",
        subscriptions=[{"symbol": symbol, "native": "base"} for symbol in "ABC"],
    )


def test_compare_owners_and_findings(tmp_path: Path) -> None:
    base = publish(
        tmp_path, specification=shared_trio(), roles=("0.feed", "1.feed", "2.feed", "socket")
    )
    for layout in ("dedicated_trio", {"isolated": 1}):
        selected = publish(
            tmp_path,
            specification=dict(trades(layout, 3), frame_limit=10),
            nodes={
                "0.feed": {"identity": "c" * 64, "requirements": {"book": {"status": "verified"}}},
                "1.feed": {"identity": "c" * 64, "requirements": {"book": {"status": "declared"}}},
                "0.socket": {"identity": "c" * 64, "requirements": {}},
            },
        )
        text = comparison(*inventory.compare(tmp_path, base, selected))
        for line in (
            "Assessment  Changed",
            "Selection  Same",
            "Build recipe  Same",
            "Executable digest  Same",
            "Layout  Changed",
            "Ordered symbols  Same",
            "Instrument revisions  Unavailable",
            "Owner groups  Changed",
            "Per-owner limit  Changed",
            "Logical 2 → local 2  C",
            "0.feed  Identity Same · Findings Changed",
            "1.feed  Identity Same · Findings Same",
            "socket  Removed",
            "0.socket  Added",
            "Wiring  Unavailable",
        ):
            assert line in text
    older = publish(tmp_path, profile="thin-lto", executable="f" * 64)
    text = comparison(*inventory.compare(tmp_path, base, older))
    for line in (
        "Topology  Unavailable",
        "Build recipe  Changed",
        "Executable digest  Changed",
        "Compiler profile  Changed",
    ):
        assert line in text


def test_compare_paired_grids(tmp_path: Path) -> None:
    spec = {
        "ordinary": dict(
            ORDINARY, revision=7, capacity=401, storage="dense-linear", grid=[900, 1300, 1]
        )
    }
    uniform = publish(tmp_path, "depth", specification=spec)
    store = dict(storage="dense-linear", capacity=401, grid=[1000, 1400, 1])
    mixed = publish(tmp_path, "depth", specification=dict(spec, rpi_store=store))
    text = comparison(*inventory.compare(tmp_path, uniform, mixed))
    assert "Book stores  Changed" in text
    assert "Instrument revisions  Same" in text and "books-rpi X@7" in text
    assert text.count("Grid 900–1300 step 1") == 3 and text.count("Grid 1000–1400 step 1") == 1
    tree = dict(storage="btree", capacity=400, grid=None)
    other = publish(tmp_path, "depth", specification=dict(spec, rpi_store=tree))
    assert "btree capacity 400" in describe(detail(tmp_path, other))
    assert "Configured book slots  1602" in describe(detail(tmp_path, other))


@pytest.mark.parametrize(
    "override",
    [
        None,
        {"storage": "btree", "capacity": 400},
        {"storage": "btree", "capacity": 400, "grid": [1, 400, 1]},
        {"storage": "vec-linear", "capacity": 399, "grid": None},
        {"storage": "dense-linear", "capacity": 400, "grid": [1, 401, 1]},
        {"storage": "dense-bitmap", "capacity": 400, "grid": [1, 400, True]},
        {"storage": "vec-linear", "capacity": 400, "grid": None, "extra": True},
        {"storage": "btree", "capacity": 400, "grid": None},
    ],
)
def test_bad_rpi_override(tmp_path: Path, override: object) -> None:
    key = publish(
        tmp_path,
        "depth",
        specification={"ordinary": dict(ORDINARY, capacity=400), "rpi_store": override},
    )
    assert detail(tmp_path, key).error


@pytest.mark.parametrize(
    "change",
    [
        {"market": "linear"},
        {"feed": "other"},
        {"encoding": None},
        {"subscriptions": [dict(symbol=s, native="base") for s in "AB"]},
        {
            "subscriptions": [
                dict(symbol=s, native="base", price_scale=1 if s == "A" else None) for s in "ABC"
            ]
        },
        {"subscriptions": [dict(symbol=s, native="base") for s in "ABA"]},
    ],
)
def test_bad_shared_trio(tmp_path: Path, change: dict[str, object]) -> None:
    key = publish(tmp_path, specification={**shared_trio(), **change})
    assert detail(tmp_path, key).error


def test_reopen_both_sides(tmp_path: Path) -> None:
    base = publish(tmp_path)
    other = publish(tmp_path, profile="thin-lto")
    left, right = inventory.compare(tmp_path, base, other)
    for invalid in (base, publish(tmp_path, "depth"), Key("trades", "../a")):
        with pytest.raises(ValueError):
            inventory.compare(tmp_path, base, invalid)
    folder = tmp_path / "target/workshop/trades" / f"{right.build}-{right.executable}"
    (folder / "manifest.json").write_text("{}")
    with pytest.raises(ValueError, match="Selected"):
        inventory.compare(tmp_path, base, other)
    _receipt(tmp_path, base).write_bytes(_receipt(tmp_path, other).read_bytes())
    with pytest.raises(ValueError, match="Baseline.*digest mismatch"):
        inventory.compare(tmp_path, left.key, right.key)
    _receipt(tmp_path, base).unlink()
    with pytest.raises(ValueError, match="Baseline.*unavailable"):
        inventory.compare(tmp_path, left.key, right.key)


@pytest.mark.parametrize(
    "change",
    [
        {"feed": "okx-all"},
        {"market": "linear"},
        {"encoding": "sbe"},
        {"allocation": "dedicated_trio"},
        {"subscriptions": [{"symbol": "A", "native": "base"}, {"symbol": "B", "native": "quote"}]},
        {
            "subscriptions": [
                {"symbol": "A", "native": "base", "price_scale": 2},
                {"symbol": "B", "native": "base"},
            ]
        },
    ],
)
def test_invalid_okx_pair(tmp_path: Path, change: dict[str, object]) -> None:
    spec = {
        **trades("dedicated", 2),
        "subscriptions": [{"symbol": s, "native": "base"} for s in ("BTC-USDT", "ETH-USDT")],
        "market": "spot",
        "encoding": "json",
        "feed": "okx",
        **change,
    }
    record = detail(tmp_path, publish(tmp_path, specification=spec))
    assert record.error and not record.topology


def test_pair_reconnect_policy(tmp_path: Path) -> None:
    base = {"ordinary": dict(ORDINARY, capacity=400)}
    old = publish(tmp_path, "depth", specification=base)
    spec = dict(base, reconnect="native-v2")
    configs = [
        {"feed": feed, "reconnects": 1 - owner, "backoff_ms": 1, "v2_publication_cap": 2}
        for owner, feed in enumerate(("books", "books-rpi"))
    ]
    nodes = {
        f"{owner}.session": {
            "identity": "c" * 64,
            "requirements": {},
            "candidate": {
                "binding": {
                    "configuration": config,
                    "declaration": {"version": "2", "revision": "2"},
                }
            },
        }
        for owner, config in enumerate(configs)
    }
    new = publish(tmp_path, "depth", specification=spec, nodes=nodes)
    text = comparison(*inventory.compare(tmp_path, old, new))
    assert "Native reconnect policy  Changed" in text
    assert "Publication limits span attempts" in text
    assert "Owner 0  independent allowance\n  Reconnect allowance  1" in text
    assert "Owner 1  independent allowance\n  Reconnect allowance  0" in text
    for field, invalid in (("reconnects", False), ("v2_publication_cap", 3), ("feed", "books")):
        original = configs[1][field]
        configs[1][field] = invalid
        bad = publish(tmp_path, "depth", specification=spec, nodes=nodes)
        assert detail(tmp_path, bad).error
        configs[1][field] = original
    unknown = publish(tmp_path, "depth", specification=dict(base, reconnect="v3"), nodes=nodes)
    assert detail(tmp_path, unknown).error
    assert detail(tmp_path, publish(tmp_path, "depth", specification=base, nodes=nodes)).error
    crossed = dict(ORDINARY, second_feed="okx-all")
    for bad_spec in (crossed, {"ordinary": crossed}):
        assert detail(tmp_path, publish(tmp_path, "depth", specification=bad_spec)).error


def test_mixed_okx_history(tmp_path: Path) -> None:
    base = {
        **trades("dedicated", 2),
        "subscriptions": [{"symbol": s, "native": "base"} for s in ("BTC-USDT", "ETH-USDT")],
        "market": "spot",
        "encoding": "json",
        "feed": "okx",
        "second_feed": "okx-all",
    }
    left = publish(tmp_path, specification=base)
    right = publish(tmp_path, specification=dict(base, feed="okx-all", second_feed="okx"))
    report = comparison(*inventory.compare(tmp_path, left, right))
    assert "Mixed OKX feeds  Changed" in report
    assert "BTC-USDT\n  OKX public trades (grouped)" in report
    assert "BTC-USDT\n  OKX business trades-all (individual)" in report
    config = {
        "name": "trades-all",
        "endpoint": "business",
        "exchange": "okx",
        "market": "spot",
        "data": {"format": "json"},
    }
    nodes = {
        "1.feed": {
            "identity": "d" * 64,
            "requirements": {},
            "candidate": {"binding": {"configuration": config}},
        }
    }
    assert not detail(tmp_path, publish(tmp_path, specification=base, nodes=nodes)).error
    omitted = {k: v for k, v in base.items() if k != "second_feed"}
    for incompatible in (omitted, dict(base, feed="okx-all", second_feed="okx")):
        assert detail(tmp_path, publish(tmp_path, specification=incompatible, nodes=nodes)).error
    for invalid in (
        dict(base, allocation="one_connection"),
        dict(base, market="linear"),
        dict(base, second_feed="okx"),
        dict(base, second_feed=None),
    ):
        assert detail(tmp_path, publish(tmp_path, specification=invalid)).error
