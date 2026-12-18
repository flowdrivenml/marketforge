"""Read historical Builder metadata without importing or invoking Workshop."""

import hashlib
import json
import os
import re
import stat
from collections.abc import Generator
from contextlib import contextmanager
from dataclasses import dataclass
from itertools import islice
from pathlib import Path
from typing import cast

_KINDS = ("depth", "trades")
_DIGEST = r"[0-9a-f]{64}"
_RECEIPT = re.compile(rf"assessment-({_DIGEST})\.json")
_MAX_ENTRIES = 4096
_MAX_RECORDS = 512
_MAX_BYTES = 256 * 1024


@dataclass(frozen=True, order=True)
class Key:
    kind: str
    digest: str


@dataclass(frozen=True)
class BookStore:
    storage: str
    capacity: int | None
    grid: tuple[int, int, int] | None = None


@dataclass(frozen=True)
class Topology:
    layout: str
    symbols: tuple[str, ...]
    groups: tuple[tuple[int, ...], ...]
    output: str
    ack_ms: int | None
    limit: str
    stores: tuple[BookStore, ...] = ()
    revisions: tuple[int | None, ...] = ()
    reconnects: tuple[int, ...] = ()
    feeds: tuple[str, ...] = ()


@dataclass(frozen=True)
class Finding:
    requirement: str
    status: str
    reason: str
    references: tuple[str, ...]


@dataclass(frozen=True)
class Role:
    name: str
    identity: str
    findings: tuple[Finding, ...]


@dataclass(frozen=True)
class Wire:
    provider: str
    consumer: str
    value: str


@dataclass(frozen=True)
class Build:
    key: Key
    error: str = ""
    selection: str = ""
    build: str = ""
    executable: str = ""
    status: str = ""
    composition: str = ""
    roles: tuple[str, ...] = ()
    limits: str = ""
    profile: str = ""
    target: str = ""
    gaps: tuple[str, ...] = ()
    topology: Topology | None = None
    execution: str = ""
    dispatch: str = ""
    wiring: tuple[Wire, ...] = ()
    occurrences: tuple[Role, ...] = ()

    def matches(self, query: str) -> bool:
        fields = (
            self.key.kind,
            self.key.digest,
            self.selection,
            self.build,
            self.executable,
            self.status,
            self.composition,
            self.profile,
            self.target,
            self.error,
            *self.roles,
        )
        return any(query in field.casefold() for field in fields)


@dataclass(frozen=True)
class Page:
    rows: tuple[Build, ...]
    total: int
    issues: tuple[str, ...]


@contextmanager
def _directory(name: str | Path, parent: int | None = None) -> Generator[int]:
    fd = os.open(name, os.O_DIRECTORY | os.O_NOFOLLOW | os.O_RDONLY, dir_fd=parent)
    try:
        yield fd
    finally:
        os.close(fd)


@contextmanager
def _store(root: Path, kind: str) -> Generator[int]:
    with (
        _directory(root) as project,
        _directory("target", project) as target,
        _directory("workshop", target) as workshop,
        _directory(kind, workshop) as store,
    ):
        yield store


type Document = dict[str, object]


def _unique(items: list[tuple[str, object]]) -> Document:
    obj = dict(items)
    if len(obj) != len(items):
        raise ValueError("Duplicate field")
    return obj


def _object(value: object) -> Document:
    if not isinstance(value, dict):
        raise ValueError("Expected object")
    return cast(Document, value)


def _token(value: object, pattern: str = r"[a-zA-Z0-9_.-]{1,96}") -> str:
    if not isinstance(value, str) or not re.fullmatch(pattern, value):
        raise ValueError("Invalid metadata field")
    return value


def _read(parent: int, name: str) -> Document:
    fd = os.open(name, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=parent)
    with os.fdopen(fd, "rb") as stream:
        if not stat.S_ISREG(os.fstat(fd).st_mode):
            raise ValueError("Invalid file")
        data = stream.read(_MAX_BYTES + 1)
    if len(data) > _MAX_BYTES:
        raise ValueError("Oversized metadata")
    return _object(json.loads(data.decode("utf-8"), object_pairs_hook=_unique))


