"""Resolve current native providers and evidence for generated Live trade and depth plans."""

import subprocess
from collections.abc import Callable, Iterable
from pathlib import Path
from typing import Literal, Self

from pydantic import ConfigDict, Field, StrictBool, StrictInt, TypeAdapter, model_validator

from workshop.builder.compatibility import (
    Compatibility,
    Contribution,
    DepthCondition,
    DepthUse,
    Edge,
    Occurrence,
    assess_graph,
)
from workshop.builder.compatibility import Finding as Finding
from workshop.builder.compatibility import Limits as Limits
from workshop.builder.compatibility import Node as Node
from workshop.builder.compatibility import Wire as Wire
from workshop.builder.depth import Depth, DepthPair, inspect_depth
from workshop.builder.inputs import Inputs, current
from workshop.conformance.catalog import CatalogVerification
from workshop.conformance.evidence import Outcome, Scope, canonical
from workshop.conformance.workers import run_owned
from workshop.registry.catalog import Binding, Candidate, Inventory, Record, Values, digest
from workshop.registry.evidence import AmbiguousBinding, adverse, assess
from workshop.registry.store import Connection, Query, discover


class _TradeInput(Record):
    # Revalidate nested model_copy updates before JSON serialization can turn a bool into an int.
    model_config = ConfigDict(revalidate_instances="always")


class Subscription(_TradeInput):
    symbol: str
    revision: StrictInt
    native: Literal["base", "quote", "contracts"]
    price_scale: StrictInt | None = None
    quantity_scale: StrictInt | None = None
    signed_size: StrictBool = True


class Hybrid(_TradeInput):
    """Reserve a connection for this zero-based position among three subscriptions."""

    isolated: StrictInt = Field(ge=0, le=2)


type Layout = Literal["one_connection", "dedicated", "dedicated_trio", "shared_trio"] | Hybrid


class Trades(_TradeInput):
    limits: Limits = Field(default=Limits(), exclude_if=Limits.unconstrained)
    feed: Literal[
        "binance-trade",
        "binance-aggregate",
        "bitget",
        "bitget-usdc",
        "gate",
        "bybit",
        "okx",
        "okx-all",
    ]
    second_feed: Literal["okx", "okx-all"] | None = Field(
        default=None, exclude_if=lambda v: v is None
    )
    market: Literal["spot", "linear", "inverse"]
    encoding: Literal["json", "sbe"]
    subscriptions: tuple[Subscription, ...] = Field(min_length=1, max_length=3)
    allocation: Layout = "one_connection"
    ack_ms: StrictInt = 10000
    frame_limit: StrictInt | None = None
    # Consumer constraints on the resolved providers.
    frame_bytes: StrictInt = Field(default=1, gt=0)
    require_verified: tuple[str, ...] = ()

    @property
    def okx_pair(self) -> bool:
        return (
            (self.feed == "okx" or (self.feed == "okx-all" and self.second_feed == "okx"))
            and self.market == "spot"
            and self.encoding == "json"
            and len(self.subscriptions) == 2
            and all(s.native == "base" for s in self.subscriptions)
        )

    def feed_at(self, i: int) -> str:
        """Return the requested channel at a logical subscription position."""
        if not 0 <= i < len(self.subscriptions):
            raise IndexError("Unknown logical subscription")
        return self.second_feed if i == 1 and self.second_feed is not None else self.feed

    @model_validator(mode="after")
    def check_allocation(self) -> Self:
        count = len(self.subscriptions)
        if self.second_feed is not None and (
            self.allocation != "dedicated" or not self.okx_pair or self.feed == self.second_feed
        ):
            raise ValueError("Mixed feeds require dedicated OKX spot JSON trades and trades-all")
        if self.allocation == "one_connection":
            if count > 2:
                raise ValueError("One connection supports at most two subscriptions")
            return self

        hybrid = isinstance(self.allocation, Hybrid)
        if (
            (self.feed != "bitget" and not (self.allocation == "dedicated" and self.okx_pair))
            or self.market != "spot"
            or count != (2 if self.allocation == "dedicated" else 3)
            or any(s.native != "base" for s in self.subscriptions)
        ):
            if hybrid:
                raise ValueError("Hybrid allocation requires three Bitget spot base subscriptions")
            if self.allocation == "shared_trio":
                raise ValueError("Shared trio requires three Bitget spot base subscriptions")
            if self.allocation == "dedicated_trio":
                raise ValueError("Dedicated trio requires three Bitget spot base subscriptions")
            raise ValueError(
                "Dedicated allocation requires two Bitget spot base subscriptions or two OKX spot JSON trades"
            )

        # Local C04 exports cannot detect conflicts across connections.
        seen: set[str] = set()
        first = self.subscriptions[0]
        for i, sub in enumerate(self.subscriptions):
            if sub.symbol in seen:
                raise ValueError(f"duplicate subscription {i}: {sub.symbol}")
            seen.add(sub.symbol)
            if (first.price_scale is None) != (sub.price_scale is None) or (
                first.quantity_scale is None
            ) != (sub.quantity_scale is None):
                raise ValueError(f"subscription {i}: conflicting decimal and fixed specializations")
        return self

    @property
    def groups(self) -> tuple[tuple[int, ...], ...]:
        """Logical subscription indices in local C04 order for each socket."""
        indices = tuple(range(len(self.subscriptions)))
        if self.allocation in ("one_connection", "shared_trio"):
            return (indices,)
        if not isinstance(self.allocation, Hybrid):
            return tuple((i,) for i in indices)
        isolated = self.allocation.isolated
        return (tuple(i for i in indices if i != isolated), (isolated,))

    @property
    def loopback_only(self) -> bool:
        """All explicit allocation diagnostics are local, regardless of socket count."""
        return self.allocation != "one_connection"

    def connection_role(self, owner: int, role: str) -> str:
        return role if len(self.groups) == 1 else f"{owner}.{role}"

    def export(self, owner: int) -> str:
        """Serialize only the settings accepted by the strict C04 adapter."""
        group = self.groups[owner]
        local = self.model_copy(
            update={
                "feed": self.feed_at(group[0]),
                "subscriptions": tuple(self.subscriptions[i] for i in group),
            }
        )
        return local.model_dump_json(
            include={"feed", "market", "encoding", "frame_limit", "ack_ms", "subscriptions"}
        )


