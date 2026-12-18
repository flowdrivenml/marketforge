"""Subject integrity and process-local evidence for exact diagnostic cases."""

import asyncio
from collections import deque
from collections.abc import Awaitable, Callable, Hashable
from dataclasses import dataclass, replace
from pathlib import Path
from threading import Event
from typing import TYPE_CHECKING
from uuid import UUID, uuid4

if TYPE_CHECKING:
    from workshop.conformance.history import Receipt
    from workshop.registry.store import Connection

from workshop.builder.artifact import Artifact
from workshop.conformance import sources, workers
from workshop.conformance.evidence import Outcome
from workshop.conformance.sources import LoadedSource, file_digest
from workshop.registry.catalog import digest

SOURCE = LoadedSource(__file__)


def harness_digest(*inputs: str | Path | LoadedSource) -> str:
    """Bind the suite's invocation and oracle to the shared observation and worker code."""
    return digest(
        tuple(
            item.checked_digest() if isinstance(item, LoadedSource) else file_digest(item)
            for item in (*inputs, SOURCE, workers.SOURCE, sources.SOURCE)
        )
    )


@dataclass(frozen=True)
class Subject:
    selection: str
    assessment: str
    build: str
    executable: str


def subject(item: Artifact) -> Subject:
    # The fresh C06 assessment already binds every role, finding and setting.
    expected = digest(
        {
            "selection": item.plan.identity,
            "plan": item.plan.model_dump(mode="json"),
            "artifact": f"{item.build}-{item.sha256}",
            "compiled": True,
            "composition": item.plan.composition,
        }
    )
    if (
        item.assessment.is_symlink()
        or item.executable.is_symlink()
        or file_digest(item.assessment) != expected
        or file_digest(item.executable) != item.sha256
    ):
        raise ValueError("Artifact or assessment changed")
    return Subject(item.plan.identity, expected, item.build, item.sha256)


@dataclass(frozen=True)
class Observation[T]:
    scope: T
    outcome: Outcome
    detail: str
    observed_ns: int | None = None
    reused: bool = False


@dataclass(frozen=True)
class Coverage[T]:
    """Ordered results for the full supported suite of a concrete selection."""

    results: tuple[Observation[T], ...]

    @property
    def required(self) -> int:
        return len(self.results)

    @property
    def passed(self) -> int:
        return sum(item.outcome == Outcome.PASSED for item in self.results)

    @property
    def complete(self) -> bool:
        return self.required > 0 and self.required == self.passed


async def run_peer[T](observe: Callable[[T, Event], Observation[T]], case: T) -> Observation[T]:
    return await workers.run_cancellable(lambda cancelled: observe(case, cancelled))


def validate_mode(*, reuse: bool, fill: bool) -> None:
    if type(reuse) is not bool or type(fill) is not bool or (reuse and fill):
        raise ValueError("Expected distinct boolean lookup and completion modes")


class Ledger[T: Hashable]:
    """Only completed, rechecked observations in this session can supply a pass."""

    def __init__(self, *, recording: bool = False) -> None:
        if type(recording) is not bool:
            raise ValueError("Expected boolean recording mode")
        self._pending: deque[tuple[UUID, tuple[Observation[T], ...]]] | None = (
            deque() if recording else None
        )
        self._archive_lock = asyncio.Lock()
        self._check_lock = asyncio.Lock()
        self._history: dict[T, list[Observation[T]]] = {}

    async def archive_next(self, connection: "Connection") -> "tuple[Receipt, ...]":
        """Append the oldest checked set from this recording session."""
        from workshop.conformance.history import archive_next

        return await archive_next(connection, self)

    async def consume_checked[R](
        self, write: Callable[[tuple[Observation[T], ...]], Awaitable[tuple[R, ...]]]
    ) -> tuple[R, ...]:
        """Deliver the oldest checked set and consume it only after successful delivery."""

        async def deliver(_batch: UUID, items: tuple[Observation[T], ...]) -> tuple[R, ...]:
            return await write(items)

        return await self.deliver_checked(deliver)

    async def deliver_checked[R](
        self, write: Callable[[UUID, tuple[Observation[T], ...]], Awaitable[tuple[R, ...]]]
    ) -> tuple[R, ...]:
        """Retain the checked set and its delivery identity across uncertain writes."""
        async with self._archive_lock:
            if self._pending is None:
                raise ValueError("Session recording was not requested")
            if not self._pending:
                return ()
            receipts = await write(*self._pending[0])
            self._pending.popleft()
            return receipts

    def _lookup(self, case: T, *, reuse: bool) -> Observation[T]:
        history = self._history.get(case, [])
        for result in history:
            if result.outcome == Outcome.FAILED:
                return replace(result, detail=f"Adverse observation: {result.detail}")
        if history:
            return replace(history[-1], reused=reuse and history[-1].outcome == Outcome.PASSED)
        return Observation[T](case, Outcome.NOT_VERIFIED, "No observation for this exact scope")

    def matches(self, checked: tuple[Observation[T], ...]) -> bool:
        """Check already validated observations against this session without yielding."""
        return bool(checked) and all(
            self._lookup(item.scope, reuse=item.reused) == item for item in checked
        )

    async def _check(
        self,
        scopes: Callable[[], tuple[T, ...]],
        observe: Callable[[T, Event], Observation[T]],
        *,
        reuse: bool,
        fill: bool = False,
        recheck: Callable[[], Awaitable[None]],
    ) -> tuple[Observation[T], ...]:
        validate_mode(reuse=reuse, fill=fill)
        # Serialize the missing-case decision through checked publication for this
        # session only. A cancelled owner must finish retiring its worker first.
        async with self._check_lock:
            before = await workers.run_owned(scopes)
            pending: dict[T, Observation[T]] = {}
            if not reuse:
                for case in before:
                    if fill and self._lookup(case, reuse=False).outcome != Outcome.NOT_VERIFIED:
                        continue
                    item = await run_peer(observe, case)
                    if item.scope != case:
                        raise ValueError("Observation does not match verification scope")
                    pending[case] = item
                if before != await workers.run_owned(scopes):
                    raise ValueError("Verification scope changed")
            await recheck()
            if before != await workers.run_owned(scopes):
                raise ValueError("Verification scope changed")
            for item in pending.values():
                self._history.setdefault(item.scope, []).append(item)
            if self._pending is not None and pending:
                self._pending.append((uuid4(), tuple(pending.values())))
            return tuple(
                self._lookup(case, reuse=reuse or (fill and case not in pending)) for case in before
            )
