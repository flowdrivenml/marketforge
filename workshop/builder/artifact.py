"""Locally committed generated Live binaries and independent plan assessments."""

import asyncio
import fcntl
import os
import shutil
import subprocess
import tempfile
from collections.abc import AsyncGenerator
from contextlib import asynccontextmanager
from dataclasses import dataclass
from functools import partial
from ipaddress import IPv4Address, IPv6Address
from pathlib import Path
from uuid import uuid4

from workshop.builder import cpu as host_cpu
from workshop.builder.compile import (
    Compiler,
    Profile,
    Recipe,
    compile_release,
    fingerprints,
    prepare,
    profile_sources,
)
from workshop.builder.depth import Depth, DepthPair
from workshop.builder.generate import validate
from workshop.builder.inputs import ROOT, current, file_digest
from workshop.builder.plan import Plan, Trades, resolve
from workshop.conformance.catalog import CatalogVerification
from workshop.conformance.evidence import canonical
from workshop.registry.catalog import digest
from workshop.registry.store import Connection


def _check_loopback(peer: str) -> None:
    """Match the local executable's literal IPv4 or bracketed IPv6 peer."""
    host, _, port = peer.rpartition(":")
    if not (port.isascii() and port.isdecimal() and 0 < int(port) <= 65535):
        raise ValueError("Expected a nonzero loopback port")
    if host.startswith("[") and host.endswith("]"):
        local = IPv6Address(host[1:-1]) == IPv6Address("::1")
    else:
        local = IPv4Address(host).is_loopback
    if not local:
        raise ValueError("Expected a literal loopback peer")


@dataclass(frozen=True)
class Artifact:
    plan: Plan
    build: str
    executable: Path
    sha256: str
    assessment: Path
    reused: bool
    cpu: host_cpu.Cpu | None = None

    def command(self, peer: str, *, http: str | None = None) -> tuple[str, ...]:
        """Explicit trade allocations and depth pairs require one literal loopback listener."""
        if self.cpu is not None:
            host_cpu.preflight(self.cpu)
        spec = self.plan.specification
        if isinstance(spec, DepthPair):
            _check_loopback(peer)
            spec = DepthPair.model_validate(spec, strict=True).ordinary
        limit = "none" if spec.frame_limit is None else str(spec.frame_limit)
        if file_digest(self.executable) != self.sha256:
            raise ValueError("Executable changed after validation")
        if (isinstance(spec, Depth) and spec.snapshot is not None) != (http is not None):
            raise ValueError("HTTP peer must match the selected recovery mode")
        if isinstance(spec, Trades) and spec.loopback_only:
            _check_loopback(peer)
        return (str(self.executable), peer, str(spec.ack_ms), limit, *([http] if http else []))


def _open_store(store: Path) -> int:
    if store.resolve() != store.absolute():
        raise ValueError("Expected private local artifact storage")
    store.mkdir(mode=0o700, parents=True, exist_ok=True)
    if store.stat().st_uid != os.getuid() or store.stat().st_mode & 0o077:
        raise ValueError("Artifact storage must be private")
    return os.open(store, os.O_DIRECTORY | os.O_NOFOLLOW)


@asynccontextmanager
async def _writer(store: Path) -> AsyncGenerator[None]:
    fd = _open_store(store)
    try:
        async with asyncio.timeout(900):
            while True:
                try:
                    fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
                    break
                except BlockingIOError:
                    await asyncio.sleep(0.05)
        yield
    finally:
        os.close(fd)


def _manifest(recipe: Recipe, sha: str) -> str:
    return canonical({"recipe": recipe.model_dump(), "build": recipe.identity, "executable": sha})


def _validate(folder: Path, recipe: Recipe) -> str:
    expected = {f"source/{p}": sha for p, sha in recipe.files.items()}
    files: set[str] = set()
    for path in folder.rglob("*"):
        if path.is_symlink() or not (path.is_dir() or path.is_file()):
            raise ValueError("Invalid artifact member")
        if path.is_file():
            files.add(str(path.relative_to(folder)))
    if folder.is_symlink() or files != {*expected, recipe.binary, "manifest.json"}:
        raise ValueError("Incomplete artifact")
    binary = folder / recipe.binary
    sha = file_digest(binary)
    if (
        not os.access(binary, os.X_OK)
        or (folder / "manifest.json").read_text() != _manifest(recipe, sha)
        or any(file_digest(folder / p) != value for p, value in expected.items())
    ):
        raise ValueError("Invalid committed build contents")
    return sha


