"""Exact observations for the native-v2 OKX paired release."""

import platform
import select
import socket
import subprocess
import sys
import time
from collections.abc import Awaitable, Callable
from contextlib import ExitStack
from dataclasses import dataclass
from threading import Event, Timer

from workshop.builder import artifact, depth_peers
from workshop.builder.artifact import Artifact
from workshop.builder.plan import Plan
from workshop.conformance import observations
from workshop.conformance import paired_depth as peer
from workshop.conformance.evidence import Outcome
from workshop.conformance.observations import Ledger, Observation, Subject
from workshop.conformance.sources import LoadedSource
from workshop.registry.catalog import digest

SOURCE = LoadedSource(__file__)

NAMES = ("continuity", "exhausted", "terminal")
EXPECTED = ("independent generation transition", "Transport(Closed)", "Protocol(Correlation)")


@dataclass(frozen=True)
class Case:
    name: str
    expected: str
    subject: Subject
    policy: str
    retries: tuple[int, int]
    backoff_ms: int
    ack_ms: int
    cap: int
    profile: str
    harness: str
    environment: str


def select_cases(plan: Plan, cases: tuple[str, ...] | None) -> tuple[str, ...]:
    reference = peer.paired("prefix").model_copy(update={"reconnect": "native-v2"})
    if plan.specification != reference:
        raise ValueError("Expected the exact native-v2 OKX pair")
    names = NAMES if cases is None else cases
    if not names or len(set(names)) != len(names) or not set(names) <= set(NAMES):
        raise ValueError("Expected distinct reconnect cases")
    return names


def run(item: Artifact, case: Case) -> None:
    start = time.time_ns()
    with socket.create_server(("127.0.0.1", 0)) as listener, ExitStack() as stack:
        listener.settimeout(peer.WAIT)
        child = stack.enter_context(
            subprocess.Popen(
                item.command(f"127.0.0.1:{listener.getsockname()[1]}"),
                cwd="/",
                env={},
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
            )
        )
        watchdog = Timer(24, child.kill)
        watchdog.start()
        stack.callback(watchdog.cancel)
        try:
            assert child.stdout and child.stderr
            output = child.stdout

            def line() -> str:
                raw = output.readline()
                assert raw.endswith(b"\n"), raw
                return raw.decode().rstrip("\n")

            def notice(kind: str, i: int, generation: int) -> str:
                return f"{kind} StreamId {{ subscription: {i}, generation: {generation} }}"

            owners = peer.accept(listener, stack, (0, 1))
            if case.name == "terminal":
                owners[1].ws.sendall(peer.ack(1) + peer.data(1, 10, -1))
                peer.check_publication(line(), 1, 1, True, start)
                owners[0].ws.sendall(peer.ack(1))
                assert {line(), line()} == {notice("invalidated", i, 1) for i in (0, 1)}
                assert child.wait(timeout=peer.WAIT) == 1
                err = child.stderr.read().decode()
                assert err == f'Error: "stream 0: {case.expected}"\n', err
                assert not output.read() and not select.select([listener], [], [], 0)[0]
                return
            for i in (0, 1):
                owners[i].ws.sendall(peer.ack(i) + peer.data(i, 10, -1))
                peer.check_publication(line(), i, 1, True, start)
            owners[0].ws.sendall(peer.data(0, 12, 11))
            assert line() == notice("invalidated", 0, 1)
            assert owners[0].stream.read(1) == b""
            assert line() == notice("recovering", 0, 2)
            fresh = peer.accept(listener, stack, (0,))[0]
            owners[1].ws.sendall(peer.data(1, 11, 10))
            peer.check_publication(line(), 1, 2, True, start)
            assert line() == notice("invalidated", 1, 1)
            assert owners[1].stream.read(1) == b""
            if case.name == "continuity":
                fresh.ws.sendall(peer.ack(0) + peer.data(0, 4, -1))
                peer.check_publication(line(), 0, 1, True, start, generation=2, image_seq=4)
            else:
                fresh.ws.sendall(peer.ack(0) + depth_peers.frame(b"", 8))
                depth_peers.receive(fresh.stream, 8)
            assert line() == notice("invalidated", 0, 2)
            code = child.wait(timeout=peer.WAIT)
            assert not output.read() and fresh.stream.read(1) == b""
            err = child.stderr.read().decode()
            if case.name == "continuity":
                assert code == 0 and not err, err
            else:
                assert code == 1 and err == f'Error: "stream 0: {case.expected}"\n', err
            assert not select.select([listener], [], [], 0)[0]
        finally:
            if child.poll() is None:
                child.kill()
            child.wait(timeout=peer.WAIT)


class Session(Ledger[Case]):
    async def evaluate(
        self,
        item: Artifact,
        names: tuple[str, ...],
        driver: str | LoadedSource,
        *,
        reuse: bool,
        fill: bool,
        recheck: Callable[[], Awaitable[None]],
    ) -> tuple[Observation[Case], ...]:
        if not __debug__:
            raise RuntimeError("Reconnect verification requires assertions")

        def scopes() -> tuple[Case, ...]:
            select_cases(item.plan, names)
            subject = observations.subject(item)
            harness = observations.harness_digest(
                driver, SOURCE, artifact.SOURCE, peer.SOURCE, depth_peers.SOURCE
            )
            return tuple(
                Case(
                    n,
                    EXPECTED[NAMES.index(n)],
                    subject,
                    "native-v2",
                    (1, 0),
                    1,
                    10000,
                    2,
                    "release",
                    harness,
                    digest((platform.uname(), sys.version, peer.WAIT)),
                )
                for n in names
            )

        def observe(case: Case, cancelled: Event) -> Observation[Case]:
            try:
                run(item, case)
            except AssertionError as exc:
                return Observation(
                    case, Outcome.FAILED, str(exc)[:512] or "Oracle mismatch", time.time_ns()
                )
            except Exception as exc:
                return Observation(
                    case, Outcome.EXECUTION_ERROR, type(exc).__name__, time.time_ns()
                )
            return Observation(case, Outcome.PASSED, case.expected, time.time_ns())

        return await self._check(scopes, observe, reuse=reuse, fill=fill, recheck=recheck)