def _digest(obj: Document) -> str:
    # Match workshop.conformance.evidence.canonical, including ASCII escaping.
    canonical = json.dumps(obj, sort_keys=True, allow_nan=False, separators=(",", ":"))
    return hashlib.sha256(canonical.encode()).hexdigest()


def _limits(spec: Document) -> str:
    if "limits" not in spec:
        return ""
    fields: list[str] = []
    for name, count in sorted(_object(spec["limits"]).items()):
        if name not in ("sockets", "book_slots", "writer_threads", "queue_lines"):
            raise ValueError("Unknown limit")
        if count is not None:
            if type(count) is not int or count < 0 or count.bit_length() > 256:
                raise ValueError("Invalid limit")
            fields.append(f"{name}={count}")
    return ", ".join(fields)


class _InvalidDetail(ValueError):
    """Fixed diagnostics safe to present alongside the assessment key."""


def _list(value: object, maximum: int) -> list[object]:
    if not isinstance(value, list):
        raise _InvalidDetail("Invalid collection")
    items = cast(list[object], value)
    if len(items) > maximum:
        raise _InvalidDetail("Oversized collection")
    return items


def _text(value: object) -> str:
    if not isinstance(value, str) or not 1 <= len(value) <= 256 or not value.isprintable():
        raise _InvalidDetail("Invalid display text")
    return value


def _positive(value: object) -> int:
    if type(value) is not int or not 0 < value < 2**64:
        raise _InvalidDetail("Invalid allowance")
    return value


def _topology(kind: str, spec: Document, nodes: Document) -> Topology | None:
    if spec.keys() <= {"limits"}:
        return None
    if kind == "trades":
        if "reconnect" in spec:
            raise _InvalidDetail("Unexpected depth reconnect policy")
        return _trade_topology(spec, nodes)
    return _depth_topology(spec, nodes)


def _revision(binding: Document) -> int | None:
    if "revision" not in binding:
        return None
    revision = binding["revision"]
    if type(revision) is not int or not 0 <= revision < 2**64:
        raise _InvalidDetail("Invalid instrument revision")
    return revision


def _recorded_binding(nodes: Document, role: str) -> Document | None:
    """Some historical summaries carry only identity and requirements."""
    node = _object(nodes.get(role, {}))
    if "candidate" not in node:
        return None
    return _object(_object(node["candidate"])["binding"])


