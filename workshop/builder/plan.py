"""Resolve a development plan for the handwritten static Live trade composition."""

import asyncio
import subprocess
from collections.abc import Iterable
from typing import Literal, Self
from uuid import UUID

from pydantic import ConfigDict, Field, StrictBool, StrictInt, TypeAdapter, model_validator

from workshop.builder.depth import Depth, DepthPair, inspect_depth
from workshop.builder.inputs import Inputs, current
from workshop.conformance.catalog import CatalogVerification
from workshop.conformance.evidence import Outcome, Scope, canonical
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


class Trades(_TradeInput):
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
    market: Literal["spot", "linear", "inverse"]
    encoding: Literal["json", "sbe"]
    subscriptions: tuple[Subscription, ...] = Field(min_length=1, max_length=3)
    allocation: Literal["one_connection", "dedicated"] | Hybrid = "one_connection"
    ack_ms: StrictInt = 10000
    frame_limit: StrictInt | None = None
    # Consumer constraints on the resolved providers.
    frame_bytes: StrictInt = Field(default=1, gt=0)
    require_verified: tuple[str, ...] = ()

    @model_validator(mode="after")
    def check_allocation(self) -> Self:
        count = len(self.subscriptions)
        if self.allocation == "one_connection":
            if count > 2:
                raise ValueError("One connection supports at most two subscriptions")
            return self

        hybrid = isinstance(self.allocation, Hybrid)
        if (
            self.feed != "bitget"
            or self.market != "spot"
            or count != (3 if hybrid else 2)
            or any(s.native != "base" for s in self.subscriptions)
        ):
            if hybrid:
                raise ValueError("Hybrid allocation requires three Bitget spot base subscriptions")
            raise ValueError("Dedicated allocation requires two Bitget spot base subscriptions")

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
        if self.allocation == "one_connection":
            return (indices,)
        if self.allocation == "dedicated":
            return ((0,), (1,))
        isolated = self.allocation.isolated
        return (tuple(i for i in indices if i != isolated), (isolated,))

    def connection_role(self, owner: int, role: str) -> str:
        return role if self.allocation == "one_connection" else f"{owner}.{role}"

    def export(self, owner: int) -> str:
        """Serialize only the settings accepted by the strict C04 adapter."""
        local = self.model_copy(
            update={"subscriptions": tuple(self.subscriptions[i] for i in self.groups[owner])}
        )
        return local.model_dump_json(
            include={"feed", "market", "encoding", "frame_limit", "ack_ms", "subscriptions"}
        )


class Finding(Record):
    status: Literal["declared", "verified", "unresolved", "incompatible"]
    reason: str
    cases: tuple[Scope, ...] = ()
    evidence: dict[UUID, tuple[str, Outcome]] = {}


class Node(Record):
    candidate: Candidate
    revision: str
    identity: str
    requirements: dict[str, Finding]


class Wire(Record):
    provider: str
    consumer: str
    value: str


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
        "one loopback Tokio owner, inline callback, generation 1",
        "two loopback Tokio owners, inline callbacks, generation 1",
        "two loopback Tokio connection owners, inline borrowed frames, generation 0",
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

    def snapshot(self) -> str:
        return canonical(self._checked())


