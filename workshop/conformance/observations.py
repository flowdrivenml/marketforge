"""Subject integrity and process-local evidence for exact diagnostic cases."""

import asyncio
from collections.abc import Awaitable, Callable, Hashable
from dataclasses import dataclass, replace
from threading import Event

from workshop.builder.artifact import Artifact
from workshop.builder.inputs import file_digest
from workshop.conformance.evidence import Outcome
from workshop.registry.catalog import digest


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


async def run_peer[T](observe: Callable[[T, Event], Observation[T]], case: T) -> Observation[T]:
    cancelled = Event()

    def worker() -> Observation[T]:
        if cancelled.is_set():
            raise asyncio.CancelledError
        return observe(case, cancelled)

    # A Task wrapping to_thread can itself be cancelled at Runner shutdown.
    # Only the private executor future tracks the actual peer lifetime.
    active = asyncio.get_running_loop().run_in_executor(None, worker)
    try:
        return await asyncio.shield(active)
    except asyncio.CancelledError:
        cancelled.set()
        while not active.done():
            try:
                await asyncio.wait((active,))
            except asyncio.CancelledError:
                continue
        if not active.cancelled():
            active.exception()
        raise


class Ledger[T: Hashable]:
    """Only completed, rechecked observations in this session can supply a pass."""

    def __init__(self) -> None:
        self._history: dict[T, list[Observation[T]]] = {}

    def _lookup(self, case: T, *, reuse: bool) -> Observation[T]:
        history = self._history.get(case, [])
        for result in history:
            if result.outcome == Outcome.FAILED:
                return replace(result, detail=f"Adverse observation: {result.detail}")
        if history:
            return replace(history[-1], reused=reuse and history[-1].outcome == Outcome.PASSED)
        return Observation[T](case, Outcome.NOT_VERIFIED, "No observation for this exact scope")

    async def _check(
        self,
        scopes: Callable[[], tuple[T, ...]],
        observe: Callable[[T, Event], Observation[T]],
        *,
        reuse: bool,
        recheck: Callable[[], Awaitable[None]],
    ) -> tuple[Observation[T], ...]:
        before = await asyncio.to_thread(scopes)
        pending: list[Observation[T]] = []
        if not reuse:
            for case in before:
                pending.append(await run_peer(observe, case))
            if before != await asyncio.to_thread(scopes):
                raise ValueError("Verification scope changed")
        await recheck()
        if before != await asyncio.to_thread(scopes):
            raise ValueError("Verification scope changed")
        for item in pending:
            self._history.setdefault(item.scope, []).append(item)
        return tuple(self._lookup(case, reuse=reuse) for case in before)