def _trade_topology(spec: Document, nodes: Document) -> Topology | None:
    subscriptions = [_object(item) for item in _list(spec["subscriptions"], 3)]
    symbols = tuple(_token(item["symbol"]) for item in subscriptions)
    indices = tuple(range(len(symbols)))
    if "allocation" not in spec:
        if "second_feed" in spec:
            raise _InvalidDetail("Missing mixed trade allocation")
        return None
    allocation = spec["allocation"]
    groups: tuple[tuple[int, ...], ...]
    if allocation == "one_connection" and len(indices) in (1, 2):
        groups = (indices,)
        layout = "one_connection"
    elif allocation == "shared_trio" and len(indices) == 3:
        if (
            spec.get("feed") != "bitget"
            or spec.get("market") != "spot"
            or spec.get("encoding") not in ("json", "sbe")
            or any(sub.get("native") != "base" for sub in subscriptions)
        ):
            raise _InvalidDetail("Unsupported shared trio")
        groups = (indices,)
        layout = "shared_trio"
    elif (allocation == "dedicated" and len(indices) == 2) or (
        allocation == "dedicated_trio" and len(indices) == 3
    ):
        groups = tuple((i,) for i in indices)
        layout = str(allocation)
    elif isinstance(allocation, dict) and len(indices) == 3:
        hybrid = cast(Document, allocation)
        isolated = hybrid.get("isolated")
        if hybrid.keys() != {"isolated"} or type(isolated) is not int or isolated not in indices:
            raise _InvalidDetail("Invalid isolated index")
        groups = (tuple(i for i in indices if i != isolated), (isolated,))
        layout = f"hybrid (isolated {isolated})"
    else:
        raise _InvalidDetail("Unsupported allocation or subscription count")
    if len(set(symbols)) != len(symbols) or spec.keys() & {"ordinary", "placement", "rpi_store"}:
        raise _InvalidDetail("Contradictory trade specification")
    feeds: tuple[str, ...] = ()
    if "second_feed" in spec:
        feeds = (_token(spec.get("feed")), _token(spec["second_feed"]))
        if set(feeds) != {"okx", "okx-all"} or allocation != "dedicated":
            raise _InvalidDetail("Unsupported mixed trade allocation")
    okx_pair = (
        allocation == "dedicated"
        and (spec.get("feed") == "okx" or bool(feeds))
        and spec.get("encoding") == "json"
        and spec.get("market") == "spot"
        and all(sub.get("native") == "base" for sub in subscriptions)
    )
    if okx_pair:
        for index, feed in enumerate(feeds or ("okx", "okx")):
            binding = _recorded_binding(nodes, f"{index}.feed")
            if binding is None:
                continue
            config = _object(binding["configuration"])
            channel, endpoint = (
                ("trades", "public") if feed == "okx" else ("trades-all", "business")
            )
            if (
                config.get("name") != channel
                or config.get("endpoint") != endpoint
                or config.get("market") != "spot"
                or config.get("exchange") != "okx"
                or _object(config["data"]).get("format") != "json"
            ):
                raise _InvalidDetail("Inconsistent OKX trade channel")
    if allocation == "shared_trio" or okx_pair:
        for field in ("price_scale", "quantity_scale"):
            scales = [sub.get(field) for sub in subscriptions]
            if any(value is not None for value in scales) and not all(
                type(value) is int and 0 <= value <= 28 for value in scales
            ):
                raise _InvalidDetail("Inconsistent trade decoder")
    if (
        len(groups) > 1
        and not okx_pair
        and (
            ("feed" in spec and spec["feed"] != "bitget")
            or ("market" in spec and spec["market"] != "spot")
            or any("native" in sub and sub["native"] != "base" for sub in subscriptions)
        )
    ):
        raise _InvalidDetail("Unsupported multi-owner trade specification")
    limit = ""
    if "frame_limit" in spec:
        limit = "unlimited" if spec["frame_limit"] is None else str(_positive(spec["frame_limit"]))
    ack = _positive(spec["ack_ms"]) if "ack_ms" in spec else None
    return Topology(
        layout,
        symbols,
        groups,
        "diagnostic writer",
        ack,
        limit,
        revisions=tuple(map(_revision, subscriptions)),
        feeds=feeds,
    )


def _book_store(depth: Document, *, minimum: int, required: bool) -> BookStore:
    name = _token(depth["storage"])
    if name not in ("btree", "vec-linear", "vec-binary", "dense-linear", "dense-bitmap"):
        raise _InvalidDetail("Unsupported book storage")
    grid = depth.get("grid")
    if not required and "capacity" not in depth and grid is None:
        return BookStore(name, None)
    capacity = _positive(depth["capacity"])
    if not minimum <= capacity <= (2**63 - 1) // 128:
        raise _InvalidDetail("Invalid book capacity")
    if name.startswith("dense-"):
        lo, hi, step = (_positive(n) for n in _list(grid, 3))
        if (
            max(lo, hi, step) >= 2**63
            or lo % step
            or hi % step
            or (hi - lo) // step + 1 != capacity
        ):
            raise _InvalidDetail("Invalid dense grid")
        return BookStore(name, capacity, (lo, hi, step))
    if grid is not None:
        raise _InvalidDetail("Unexpected book grid")
    return BookStore(name, capacity)


