"""Occurrence and resource checks for explicitly selected diagnostic compositions."""

from typing import Literal
from uuid import UUID

from pydantic import ConfigDict, Field, StrictInt

from workshop.conformance.evidence import Outcome, Scope, canonical
from workshop.registry.catalog import Candidate, Record
from workshop.registry.evidence import validate_cases


class Limits(Record):
    model_config = ConfigDict(revalidate_instances="always")

    sockets: StrictInt | None = Field(default=None, ge=0)
    book_slots: StrictInt | None = Field(default=None, ge=0)
    writer_threads: StrictInt | None = Field(default=None, ge=0, exclude_if=lambda v: v is None)
    queue_lines: StrictInt | None = Field(default=None, ge=0, exclude_if=lambda v: v is None)

    def unconstrained(self) -> bool:
        return all(
            value is None
            for value in (self.sockets, self.book_slots, self.writer_threads, self.queue_lines)
        )

    def output_rejections(self, threads: int, lines: int) -> tuple[str, ...]:
        return tuple(
            f"aggregate {name}: {total} exceeds {limit}"
            for name, total, limit in (
                ("writer_threads", threads, self.writer_threads),
                ("queue_lines", lines, self.queue_lines),
            )
            if limit is not None and total > limit
        )


def output_cost(*, queued: bool) -> tuple[int, int]:
    """Diagnostics::start reserves one thread and four entries per executable."""
    return (1, 4) if queued else (0, 0)


class Finding(Record):
    status: Literal["declared", "verified", "unresolved", "incompatible"]
    reason: str
    cases: tuple[Scope, ...] = ()
    evidence: dict[UUID, tuple[str, Outcome]] = {}

    def check_verified(self, candidate: Candidate, requirement: str) -> None:
        validate_cases(candidate, self.cases)
        expected = {case.digest() for case in self.cases}
        if (
            any(case.requirement != requirement for case in self.cases)
            or any(outcome != Outcome.PASSED for _, outcome in self.evidence.values())
            or {digest for digest, _ in self.evidence.values()} != expected
        ):
            raise ValueError("Verified finding requires exact passing case coverage")


class Node(Record):
    candidate: Candidate
    revision: str
    identity: str
    requirements: dict[str, Finding]


class Wire(Record):
    provider: str
    consumer: str
    value: str


class Occurrence(Record):
    owner: int | None
    node: Node | None  # Callback sinks have no registry binding.


type DepthUse = Literal["observation", "best", "effective_changes", "direct", "prefix"]


type DepthCondition = Literal[
    "borrowed_observation",
    "committed_book",
    "incremental_update",
    "versioned_totals_with_coverage",
    "revocation",
]


class Edge(Record):
    provider: str
    consumer: str
    kind: Literal["data", "control", "lifecycle", "configuration"]
    owner: int
    # Position in this tuple is the local index of a logical subscription.
    logical: tuple[int, ...] = ()
    # Uses sharing this borrowed callback and its synchronous invalidation.
    uses: dict[DepthUse, DepthCondition] = Field(
        default_factory=dict[DepthUse, DepthCondition], exclude_if=lambda v: not v
    )


class Contribution(Record):
    role: str
    sockets: int = 0
    book_slots: int = 0


class Compatibility(Record):
    occurrences: dict[str, Occurrence]
    edges: tuple[Edge, ...]
    contributions: tuple[Contribution, ...]
    sockets: int
    book_slots: int
    writer_threads: int
    queue_lines: int
    limits: Limits
    require_verified: tuple[str, ...]
    rejected: tuple[str, ...]

    def table(self) -> str:
        """Render the checked evidence by occurrence, independently of admission policy."""
        rows = ["Role\tBinding\tRequirement\tMandatory\tEvidence\tReason"]
        for role, occurrence in sorted(self.occurrences.items()):
            node = occurrence.node
            if node is None:
                continue
            for key, finding in sorted(node.requirements.items()):
                mandatory = "yes" if key in self.require_verified else "no"
                rows.append(
                    f"{role}\t{node.identity[:12]}\t{key}\t{mandatory}\t{finding.status}\t{finding.reason}"
                )
        return "\n".join(rows)


