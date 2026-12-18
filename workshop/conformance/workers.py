"""Retire owned blocking work before propagating caller cancellation."""

import asyncio
from collections.abc import Callable
from contextvars import copy_context
from threading import Event

from workshop.conformance.sources import LoadedSource

SOURCE = LoadedSource(__file__)


async def run_owned[T, **P](call: Callable[P, T], /, *args: P.args, **kwargs: P.kwargs) -> T:
    """Like to_thread, with queued work skipped and active work drained on cancellation."""
    return await run_cancellable(lambda _: call(*args, **kwargs))


async def run_cancellable[T](call: Callable[[Event], T]) -> T:
    """Also signal a running worker to stop before starting subsequent controls."""
    cancelled = Event()
    context = copy_context()

    def worker() -> T:
        if cancelled.is_set():
            raise asyncio.CancelledError
        return context.run(call, cancelled)

    # A Task wrapping to_thread can itself be cancelled at Runner shutdown.
    # Only the private executor future tracks the actual worker lifetime.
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
