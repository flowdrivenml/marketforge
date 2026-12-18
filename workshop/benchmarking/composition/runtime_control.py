"""One untimed O04 correctness check per prebuilt current-thread C04 invocation."""

import json
from dataclasses import dataclass
from itertools import product
from pathlib import Path
from typing import Literal
from uuid import UUID

from pydantic import ConfigDict, field_validator

from workshop.conformance import processes
from workshop.conformance.evidence import canonical
from workshop.conformance.sources import file_digest
from workshop.registry.catalog import Record

PROTOCOL = "c04-bitget-spot-json-v1"


class Candidate(Record):
    """Runtime initialization choices only. No topology or build configuration."""

    model_config = ConfigDict(strict=True, revalidate_instances="always")

    event_interval: Literal[1, 61]
    max_io_events_per_tick: Literal[1, 1024]
    nodelay: bool

    @field_validator("event_interval", "max_io_events_per_tick", mode="before")
    @classmethod
    def integer(cls, value: object) -> int:
        if type(value) is not int:
            raise ValueError("Expected integer scheduler settings.")
        return value


def candidates() -> tuple[Candidate, ...]:
    """The first arm is the explicit reference. No arm is executed here."""
    return tuple(
        Candidate(event_interval=interval, max_io_events_per_tick=budget, nodelay=nodelay)
        for interval, budget, nodelay in product((61, 1), (1024, 1), (True, False))
    )


@dataclass(frozen=True)
class Receipt:
    attempt: UUID
    executable_sha256: str
    candidate: Candidate
    report: str


def _unique(items: list[tuple[str, object]]) -> dict[str, object]:
    record = dict(items)
    if len(record) != len(items):
        raise ValueError("Duplicate field in runtime control report.")
    return record


def verify(report: str, candidate: Candidate) -> None:
    """Check exact order, timestamps, revisions, sides and integer units."""
    expected = {
        "protocol": PROTOCOL,
        "runtime": "current_thread",
        "workers": 1,
        "applied": Candidate.model_validate(candidate).model_dump(),
        "trace": {
            "confirmed": [1, 0],
            "trades": [
                [0, 1, "ETHUSDT", 4, 16000000, "1", "sell", 14000000, 123400, 12300],
                [0, 1, "ETHUSDT", 4, 16000000, "2", "buy", 15000000, 123500, 12400],
                [0, 0, "BTCUSDT", 2, 16000000, "1", "sell", 14000000, 1234, 123],
                [0, 0, "BTCUSDT", 2, 16000000, "2", "buy", 15000000, 1235, 124],
            ],
        },
    }
    if len(report) > 4096 or canonical(json.loads(report, object_pairs_hook=_unique)) != canonical(
        expected
    ):
        raise ValueError("Unexpected runtime configuration or financial trace.")


def check(binary: Path, candidate: Candidate, *, executable_sha256: str, attempt: UUID) -> Receipt:
    """Execute a caller-pinned binary once with its own loopback peer and runtime."""
    selected = Candidate.model_validate(candidate)
    if type(attempt) is not UUID:
        raise ValueError("Expected an explicit attempt UUID.")
    path = binary.resolve(strict=True)
    if file_digest(path) != executable_sha256:
        raise ValueError("Unrecognized runtime control executable.")
    result = processes.run(
        [
            path,
            str(selected.event_interval),
            str(selected.max_io_events_per_tick),
            str(selected.nodelay).lower(),
        ],
        timeout=12,
        check=True,
    )
    if file_digest(path) != executable_sha256:
        raise ValueError("Runtime control executable changed.")
    verify(result.stdout, selected)
    return Receipt(attempt, executable_sha256, selected, result.stdout)