def _stage(
    store: Path, staging: Path, plan: Plan, *, profile: Profile = "release"
) -> tuple[Recipe, str, bool]:
    source = staging / "source"
    recipe = prepare(source, plan.specification, profile=profile)
    entries = list(store.glob(f"{recipe.identity}-*"))
    if entries:
        if len(entries) != 1:
            raise ValueError("Ambiguous artifact cache")
        entry = entries[0]
        sha = _validate(entry, recipe)
        if entry.name != f"{recipe.identity}-{sha}":
            raise ValueError("Mismatched cached binary")
        return recipe, sha, True

    # Private Cargo intermediates are never hard-linked into immutable artifacts.
    cache = store / "intermediate" / digest(recipe.compiler.model_dump())
    binary = staging / recipe.binary
    shutil.copyfile(compile_release(source, recipe, cache), binary)
    binary.chmod(0o500)
    (staging / "manifest.json").write_text(_manifest(recipe, file_digest(binary)))
    sha = _validate(staging, recipe)
    if recipe.compiler.cpu is not None:
        host_cpu.preflight(recipe.compiler.cpu)
    probe = subprocess.run(
        [binary],
        cwd=staging,
        env={},
        capture_output=True,
        timeout=10,
        text=True,
    )
    if probe.returncode != 1 or "expected PEER ACK_MS FRAME_LIMIT" not in probe.stderr:
        raise ValueError("Unexpected generated entry point")
    return recipe, sha, False


def _publish(source: Path, final: Path) -> None:
    if final.exists() or final.is_symlink():
        raise ValueError("Artifact already exists")
    source.rename(final)


def _commit(
    store: Path, staging: Path, plan: Plan, recipe: Recipe, sha: str, reused: bool, profile: Profile
) -> Artifact:
    spec = plan.specification
    expected = fingerprints(profile_sources(spec, profile))
    if isinstance(spec, DepthPair):
        spec = spec.ordinary
    inputs = (
        current(spec.features, analytics=spec.analytics != "none")
        if isinstance(spec, Depth)
        else current()
    )
    if (
        expected != {k: v for k, v in recipe.files.items() if k != "Cargo.lock"}
        or Compiler.host(staging / "source", profile) != recipe.compiler
        or inputs != plan.inputs
    ):
        raise ValueError("Compilation inputs changed during construction")
    folder = store / f"{recipe.identity}-{sha}"
    if _validate(folder if reused else staging, recipe) != sha:
        raise ValueError("Artifact changed before commitment")
    if not reused:
        _publish(staging, folder)

    # Re-assessment never mutates the executable, manifest or any earlier finding.
    assessment = {
        "selection": plan.identity,
        "plan": plan.model_dump(mode="json"),
        "artifact": folder.name,
        "compiled": True,
        "composition": plan.composition,
    }
    receipt = store / f"assessment-{digest(assessment)}.json"
    contents = canonical(assessment)
    if receipt.exists():
        if receipt.is_symlink() or receipt.read_text() != contents:
            raise ValueError("Corrupt assessment")
    else:
        temp = staging.parent / "assessment.json"
        temp.write_text(contents)
        _publish(temp, receipt)
    return Artifact(
        plan, recipe.identity, folder / recipe.binary, sha, receipt, reused, recipe.compiler.cpu
    )


async def build(
    plan: Plan,
    *,
    db: Connection | None = None,
    catalog: CatalogVerification | None = None,
    store: Path | None = None,
    profile: Profile = "release",
) -> Artifact:
    """Only return a binary in the context of a freshly accepted plan."""
    if store is None:
        kind = "depth" if isinstance(plan.specification, (Depth, DepthPair)) else "trades"
        store = ROOT / "target/workshop" / kind
    store = ROOT / store
    imported = plan.snapshot()
    async with _writer(store):
        fresh = await resolve(plan.specification, db=db, catalog=catalog, imported=imported)
        if fresh.status != "experimental" or fresh.rejected:
            raise ValueError(f"Requirements unsatisfied: {fresh.rejected}")
        validate(fresh)
        with tempfile.TemporaryDirectory(dir=store, prefix=".pending-") as directory:
            staging = Path(directory) / "artifact"
            # Runner shutdown cancels every Task, including a shielded to_thread
            # Task. Keep a private executor Future tied to actual completion.
            stage = _stage if profile == "release" else partial(_stage, profile=profile)
            worker = asyncio.get_running_loop().run_in_executor(None, stage, store, staging, fresh)
            try:
                recipe, sha, reused = await asyncio.shield(worker)
            except asyncio.CancelledError:
                # Every wait must survive a fresh cancellation. Drain late
                # failures without replacing the caller's cancellation.
                while not worker.done():
                    try:
                        await asyncio.wait((worker,))
                    except asyncio.CancelledError:
                        continue
                if not worker.cancelled():
                    worker.exception()
                raise
            except (subprocess.CalledProcessError, subprocess.TimeoutExpired) as exc:
                report = {
                    "plan": fresh.identity,
                    "profile": profile,
                    "bindings": {k: v.identity for k, v in fresh.nodes.items()},
                    "error": type(exc).__name__,
                    "diagnostic": str(exc.stderr)[-16384:],
                }
                (store / f"failure-{uuid4()}.json").write_text(canonical(report))
                raise
            checked = await resolve(fresh.specification, db=db, catalog=catalog, imported=imported)
            return _commit(store, staging, checked, recipe, sha, reused, profile)