def _pair_reconnects(spec: Document, depth: Document, nodes: Document) -> tuple[int, ...]:
    if "reconnect" not in spec:
        for role in ("0.session", "1.session"):
            binding = _recorded_binding(nodes, role)
            if binding is None:
                continue
            declaration = _object(binding["declaration"])
            config = _object(binding["configuration"])
            if (
                declaration.get("version") == "2"
                or declaration.get("revision") == "2"
                or config.keys() & {"reconnects", "backoff_ms", "v2_publication_cap"}
            ):
                raise _InvalidDetail("Missing paired reconnect policy")
        return ()
    if spec["reconnect"] != "native-v2":
        raise _InvalidDetail("Unknown depth reconnect policy")
    cap = _positive(depth.get("frame_limit"))
    for owner, feed in enumerate(("books", "books-rpi")):
        binding = _recorded_binding(nodes, f"{owner}.session")
        if binding is None:
            raise _InvalidDetail("Missing paired session binding")
        declaration = _object(binding["declaration"])
        config = _object(binding["configuration"])
        if (
            declaration.get("version") != "2"
            or declaration.get("revision") != "2"
            or config.get("feed") != feed
            or type(config.get("reconnects")) is not int
            or config["reconnects"] != 1 - owner
            or _positive(config.get("backoff_ms")) != 1
            or _positive(config.get("v2_publication_cap")) != cap
        ):
            raise _InvalidDetail("Inconsistent paired reconnect policy")
    return (1, 0)


def _depth_topology(spec: Document, nodes: Document) -> Topology:
    groups: tuple[tuple[int, ...], ...]
    reconnects: tuple[int, ...] = ()
    if "ordinary" in spec:
        depth = _object(spec["ordinary"])
        expected = {
            "venue": "okx",
            "market": "spot",
            "feed": "books",
            "encoding": "json",
            "depth": 400,
            "interval_ms": 100,
            "native": "base",
        }
        if (
            spec.keys() - {"ordinary", "limits", "rpi_store", "reconnect"}
            or depth.keys()
            & {"reconnect", "rpi_store", "second_feed", "subscriptions", "allocation"}
            or any(type(depth.get(k)) is not type(v) or depth[k] != v for k, v in expected.items())
            or depth.get("storage") in (None, "none")
            or depth.get("snapshot") is not None
            or "limits" in depth
            or depth.get("placement", "inline") != "inline"
        ):
            raise _InvalidDetail("Unsupported ordinary/RPI specification")
        reconnects = _pair_reconnects(spec, depth, nodes)
        ordinary = _book_store(depth, minimum=400, required="rpi_store" in spec or bool(reconnects))
        rpi = ordinary
        if "rpi_store" in spec:
            override = _object(spec["rpi_store"])
            if override.keys() != {"storage", "capacity", "grid"}:
                raise _InvalidDetail("Invalid RPI override")
            rpi = _book_store(override, minimum=400, required=True)
            if rpi == ordinary:
                raise _InvalidDetail("Redundant RPI override")
        stores = (ordinary, rpi)
        layout = "ordinary/RPI pair"
        symbols = ("books", "books-rpi")
        groups = ((0,), (1,))
        output = "inline callbacks, shared diagnostic writer"
    else:
        depth = spec
        if (
            spec.keys() & {"rpi_store", "reconnect", "second_feed", "subscriptions", "allocation"}
            or spec.get("venue") not in ("bitget", "bitget-usdc", "binance", "bybit", "gate", "okx")
            or spec.get("placement", "inline") not in ("inline", "writer")
        ):
            raise _InvalidDetail("Unsupported depth layout")
        stores = (
            ()
            if depth.get("storage") == "none"
            else (_book_store(depth, minimum=1, required=False),)
        )
        layout = "single depth"
        symbols = (_token(depth["feed"]),)
        groups = ((0,),)
        output = _token(depth.get("placement", "inline"))
    symbol = _token(depth["symbol"])
    symbols = tuple(f"{name} {symbol}" for name in symbols)
    if "rpi_store" not in spec:
        layout += f" ({_token(depth['storage'])})"
    limit = str(_positive(depth["frame_limit"])) if "frame_limit" in depth else ""
    ack = _positive(depth["ack_ms"]) if "ack_ms" in depth else None
    return Topology(
        layout,
        symbols,
        groups,
        output,
        ack,
        limit,
        stores,
        (_revision(depth),) * len(symbols),
        reconnects,
    )