def _select(
    bindings: Iterable[Binding], spec: Trades, owner: int, group: tuple[int, ...]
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

    socket = one("websocket.transport")
    requests = one("subscription.requests")
    acknowledgments = one("subscription.acknowledgments")
    heart = one("heartbeat")
    fused = one("trades.fused")
    selected = {
        "socket": socket,
        "requests": requests,
        "ack": acknowledgments,
        "heartbeat": heart,
        "projection": fused,
    }
    if spec.encoding == "sbe":
        classifier = one("subscription.classify")
        if canonical(classifier.configuration) != canonical(requests.configuration):
            raise ValueError("SBE classifier must use the active subscription plan")
        selected["classifier"] = classifier
    selected = {spec.connection_role(owner, role): binding for role, binding in selected.items()}
    limit = socket.capabilities.get("single_frame_payload_limit")
    if type(limit) is not int or limit < spec.frame_bytes:
        raise ValueError(f"socket frame requirement {spec.frame_bytes} exceeds {limit}")
    if (
        canonical(requests.configuration) != canonical(acknowledgments.configuration)
        or requests.capabilities.get("fixed_count") != len(group)
        or acknowledgments.capabilities.get("absolute_deadlines") is not True
        or heart.configuration["endpoint"] != requests.configuration["endpoint"]
        or fused.capabilities.get("atomic_frame") is not True
        or fused.capabilities.get("borrowed") is not True
        or fused.configuration["selections"] != requests.configuration["selections"]
    ):
        raise ValueError("incompatible subscription, heartbeat or fused projection binding")
    items = TypeAdapter(list[Values])
    selections = items.validate_python(fused.configuration["selections"])
    instruments = items.validate_python(fused.configuration["instruments"])
    for i, selection, instrument in zip(group, selections, instruments, strict=True):
        s = spec.subscriptions[i]
        if (
            selection["symbol"] != s.symbol
            or instrument["revision"] != s.revision
            or instrument["native"] != s.native
        ):
            raise ValueError(f"subscription {i} instrument mismatch")
        feed = one("exchanges.websocket", TypeAdapter(Values).validate_python(selection["feed"]))
        data = TypeAdapter(Values).validate_python(feed.configuration["data"])
        if (
            data["format"] != spec.encoding
            or feed.configuration["market"] != spec.market
            or feed.capabilities["control"] != {"format": "json"}
        ):
            raise ValueError(f"subscription {i} incompatible feed or controls")
        selected[f"{i}.feed"] = feed
        for field, scale, signed in [
            ("price", s.price_scale, False),
            ("quantity", s.quantity_scale, s.signed_size),
        ]:
            config: Values = {"domain": "signed" if signed else "non_negative"}
            if scale is not None:
                config["scale"] = scale
            numeric = one("numerical.decode", config)
            # Match the entire B07 projection used by Settings::new.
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
            if (
                canonical(projection) != canonical(instrument[field])
                or numeric.capabilities["negative_inputs"] is not signed
            ):
                raise ValueError(f"subscription {i} incompatible {field} decoder")
            selected[f"{i}.{field}"] = numeric
    return dict(sorted(selected.items()))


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
        try:
            inventory = Inventory(trades=spec.export(owner))
            bindings.update(_select(inventory, spec, owner, group))
        except subprocess.CalledProcessError as e:
            if e.stderr.strip().startswith("Error:"):
                raise ValueError(
                    f"incompatible C04 settings for {spec.feed} connection {owner}: {e.stderr.strip()}"
                ) from e
            raise
        except ValueError as e:
            raise ValueError(f"{spec.feed} connection {owner}: {e}") from e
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
        inputs, bindings = await asyncio.to_thread(inspect_depth, spec)
    else:
        spec = Trades.model_validate(spec, strict=True)
        inputs, bindings = await asyncio.to_thread(_inspect, spec)
    nodes: dict[str, Node] = {}
    cache: dict[str, Node] = {}
    rejected: list[str] = []
    required = set(spec.require_verified)
    seen: set[str] = set()
    for role, binding in bindings.items():
        candidate = Candidate(binding=binding, provenance=inputs.provenance)
        if candidate.identity not in cache:
            cases = ()
            if catalog and binding.declaration.contract == "exchanges.websocket":
                cases = await asyncio.to_thread(catalog.required, candidate)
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
        for requirement, finding in node.requirements.items():
            seen.add(requirement)
            if finding.status == "incompatible" or (
                requirement in required and finding.status != "verified"
            ):
                rejected.append(f"{role} {requirement}: {finding.reason}")
    rejected.extend(f"{k}: no selected provider" for k in sorted(required - seen))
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
        plan = Plan(
            specification=spec,
            inputs=inputs,
            nodes=nodes,
            wiring=tuple(links),
            dispatch=f"{first.venue} {first.storage} {first.analytics}"
            + (" ordinary and RPI" if paired else ""),
            entry="live_depth::observe" if first.storage == "none" else "live_depth::run",
            execution="two loopback Tokio owners, inline callbacks, generation 1"
            if paired
            else "one loopback Tokio owner, inline callback, generation 1",
            consumer="FnMut(Event) -> bool",
            admission="D08 current, invalidate on exit",
            status="incompatible" if rejected else "experimental",
            rejected=tuple(rejected),
        )
    else:
        dispatch = "dedicated" if len(spec.subscriptions) == 1 else "two indexed subscriptions"
        if spec.allocation == "dedicated":
            dispatch = "two dedicated subscriptions"
        elif isinstance(spec.allocation, Hybrid):
            dispatch = "two indexed subscriptions and one dedicated subscription"
        plan = Plan(
            specification=spec,
            inputs=inputs,
            nodes=nodes,
            wiring=tuple(
                wire
                for owner, group in enumerate(spec.groups)
                for wire in _wires(spec, owner, group)
            ),
            execution=(
                "two loopback Tokio connection owners, inline borrowed frames, generation 0"
                if spec.allocation != "one_connection"
                else "one Tokio connection owner, inline borrowed frames, generation 0"
            ),
            dispatch=f"static venue and decoder types, {dispatch}",
            status="incompatible" if rejected else "experimental",
            rejected=tuple(rejected),
        )
    if imported is not None and imported != plan.snapshot():
        raise ValueError("Imported plan differs from fresh declarations, settings or evidence")
    return plan