class Plan(Record):
    specification: Trades | Depth | DepthPair
    inputs: Inputs
    nodes: dict[str, Node]
    wiring: tuple[Wire, ...]
    dispatch: str
    entry: Literal[
        "live_trades::run with diagnostics", "live_depth::observe", "live_depth::run"
    ] = "live_trades::run with diagnostics"
    status: Literal["experimental", "incompatible"]
    rejected: tuple[str, ...]
    execution: Literal[
        "one Tokio connection owner, inline borrowed frames, generation 0",
        "one loopback Tokio connection owner, inline borrowed frames, generation 0",
        "one loopback Tokio owner, inline callback, generation 1",
        "one loopback Tokio owner, dedicated diagnostic writer, generation 1",
        "two loopback Tokio owners, inline callbacks, generation 1",
        "two loopback Tokio connection owners, inline borrowed frames, generation 0",
        "three loopback Tokio connection owners, inline borrowed frames, generation 0",
    ] = "one Tokio connection owner, inline borrowed frames, generation 0"
    consumer: Literal[
        "FnMut(u64, usize, &Output<Price, Native<Size>, Details>) -> bool", "FnMut(Event) -> bool"
    ] = "FnMut(u64, usize, &Output<Price, Native<Size>, Details>) -> bool"
    admission: Literal[
        "accepted only, drop early rows, retire on refusal", "D08 current, invalidate on exit"
    ] = "accepted only, drop early rows, retire on refusal"
    native_support: Literal["unverified"] = "unverified"
    composition: Literal["unverified"] = "unverified"

    # Frozen records still contain writable Registry configuration and evidence
    # maps. Bind the entire resolution, including verdicts, before exposing it.
    _resolved_digest: str = ""

    def model_post_init(self, context: object) -> None:
        self._resolved_digest = digest(self.model_dump(mode="json"))

    def _checked(self) -> dict[str, object]:
        data = self.model_dump(mode="json")
        if digest(data) != self._resolved_digest:
            raise ValueError("Resolved plan modified after discovery")
        return data

    @property
    def identity(self) -> str:
        """Plan identity survives evidence updates for the same exact selection."""
        resolved = self._checked()
        for key in ("nodes", "status", "rejected"):
            del resolved[key]
        resolved["bindings"] = {role: node.identity for role, node in self.nodes.items()}
        return digest(resolved)

    @property
    def execution_summary(self) -> str:
        """Expand the serialized startup description with the selected reconnect contract."""
        self._checked()
        spec = self.specification
        if isinstance(spec, DepthPair) and spec.reconnect == "native-v2":
            return (
                f"{self.execution} at startup, ordinary can retry once into generation 2, "
                f"RPI stays in generation 1, {spec.ordinary.frame_limit} publications per owner "
                "across attempts"
            )
        return self.execution

    @property
    def compatibility(self) -> Compatibility:
        self._checked()
        provenance = self.inputs.provenance
        for role, node in self.nodes.items():
            if node.candidate.provenance != provenance:
                raise ValueError(f"{role}: provider provenance differs from plan inputs")
        return _compatibility(self.specification, self.nodes, self.wiring)

    def snapshot(self) -> str:
        return canonical(self._checked())


