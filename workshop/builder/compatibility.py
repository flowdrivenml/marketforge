"""Occurrence and resource checks for explicitly selected diagnostic compositions."""

from typing import Literal
from uuid import UUID

from pydantic import ConfigDict, Field, StrictInt

from workshop.conformance.evidence import Outcome, Scope
from workshop.registry.catalog import Candidate, Record


class Limits(Record):
    model_config = ConfigDict(revalidate_instances="always")

    sockets: StrictInt | None = Field(default=None, ge=0)
    book_slots: StrictInt | None = Field(default=None, ge=0)

    def unconstrained(self) -> bool:
        return self.sockets is None and self.book_slots is None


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


class Occurrence(Record):
    owner: int | None
    node: Node | None  # Callback sinks have no registry binding.


class Edge(Record):
    provider: str
    consumer: str
    kind: Literal["data", "control", "lifecycle", "configuration"]
    owner: int
    # Position in this tuple is the local index of a logical subscription.
    logical: tuple[int, ...] = ()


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
    limits: Limits
    require_verified: tuple[str, ...]
    rejected: tuple[str, ...]


def assess_graph(
    occurrences: dict[str, Occurrence],
    edges: list[Edge],
    wiring: tuple[Wire, ...],
    contributions: list[Contribution],
    limits: Limits,
    require_verified: tuple[str, ...],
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
    for role, occurrence in occurrences.items():
        node = occurrence.node
        if node is None:
            continue
        for requirement, finding in node.requirements.items():
            seen.add(requirement)
            if finding.status == "incompatible" or (
                requirement in required and finding.status != "verified"
            ):
                rejected.append(f"{role} {requirement}: {finding.reason}")
    rejected.extend(f"{k}: no selected provider" for k in sorted(required - seen))
    sockets = sum(c.sockets for c in contributions)
    slots = sum(c.book_slots for c in contributions)
    for name, total, limit in (
        ("sockets", sockets, limits.sockets),
        ("book_slots", slots, limits.book_slots),
    ):
        if limit is not None and total > limit:
            rejected.append(f"aggregate {name}: {total} exceeds {limit}")
    return Compatibility(
        occurrences=occurrences,
        edges=tuple(edges),
        contributions=tuple(contributions),
        sockets=sockets,
        book_slots=slots,
        limits=limits,
        require_verified=require_verified,
        rejected=tuple(rejected),
    )