def _references(finding: Document, requirement: str) -> tuple[str, ...]:
    cases: dict[str, str] = {}
    for item in _list(finding.get("cases", []), 32):
        case = _object(item)
        if case["requirement"] != requirement:
            raise _InvalidDetail("Invalid case requirement")
        cases[_digest(case)] = _text(case["case"])
    refs = [f"Case {name}  {digest}" for digest, name in cases.items()]
    evidence = _object(finding.get("evidence", {}))
    if len(evidence) > 64:
        raise _InvalidDetail("Oversized evidence")
    for result, value in sorted(evidence.items()):
        _token(result, r"[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}")
        digest, outcome = _list(value, 2)
        if _token(digest, _DIGEST) not in cases or outcome not in (
            "passed",
            "failed",
            "not_verified",
            "not_applicable",
            "execution_error",
        ):
            raise _InvalidDetail("Invalid evidence reference")
        refs.append(f"Result {result}  {outcome}  {digest}")
    return tuple(refs)


def _roles(nodes: Document) -> tuple[tuple[Role, ...], tuple[str, ...]]:
    if not 1 <= len(nodes) <= 128:
        raise _InvalidDetail("Invalid role inventory")
    roles: list[Role] = []
    gaps: list[str] = []
    for role, value in sorted(nodes.items()):
        _token(role)
        node = _object(value)
        identity = _token(node["identity"], _DIGEST)
        findings: list[Finding] = []
        for requirement, item in sorted(_object(node["requirements"]).items()):
            finding = _object(item)
            status = _token(finding["status"])
            if status not in ("verified", "declared", "unresolved", "incompatible"):
                raise _InvalidDetail("Invalid finding")
            findings.append(
                Finding(
                    _token(requirement),
                    status,
                    _text(finding["reason"]) if "reason" in finding else "",
                    _references(finding, requirement),
                )
            )
        statuses = {finding.status for finding in findings}
        gaps.extend(f"{role} {status}" for status in sorted(statuses - {"verified"}))
        roles.append(Role(role, identity, tuple(findings)))
    return tuple(roles), tuple(gaps)


def _wires(
    kind: str, plan: Document, roles: tuple[str, ...], topology: Topology | None
) -> tuple[Wire, ...]:
    owners: dict[str, int] = {}
    sinks = {"consumer"}
    if topology:
        multiple = len(topology.groups) > 1
        if kind == "depth" and multiple:
            sinks = {"0.consumer", "1.consumer"}
        # Positions prefix subscription roles. Socket roles instead carry the
        # physical owner index, omitted for a single connection.
        position_roles = ("feed", "price", "quantity") if kind == "trades" else ("feed",)
        connection_roles = (
            ("socket", "requests", "heartbeat", "projection", "ack", "classifier")
            if kind == "trades"
            else ("socket", "session", "snapshot", "consumer")
        )
        for owner, group in enumerate(topology.groups):
            for logical in group:
                for name in position_roles:
                    owners[f"{logical}.{name}"] = owner
            for name in connection_roles:
                owners[f"{owner}.{name}" if multiple else name] = owner
        for role in roles:
            if (
                re.match(r"-?[0-9]+\.", role)
                or role.rsplit(".", 1)[-1] in (*position_roles, *connection_roles)
            ) and role not in owners:
                raise _InvalidDetail("Invalid role index")
    wires: list[Wire] = []
    for item in _list(plan.get("wiring", []), 256):
        wire = _object(item)
        provider = _token(wire["provider"])
        consumer = _token(wire["consumer"])
        if provider not in roles or (consumer not in roles and consumer not in sinks):
            raise _InvalidDetail("Invalid wire reference")
        if provider in owners and consumer in owners and owners[provider] != owners[consumer]:
            raise _InvalidDetail("Contradictory wire ownership")
        wires.append(Wire(provider, consumer, _text(wire["value"]) if "value" in wire else ""))
    return tuple(wires)