def assess_graph(
    occurrences: dict[str, Occurrence],
    edges: list[Edge],
    wiring: tuple[Wire, ...],
    contributions: list[Contribution],
    limits: Limits,
    require_verified: tuple[str, ...],
    *,
    queued: bool,
) -> Compatibility:
    for edge in edges:
        source = occurrences[edge.provider]
        target = occurrences[edge.consumer]
        if source.owner != edge.owner or target.owner not in (edge.owner, None):
            raise ValueError(f"Cross-owner {edge.kind} edge {edge.provider} -> {edge.consumer}")
    # A single callback wire can carry both publication and revocation.
    expected = {(edge.provider, edge.consumer) for edge in edges}
    actual = {(wire.provider, wire.consumer) for wire in wiring}
    if expected != actual or len(wiring) != len(expected):
        raise ValueError(
            f"Incorrect wiring: missing {sorted(expected - actual)}, unexpected {sorted(actual - expected)}"
        )

    rejected: list[str] = []
    required = set(require_verified)
    seen: set[str] = set()
    claims: dict[str, Node] = {}
    references: dict[UUID, tuple[str, Outcome]] = {}
    for role, occurrence in occurrences.items():
        node = occurrence.node
        if node is None:
            continue
        declared = set(node.candidate.binding.declaration.requirements)
        missing = sorted(declared - node.requirements.keys())
        extra = sorted(node.requirements.keys() - declared)
        if missing or extra:
            raise ValueError(f"{role}: missing findings {missing}, undeclared findings {extra}")
        if node.revision != node.candidate.revision or node.identity != node.candidate.identity:
            raise ValueError(f"{role}: provider revision or identity differs from candidate")
        for requirement in node.candidate.binding.declaration.requirements:
            finding = node.requirements[requirement]
            if finding.status == "verified":
                try:
                    finding.check_verified(node.candidate, requirement)
                except ValueError as exc:
                    raise ValueError(f"{role} {requirement}: {exc}") from exc
            for result, reference in finding.evidence.items():
                if references.setdefault(result, reference) != reference:
                    raise ValueError(f"{role} {requirement}: conflicting result {result}")
                if reference[1] == Outcome.FAILED and finding.status != "incompatible":
                    raise ValueError(f"{role} {requirement}: failed result requires refusal")
            seen.add(requirement)
            if finding.status == "incompatible" or (
                requirement in required and finding.status != "verified"
            ):
                rejected.append(f"{role} {requirement}: {finding.reason}")
        # A registered binding can serve multiple owners. Its immutable claims
        # and observed history must agree even after a plan was deserialized.
        previous = claims.setdefault(node.identity, node)
        if previous is not node and canonical(previous.model_dump(mode="json")) != canonical(
            node.model_dump(mode="json")
        ):
            raise ValueError(f"{role}: conflicting claims for the same binding")
    rejected.extend(f"{k}: no selected provider" for k in sorted(required - seen))
    sockets = sum(c.sockets for c in contributions)
    slots = sum(c.book_slots for c in contributions)
    for name, total, limit in (
        ("sockets", sockets, limits.sockets),
        ("book_slots", slots, limits.book_slots),
    ):
        if limit is not None and total > limit:
            rejected.append(f"aggregate {name}: {total} exceeds {limit}")
    threads, lines = output_cost(queued=queued)
    rejected.extend(limits.output_rejections(threads, lines))
    return Compatibility(
        occurrences=occurrences,
        edges=tuple(edges),
        contributions=tuple(contributions),
        sockets=sockets,
        book_slots=slots,
        limits=limits,
        writer_threads=threads,
        queue_lines=lines,
        require_verified=require_verified,
        rejected=tuple(rejected),
    )