def _select(
    bindings: Inventory, spec: Trades, owner: int, group: tuple[int, ...]
) -> dict[str, Binding]:
    rows = list(bindings)

    def one(contract: str, config: Values | None = None) -> Binding:
        matches = [
            b
            for b in rows
            if b.declaration.contract == contract
            and (config is None or canonical(b.configuration) == canonical(config))
        ]
        if len(matches) != 1:
            raise ValueError(f"{contract} requires one exact binding, found {len(matches)}")
        return matches[0]

    selected: dict[str, Binding] = {}

    def provider(role: str, contract: str, config: Values | None) -> Binding:
        selected[role] = one(contract, config)
        return selected[role]

    _trade_providers(spec, owner, group, provider)
    return {role: bindings.validate(binding) for role, binding in sorted(selected.items())}


def _trade_providers(
    spec: Trades,
    owner: int,
    group: tuple[int, ...],
    provider: Callable[[str, str, Values | None], Binding],
) -> None:
    def connection(name: str, contract: str) -> Binding:
        return provider(spec.connection_role(owner, name), contract, None)

    def check(role: str, field: str, actual: object, expected: object) -> None:
        if canonical(actual) != canonical(expected):
            raise ValueError(f"connection {owner} {role}: mismatched {field}")

    socket = connection("socket", "websocket.transport")
    role = spec.connection_role(owner, "socket")
    _default_transport(socket, f"{role}: conflicting capabilities")
    limit = socket.capabilities.get("single_frame_payload_limit")
    if type(limit) is not int or limit < spec.frame_bytes:
        raise ValueError(f"socket frame requirement {spec.frame_bytes} exceeds {limit}")
    requests = connection("requests", "subscription.requests")
    config = requests.configuration
    ack = connection("ack", "subscription.acknowledgments")
    heart = connection("heartbeat", "heartbeat")
    fused = connection("projection", "trades.fused")
    check("requests", "fixed_count", requests.capabilities.get("fixed_count"), len(group))
    check(
        "requests",
        "ack_timeout",
        config.get("ack_timeout"),
        {"secs": spec.ack_ms // 1000, "nanos": (spec.ack_ms % 1000) * 1000000},
    )
    check("ack", "configuration", ack.configuration, config)
    check("ack", "absolute_deadlines", ack.capabilities.get("absolute_deadlines"), True)
    endpoint = config.get("endpoint")
    if not isinstance(endpoint, str) or not endpoint:
        raise ValueError(f"connection {owner} requests: missing endpoint")
    check("heartbeat", "endpoint", heart.configuration.get("endpoint"), endpoint)
    if "application_interval_and_timeout" not in heart.configuration:
        raise ValueError(f"connection {owner} heartbeat: missing application_interval_and_timeout")
    check(
        "heartbeat",
        "application_probes",
        heart.capabilities.get("application_probes"),
        heart.configuration["application_interval_and_timeout"] is not None,
    )
    for capability in ("atomic_frame", "borrowed"):
        check("projection", capability, fused.capabilities.get(capability), True)
    if spec.encoding == "sbe":
        classifier = connection("classifier", "subscription.classify")
        check("classifier", "request group", classifier.configuration, config)
        check("classifier", "template", classifier.capabilities.get("template"), True)
    check(
        "projection",
        "decoder",
        fused.configuration.get("decoder"),
        "text" if spec.encoding == "json" else "binary_selected",
    )
    check(
        "projection",
        "request group",
        fused.configuration.get("selections"),
        config.get("selections"),
    )
    items = TypeAdapter(list[Values])
    selections = items.validate_python(config.get("selections"))
    instruments = items.validate_python(fused.configuration.get("instruments"))
    check("requests", "selection count", len(selections), len(group))
    check("projection", "instrument count", len(instruments), len(group))
    for i, selection, instrument in zip(group, selections, instruments, strict=True):
        sub = spec.subscriptions[i]
        requested_feed = spec.feed_at(i)
        check(f"{i}.feed", "symbol", selection.get("symbol"), sub.symbol)
        check(
            f"{i}.feed",
            "product",
            selection.get("product"),
            "usdc-futures" if requested_feed == "bitget-usdc" else None,
        )
        check(f"{i}.projection", "revision", instrument.get("revision"), sub.revision)
        check(f"{i}.projection", "native", instrument.get("native"), sub.native)
        feed = provider(
            f"{i}.feed",
            "exchanges.websocket",
            TypeAdapter(Values).validate_python(selection.get("feed")),
        )
        data = TypeAdapter(Values).validate_python(feed.configuration.get("data"))
        check(f"{i}.feed", "format", data.get("format"), spec.encoding)
        check(f"{i}.feed", "market", feed.configuration.get("market"), spec.market)
        exchange = requested_feed.split("-")[0]
        check(
            f"{i}.feed",
            "exchange",
            feed.configuration.get("exchange"),
            "gateio" if exchange == "gate" else exchange,
        )
        name = {
            "binance-trade": "trade",
            "binance-aggregate": "aggTrade",
            "okx": "trades",
            "gate": "trades",
            "okx-all": "trades-all",
        }.get(requested_feed, "publicTrade")
        check(f"{i}.feed", "name", feed.configuration.get("name"), name)
        check(f"{i}.feed", "control", feed.capabilities.get("control"), {"format": "json"})
        for field, scale, signed in [
            ("price", sub.price_scale, False),
            ("quantity", sub.quantity_scale, sub.signed_size),
        ]:
            settings: Values = {"domain": "signed" if signed else "non_negative"}
            if scale is not None:
                settings["scale"] = scale
            role = f"{i}.{field}"
            numeric = provider(role, "numerical.decode", settings)
            projection = numeric.declaration.model_dump(
                include={
                    "implementation",
                    "version",
                    "contract",
                    "revision",
                    "requirements",
                    "representation",
                    "constraints",
                }
            )
            projection.update(
                configuration=numeric.configuration, capabilities=numeric.capabilities
            )
            check(role, "projection", instrument.get(field), projection)
            check(role, "negative_inputs", numeric.capabilities.get("negative_inputs"), signed)


def _wires(spec: Trades, owner: int, group: tuple[int, ...]) -> Iterable[Wire]:
    def role(name: str) -> str:
        return spec.connection_role(owner, name)

    index = "index"
    if spec.allocation != "one_connection":
        index = ", ".join(f"local {i} to logical {logical}" for i, logical in enumerate(group))
    links = [
        ("requests", "socket", "text subscribe"),
        ("heartbeat", "socket", "optional text probe"),
        (
            "socket",
            "projection",
            "text control or JSON trade + receipt ns"
            if spec.encoding == "json"
            else "text control + receipt ns",
        ),
        ("projection", "heartbeat", "JSON control or validated activity"),
        ("projection", "ack", "unconsumed JSON control"),
        ("ack", "consumer", "subscription accepted"),
        ("projection", "consumer", f"generation, {index}, borrowed atomic Output"),
    ]
    if spec.encoding == "sbe":
        links.extend(
            [
                ("socket", "classifier", "binary frame + receipt ns"),
                ("classifier", "projection", "index, borrowed group and root fields"),
            ]
        )
    for provider, consumer, value in links:
        yield Wire(
            provider=role(provider),
            consumer=role(consumer) if consumer != "consumer" else consumer,
            value=value,
        )
    for i in group:
        yield Wire(
            provider=f"{i}.feed",
            consumer=role("requests"),
            value="experimental endpoint and schema",
        )
        yield Wire(provider=f"{i}.feed", consumer=role("projection"), value="route and template")
        yield Wire(provider=f"{i}.price", consumer=role("projection"), value="nonnegative price")
        yield Wire(provider=f"{i}.quantity", consumer=role("projection"), value="wire quantity")


def _inspect(spec: Trades) -> tuple[Inputs, dict[str, Binding]]:
    groups = spec.groups
    before = current()
    bindings: dict[str, Binding] = {}
    for owner, group in enumerate(groups):
        feed = spec.feed_at(group[0])
        try:
            inventory = Inventory(trades=spec.export(owner))
            bindings.update(_select(inventory, spec, owner, group))
        except subprocess.CalledProcessError as e:
            if e.stderr.strip().startswith("Error:"):
                raise ValueError(
                    f"incompatible C04 settings for {feed} connection {owner}: {e.stderr.strip()}"
                ) from e
            raise
        except ValueError as e:
            raise ValueError(f"{feed} connection {owner}: {e}") from e
        if current() != before:
            raise ValueError(
                f"C04 source or build inputs changed during discovery of connection {owner}"
            )
    return before, bindings


async def _findings(
    candidate: Candidate, db: Connection | None, cases: tuple[Scope, ...]
) -> dict[str, Finding]:
    d = candidate.binding.declaration

    def all_requirements(finding: Finding) -> dict[str, Finding]:
        return dict.fromkeys(d.requirements, finding)

    if (
        d.contract == "heartbeat"
        and candidate.binding.capabilities.get("application_probes") is False
    ):
        return all_requirements(
            Finding(
                status="declared",
                reason="application probes disabled, relying on transport controls",
            )
        )
    if db is None:
        return all_requirements(
            Finding(status="declared", reason="Registry evidence not requested")
        )
    rows = await discover(
        db,
        Query(
            implementation=d.implementation,
            contract=d.contract,
            parameters=candidate.binding.configuration,
        ),
    )
    matches = [r for r in rows if r.identity == candidate.identity]
    if matches and (
        len(matches) != 1 or canonical(matches[0].model_dump()) != canonical(candidate.model_dump())
    ):
        return all_requirements(
            Finding(status="incompatible", reason="conflicting Registry declaration")
        )
    unresolved = None
    try:
        result = (
            await assess(db, candidate.identity, cases)
            if matches
            else await adverse(db, candidate, cases)
        )
    except AmbiguousBinding as exc:
        # Ambiguity prevents promotion. An exact failure still vetoes this build.
        unresolved = str(exc)
        result = await adverse(db, candidate, cases)
    findings: dict[str, Finding] = {}
    for key in d.requirements:
        required = tuple(c for c in cases if c.requirement == key)
        ids = {c.digest() for c in required}
        refs = {k: v for k, v in result.references.items() if v[0] in ids}
        if result.malformed:
            status = "incompatible"
            reason = "invalid Registry evidence scopes " + ", ".join(map(str, result.malformed))
            if any(outcome == Outcome.FAILED for _, outcome in refs.values()):
                reason += " (failed current case)"
        elif key in result.verified:
            status, reason = "verified", "all required current cases passed"
        elif any(outcome == Outcome.FAILED for _, outcome in refs.values()):
            status, reason = "incompatible", "failed current case"
        elif unresolved:
            status, reason = "unresolved", unresolved
        elif not matches:
            status = "unresolved"
            reason = "stale Registry binding" if rows else "missing Registry binding"
        elif any(outcome != Outcome.PASSED for _, outcome in refs.values()):
            status, reason = "unresolved", "adverse or incomplete current result"
        elif not required:
            status, reason = "declared", "no current scoped verification suite supplied"
        else:
            status, reason = "unresolved", "missing or stale required passes"
        findings[key] = Finding(status=status, reason=reason, cases=required, evidence=refs)
    return findings


def _default_transport(binding: Binding, context: str) -> None:
    # Both generated paths construct their native transports with defaults.
    defaults = binding.declaration.defaults
    config = binding.configuration
    for field in sorted(defaults.keys() | config.keys()):
        if (
            field not in config
            or field not in defaults
            or canonical(config[field]) != canonical(defaults[field])
        ):
            raise ValueError(f"{context}: mismatched default {field}")
    if binding.declaration.contract == "websocket.transport":
        frame = config.get("max_frame_bytes")
        message = config.get("max_message_bytes")
        limit = binding.capabilities.get("single_frame_payload_limit")
        if (
            type(frame) is not int
            or type(message) is not int
            or type(limit) is not int
            or limit <= 0
            or limit != min(frame, message)
        ):
            raise ValueError(f"{context}: mismatched single_frame_payload_limit")


def _depth_uses(
    member: Depth,
    session: str,
    sink: str,
    binding: Binding,
    feed: Binding,
    *,
    reconnect: bool = False,
) -> dict[DepthUse, DepthCondition]:
    book = member.storage != "none"
    uses: dict[DepthUse, DepthCondition] = (
        {"best": "committed_book"} if book else {"observation": "borrowed_observation"}
    )
    if member.changes:
        uses["effective_changes"] = "incremental_update"
    if member.analytics != "none":
        uses[member.analytics] = "versioned_totals_with_coverage"

    def check(field: str, actual: object, expected: object) -> None:
        if canonical(actual) != canonical(expected):
            raise ValueError(f"{session} -> {sink} ({', '.join(uses)}): mismatched {field}")

    config = binding.configuration
    check("catalog", config.get("catalog"), feed.configuration)
    check("feed.name", feed.configuration.get("name"), member.feed)
    check("feed.market", feed.configuration.get("market"), member.market)
    check("feed.depth", feed.configuration.get("depth"), member.depth)
    check("feed.interval_ms", feed.configuration.get("interval_ms"), member.interval_ms)
    check(
        "feed.exchange",
        feed.configuration.get("exchange"),
        {"gate": "gateio", "bitget-usdc": "bitget"}.get(member.venue, member.venue),
    )
    data = feed.configuration.get("data")
    check("feed.encoding", data.get("format") if isinstance(data, dict) else None, member.encoding)
    if member.venue == "bitget-usdc":
        check("product", config.get("product"), "usdc-futures")
    check("representation", binding.declaration.representation, "exact_i64")
    check("constructor", binding.declaration.constructor, "run" if book else "observe")
    check("session revision", binding.declaration.revision, "2" if reconnect else "1")
    check("session version", binding.declaration.version, "2" if reconnect else "1")
    if reconnect:
        if "bounded native reconnect v2" not in binding.declaration.constraints:
            raise ValueError(f"{session}: missing v2 reconnect constraint")
        check("v2_publication_cap", config.get("v2_publication_cap"), member.frame_limit)
        check("reconnects", config.get("reconnects"), int(member.feed == "books"))
        check("backoff_ms", config.get("backoff_ms"), 1)
        check(
            "retryable_causes",
            config.get("retryable_causes"),
            [
                "Transport",
                "Heartbeat",
                "Integrity::Gap",
                "Integrity::Reset",
                "Integrity::MissingImage",
                "Integrity::Checksum",
            ],
        )
    elif book and "one loopback generation" not in binding.declaration.constraints:
        raise ValueError(f"{session} -> {sink}: expected one loopback generation")
    # Compare every native input also used by generation. Operational and
    # Builder-only fields are omitted by the D13 inventory adapter.
    for field, expected in member.model_dump(
        mode="json", exclude={"require_verified", "frame_limit", "limits", "placement"}
    ).items():
        if field not in config:
            raise ValueError(f"{session} -> {sink}: missing {field}")
        check(field, config[field], expected)
    for field, expected in (
        ("reconstruction", book),
        ("analytics", member.analytics),
        ("snapshot", member.snapshot is not None),
        ("text_controls", True),
    ):
        check(f"capabilities.{field}", binding.capabilities.get(field), expected)
    # The D13 callback consumes the selected native continuity policy. Match
    # its route here, including the two Bybit reconstruction authorities.
    if not book:
        policy = "Observation"
    elif member.venue == "bybit":
        policy = "BybitFull" if member.feed == "orderbook.full" else "BybitCross"
    elif member.venue == "binance":
        policy = "SpotRange" if member.market == "spot" else "FuturesRange"
    elif member.venue == "gate":
        policy = {"order_book": "GateImage", "order_book_update": "GateRange"}.get(
            member.feed, "GateObu"
        )
    elif member.venue == "okx":
        policy = "OkxChain"
    else:
        policy = "BitgetChain"
    check(f"policy (expected {policy})", config.get("policy"), policy)
    if member.snapshot is not None:
        weight = config.get("request_weight")
        if type(weight) is not int or not 0 < weight <= member.weight:
            raise ValueError(f"{session} -> {sink}: invalid request_weight for snapshot")
    return uses


def mixed_endpoints(nodes: dict[str, Node]) -> tuple[str, str]:
    """Recover the prepared endpoint witness for the two mixed OKX owners."""
    first = nodes["0.requests"].candidate.binding.configuration.get("endpoint")
    second = nodes["1.requests"].candidate.binding.configuration.get("endpoint")
    if not isinstance(first, str) or not isinstance(second, str) or not first or not second:
        raise ValueError("Missing native subscription endpoint")
    if first == second:
        raise ValueError("OKX trades and trades-all require distinct native endpoints")
    return first, second


def _compatibility(
    spec: Trades | Depth | DepthPair, nodes: dict[str, Node], wiring: tuple[Wire, ...]
) -> Compatibility:
    occurrences: dict[str, Occurrence] = {}
    edges: list[Edge] = []
    contributions: list[Contribution] = []

    def bind(owner: int, role: str, contract: str) -> Binding:
        node = nodes.get(role)
        if node is None or node.candidate.binding.declaration.contract != contract:
            raise ValueError(f"{role}: expected {contract}")
        occurrences[role] = Occurrence(owner=owner, node=node)
        return node.candidate.binding

    if isinstance(spec, Trades):
        occurrences["consumer"] = Occurrence(owner=None, node=None)
        for owner, group in enumerate(spec.groups):
            socket = spec.connection_role(owner, "socket")

            def provider(
                role: str, contract: str, config: Values | None, owner: int = owner
            ) -> Binding:
                binding = bind(owner, role, contract)
                if config is not None and canonical(binding.configuration) != canonical(config):
                    raise ValueError(f"connection {owner} {role}: mismatched configuration")
                return binding

            _trade_providers(spec, owner, group, provider)
            contributions.append(Contribution(role=socket, sockets=1))
            requests = spec.connection_role(owner, "requests")
            ack = spec.connection_role(owner, "ack")
            heartbeat = spec.connection_role(owner, "heartbeat")
            projection = spec.connection_role(owner, "projection")
            edges.extend(
                (
                    Edge(owner=owner, provider=requests, consumer=socket, kind="control"),
                    Edge(owner=owner, provider=heartbeat, consumer=socket, kind="control"),
                    Edge(owner=owner, provider=socket, consumer=projection, kind="control"),
                    Edge(owner=owner, provider=projection, consumer=heartbeat, kind="control"),
                    Edge(owner=owner, provider=projection, consumer=ack, kind="control"),
                    Edge(owner=owner, provider=ack, consumer="consumer", kind="lifecycle"),
                    Edge(
                        owner=owner,
                        provider=projection,
                        consumer="consumer",
                        kind="data",
                        logical=group,
                    ),
                )
            )
            data = socket
            if spec.encoding == "sbe":
                data = spec.connection_role(owner, "classifier")
                edges.append(Edge(owner=owner, provider=socket, consumer=data, kind="data"))
            edges.append(Edge(owner=owner, provider=data, consumer=projection, kind="data"))
            for logical in group:
                feed = f"{logical}.feed"
                edges.append(
                    Edge(owner=owner, provider=feed, consumer=requests, kind="configuration")
                )
                for field in ("feed", "price", "quantity"):
                    role = f"{logical}.{field}"
                    edges.append(
                        Edge(owner=owner, provider=role, consumer=projection, kind="configuration")
                    )
        if spec.second_feed is not None:
            mixed_endpoints(nodes)
    else:
        for stream, member in enumerate(spec.members):
            prefix = f"{stream}." if isinstance(spec, DepthPair) else ""
            socket, session, sink = (prefix + field for field in ("socket", "session", "consumer"))
            feed = f"{stream}.feed"
            occurrences[sink] = Occurrence(owner=stream, node=None)
            catalog = bind(stream, feed, "exchanges.websocket")
            _default_transport(
                bind(stream, socket, "websocket.transport"), f"{socket} -> {session}"
            )
            if catalog.capabilities.get("control") != {"format": "json"}:
                raise ValueError(f"{feed} -> {session}: mismatched control")
            uses = _depth_uses(
                member,
                session,
                sink,
                bind(stream, session, "depth.session"),
                catalog,
                reconnect=isinstance(spec, DepthPair) and spec.reconnect is not None,
            )
            contributions.append(Contribution(role=socket, sockets=1))
            if member.capacity is not None:
                contributions.append(Contribution(role=session, book_slots=2 * member.capacity))
            edges.extend(
                (
                    Edge(owner=stream, provider=feed, consumer=session, kind="configuration"),
                    Edge(owner=stream, provider=socket, consumer=session, kind="control"),
                    Edge(owner=stream, provider=socket, consumer=session, kind="data"),
                    Edge(owner=stream, provider=session, consumer=sink, kind="data", uses=uses),
                    Edge(
                        owner=stream,
                        provider=session,
                        consumer=sink,
                        kind="lifecycle",
                        uses=dict.fromkeys(uses, "revocation"),
                    ),
                )
            )
            if member.snapshot:
                _default_transport(
                    bind(stream, "snapshot", "http.transport"), f"snapshot -> {session}"
                )
                edges.append(Edge(owner=stream, provider="snapshot", consumer=session, kind="data"))
    if nodes.keys() != {role for role, occurrence in occurrences.items() if occurrence.node}:
        raise ValueError("Unexpected provider in composition")
    # Canonical JSON sorts node keys. Recover native discovery order from
    # the composition, never the incoming mapping. C04 sorts each export,
    # D13 binds feed, socket, session and optional snapshot in that order.
    roles = [role for role, occurrence in occurrences.items() if occurrence.node]
    if isinstance(spec, Trades):
        roles.sort(key=lambda role: (occurrences[role].owner, role))
    ordered = {role: occurrences[role] for role in roles}
    ordered.update(occurrences)
    return assess_graph(
        ordered,
        edges,
        wiring,
        contributions,
        spec.limits,
        spec.require_verified,
        queued=not isinstance(spec, Depth) or spec.placement == "writer",
    )


async def resolve(
    spec: Trades | Depth | DepthPair,
    *,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
    imported: str | None = None,
) -> Plan:
    """Reconstruct every binding and scope. Only explicitly verified facts can meet proof requirements."""
    if catalog is not None and type(catalog) is not CatalogVerification:
        raise ValueError("Expected the independent B03.1 verification suite")
    if isinstance(spec, (Depth, DepthPair)):
        spec = (
            DepthPair.model_validate(spec, strict=True)
            if isinstance(spec, DepthPair)
            else Depth.model_validate(spec, strict=True)
        )
        inputs, bindings = await run_owned(inspect_depth, spec)
    else:
        spec = Trades.model_validate(spec, strict=True)
        inputs, bindings = await run_owned(_inspect, spec)
    nodes: dict[str, Node] = {}
    cache: dict[str, Node] = {}
    for role, binding in bindings.items():
        candidate = Candidate(binding=binding, provenance=inputs.provenance)
        if candidate.identity not in cache:
            cases = ()
            if catalog and binding.declaration.contract == "exchanges.websocket":
                cases = await run_owned(catalog.required, candidate)
            findings = await _findings(candidate, db, cases)
            cache[candidate.identity] = Node(
                candidate=candidate,
                identity=candidate.identity,
                revision=candidate.revision,
                requirements=findings,
            )
        node = nodes[role] = cache[candidate.identity]
        # Capabilities are claims about a binding and excluded from its identity.
        if canonical(node.candidate.binding.capabilities) != canonical(binding.capabilities):
            raise ValueError(f"{role}: conflicting capabilities for the same binding")
    plan = _assemble(spec, inputs, nodes)
    if db is not None or catalog is not None:
        # Discovery already brackets the native exports. Evidence reads can
        # suspend after that check while the selected source graph changes.
        if isinstance(spec, Trades):
            latest = await run_owned(current)
        else:
            member = spec.members[0]
            latest = await run_owned(current, member.features, analytics=member.analytics != "none")
        if inputs != latest:
            raise ValueError("Source or build inputs changed during evidence assessment")
    if imported is not None and imported != plan.snapshot():
        raise ValueError("Imported plan differs from fresh declarations, settings or evidence")
    return plan


def _assemble(spec: Trades | Depth | DepthPair, inputs: Inputs, nodes: dict[str, Node]) -> Plan:
    """Derive wiring, dispatch and decisions from an exact selection."""
    if isinstance(spec, (Depth, DepthPair)):
        paired = isinstance(spec, DepthPair)
        members = spec.members
        first = members[0]
        links: list[Wire] = []
        for stream, member in enumerate(members):
            prefix = f"{stream}." if paired else ""
            session = prefix + "session"
            links.extend(
                [
                    Wire(
                        provider=f"{stream}.feed",
                        consumer=session,
                        value="catalog-bound route and schema",
                    ),
                    Wire(
                        provider=prefix + "socket",
                        consumer=session,
                        value="text controls, data and receipt ns",
                    ),
                    Wire(
                        provider=session,
                        consumer=prefix + "consumer",
                        value="borrowed observation"
                        if member.storage == "none"
                        else "committed view and synchronous revocation",
                    ),
                ]
            )
            if member.snapshot:
                links.append(
                    Wire(provider="snapshot", consumer=session, value="bounded D09 recovery")
                )
        wiring = tuple(links)
        rejected = _compatibility(spec, nodes, wiring).rejected
        dispatch = f"{first.venue} {first.storage} {first.analytics}"
        if isinstance(spec, DepthPair):
            if spec.rpi_store is None:
                dispatch += " ordinary and RPI"
            else:
                stores = " and ".join(
                    f"{m.feed} {m.storage} {m.capacity}" + (f" grid {m.grid}" if m.grid else "")
                    for m in spec.members
                )
                dispatch = f"{first.venue} {stores} {first.analytics}"
        plan = Plan(
            specification=spec,
            inputs=inputs,
            nodes=nodes,
            wiring=wiring,
            dispatch=dispatch,
            entry="live_depth::observe" if first.storage == "none" else "live_depth::run",
            execution="two loopback Tokio owners, inline callbacks, generation 1"
            if paired
            else "one loopback Tokio owner, dedicated diagnostic writer, generation 1"
            if first.placement == "writer"
            else "one loopback Tokio owner, inline callback, generation 1",
            consumer="FnMut(Event) -> bool",
            admission="D08 current, invalidate on exit",
            status="incompatible" if rejected else "experimental",
            rejected=rejected,
        )
    else:
        dispatch = "dedicated" if len(spec.subscriptions) == 1 else "two indexed subscriptions"
        if spec.allocation == "dedicated":
            dispatch = "two dedicated subscriptions"
        elif spec.allocation == "shared_trio":
            dispatch = "three indexed subscriptions"
        elif spec.allocation == "dedicated_trio":
            dispatch = "three dedicated subscriptions"
        elif isinstance(spec.allocation, Hybrid):
            dispatch = "two indexed subscriptions and one dedicated subscription"
        wiring = tuple(
            wire for owner, group in enumerate(spec.groups) for wire in _wires(spec, owner, group)
        )
        rejected = _compatibility(spec, nodes, wiring).rejected
        plan = Plan(
            specification=spec,
            inputs=inputs,
            nodes=nodes,
            wiring=wiring,
            execution=(
                "three loopback Tokio connection owners, inline borrowed frames, generation 0"
                if len(spec.groups) == 3
                else "two loopback Tokio connection owners, inline borrowed frames, generation 0"
                if len(spec.groups) == 2
                else "one loopback Tokio connection owner, inline borrowed frames, generation 0"
                if spec.allocation == "shared_trio"
                else "one Tokio connection owner, inline borrowed frames, generation 0"
            ),
            dispatch=f"static venue and decoder types, {dispatch}",
            status="incompatible" if rejected else "experimental",
            rejected=rejected,
        )
    return plan


def inspect_snapshot(snapshot: str) -> tuple[Plan, Compatibility]:
    """Check internal consistency only. Never discover providers or consult evidence stores."""
    plan = Plan.model_validate_json(snapshot, strict=True)
    if plan.snapshot() != snapshot:
        raise ValueError("Expected the canonical Plan snapshot")
    report = plan.compatibility
    expected = _assemble(plan.specification, plan.inputs, plan.nodes)
    if expected.snapshot() != snapshot:
        raise ValueError("Stored resolution differs from the selected graph")
    return plan, report


def export_snapshot(plan: Plan, destination: Path) -> None:
    """Save a resolved or refused plan at an explicit trusted, unused destination."""
    snapshot = plan.snapshot()
    inspect_snapshot(snapshot)
    with destination.open("x", encoding="utf-8") as output:
        output.write(snapshot)