def _load(store: int, key: Key) -> Build:
    try:
        receipt = _read(store, f"assessment-{key.digest}.json")
        if _digest(receipt) != key.digest:
            return Build(key, "Assessment digest mismatch")
        plan = _object(receipt["plan"])
        selection = _token(receipt["selection"], _DIGEST)
        composition = _token(receipt["composition"])
        if receipt["compiled"] is not True or composition != plan["composition"]:
            return Build(key, "Inconsistent assessment")
        nodes = _object(plan["nodes"])
        occurrences, gaps = _roles(nodes)
        roles = tuple(role.name for role in occurrences)
        spec = _object(plan["specification"])
        limits = _limits(spec)
        topology = _topology(key.kind, spec, nodes)
        status = _token(plan["status"])
        artifact = _token(receipt["artifact"], rf"{_DIGEST}-{_DIGEST}")
        build, executable = artifact.split("-")
        with _directory(artifact, store) as folder:
            manifest = _read(folder, "manifest.json")
        recipe = _object(manifest["recipe"])
        if (
            manifest["build"] != build
            or manifest["executable"] != executable
            or _digest(recipe) != build
        ):
            return Build(key, "Manifest mismatch")
        compiler = _object(recipe["compiler"])
        return Build(
            key,
            selection=selection,
            build=build,
            executable=executable,
            status=status,
            composition=composition,
            roles=roles,
            topology=topology,
            execution=_text(plan["execution"]) if "execution" in plan else "",
            dispatch=_text(plan["dispatch"]) if "dispatch" in plan else "",
            wiring=_wires(key.kind, plan, roles, topology),
            occurrences=occurrences,
            limits=limits,
            gaps=gaps,
            profile=_token(compiler["profile"]),
            target=_token(compiler["target"]),
        )
    except OSError:
        return Build(key, "Metadata unavailable")
    except _InvalidDetail as exc:
        return Build(key, str(exc))
    except (ValueError, KeyError, RecursionError, OverflowError):
        return Build(key, "Invalid metadata")


def detail(root: Path, key: Key) -> Build:
    """Read both records again, including on a refresh of the same key."""
    if key.kind not in _KINDS or not re.fullmatch(_DIGEST, key.digest):
        raise ValueError("Invalid assessment key")
    try:
        with _store(root, key.kind) as store:
            return _load(store, key)
    except OSError:
        return Build(key, "Store unavailable")


def compare(root: Path, baseline: Key, selected: Key) -> tuple[Build, Build]:
    """Reopen two distinct assessments under one directory handle."""
    if baseline == selected or baseline.kind != selected.kind or baseline.kind not in _KINDS:
        raise ValueError("Choose two different assessments in the same store.")
    for key in (baseline, selected):
        if not re.fullmatch(_DIGEST, key.digest):
            raise ValueError("Invalid assessment key")
    try:
        with _store(root, baseline.kind) as store:
            left, right = _load(store, baseline), _load(store, selected)
    except OSError as exc:
        raise ValueError("Store unavailable") from exc
    for side, record in (("Baseline", left), ("Selected", right)):
        if record.error:
            raise ValueError(f"{side} {record.key.digest} · {record.error}")
    return left, right


def scan(root: Path, *, query: str = "", page: int = 0, size: int = 25) -> Page:
    """Filter the bounded inventory, then return a zero-based page in key order."""
    if page < 0 or not 1 <= size <= 100:
        raise ValueError("Invalid page")
    rows: list[Build] = []
    issues: list[str] = []
    start = page * size
    total = 0
    needle = query.strip().casefold()
    for kind in _KINDS:
        try:
            with _store(root, kind) as store, os.scandir(store) as entries:
                names = [entry.name for entry in islice(entries, _MAX_ENTRIES + 1)]
                keys = sorted(
                    Key(kind, match[1])
                    for name in names[:_MAX_ENTRIES]
                    if (match := _RECEIPT.fullmatch(name))
                )
                if len(names) > _MAX_ENTRIES or len(keys) > _MAX_RECORDS:
                    issues.append(f"{kind} scan incomplete")
                for key in keys[:_MAX_RECORDS]:
                    row = _load(store, key)
                    if row.matches(needle):
                        if start <= total < start + size:
                            rows.append(row)
                        total += 1
        except FileNotFoundError:
            continue
        except OSError:
            issues.append(f"{kind} store unavailable")
    return Page(tuple(rows), total, tuple(issues))
