"""Small Builder-format metadata fixtures. No generated executable required."""

import hashlib
import json
import os
from pathlib import Path

import pytest

from forge.tui import build_inventory as inventory
from forge.tui.build_inventory import Key, detail, scan


def _encode(obj: object) -> bytes:
    return json.dumps(obj, sort_keys=True, separators=(",", ":")).encode()


def _receipt(root: Path, key: Key) -> Path:
    return root / "target/workshop" / key.kind / f"assessment-{key.digest}.json"


def publish(
    root: Path,
    kind: str = "trades",
    *,
    profile: str = "release",
    selection: str = "a" * 64,
    roles: tuple[str, ...] = ("0.feed",),
    limits: dict[str, object] | None = None,
) -> Key:
    recipe = {"compiler": {"profile": profile, "target": "x86_64-unknown-linux-gnu"}}
    build = hashlib.sha256(_encode(recipe)).hexdigest()
    exe = "b" * 64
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
