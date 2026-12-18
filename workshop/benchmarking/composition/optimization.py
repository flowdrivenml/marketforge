"""Bridge retained E08 and compiler-pair campaigns to Forge. No implicit measurements."""

import asyncio
import json
import os
import socket
import subprocess
import sys
import time
from dataclasses import dataclass
from pathlib import Path
from typing import cast
from uuid import UUID

from forge.lab.optimization import live, placement
from workshop.benchmarking import matched
from workshop.benchmarking.composition import compiler_study, run
from workshop.benchmarking.verify_cents import revision
from workshop.builder import analytics_choice
from workshop.conformance import processes
from workshop.conformance.sources import file_digest
from workshop.registry.catalog import digest


def _service(rows: list[tuple[int, int, int, int, int]], rate: live.Rate, p99: int) -> bool:
    # E07 threshold, measured from first due time to final commit. Keep exact integer comparisons.
    elapsed = rows[-1][-1] - rows[0][0]
    return p99 < 5_000_000 and len(rows) * 10**9 * 100 >= 95 * rate * elapsed


def _depth(root: Path, study: live.Study, campaign: live.Campaign) -> live.Comparison:
    request = analytics_choice.Request(
        options=("direct", "prefix"), baseline="direct", rate=study.rate, campaign=root
    )
    decision = asyncio.run(analytics_choice.choose(request))
    result = decision.evidence
    if (
        decision.reason not in ("measured", "inconclusive")
        or result is None
        or result.campaign != campaign.attempt
        or result.rate != study.rate
        or result.direct.artifacts.sha256["manifest.json"] != campaign.manifest
    ):
        raise ValueError("Inapplicable E08 campaign.")
    manifest = matched.Manifest.model_validate_json(
        matched.checked(root, "manifest.json", campaign.manifest)
    )
    if manifest.host != study.host or manifest.revision != study.checkout:
        raise ValueError("Stale E08 environment.")
    builds = {b.case: b for b in manifest.builds if b.arm == "generated"}
    schedules: set[str] = set()

    def arm(case: str, column: int) -> tuple[live.Build, bool]:
        b = builds[case]
        trials = [t for t in manifest.trials if t.cell == (case, "generated", study.rate)]
        service: list[bool] = []
        for trial, pair in zip(trials, result.p99_ns, strict=True):
            schedules.add(trial.workload)
            trace = matched.Trace.model_validate_json(
                matched.checked(root, trial.file, trial.sha256)
            )
            service.append(_service(trace.rows, study.rate, pair[column]))
        return live.Build(plan=b.plan, recipe=b.recipe, executable=b.binary_sha256), all(service)

    direct, a = arm("bybit-direct", 0)
    prefix, b = arm("bybit-prefix", 1)
    if len(schedules) != 1:
        raise ValueError("Unmatched input schedules.")
    return live.Comparison(
        study=study,
        campaign=campaign,
        builds=(direct, prefix),
        workload=schedules.pop(),
        observations=result.direct.artifacts.trial_sha256 or (),
        completion_p99_ns=cast(tuple[live.Pair, live.Pair, live.Pair], result.p99_ns),
        signal=result.signal,
        service_passed=(a, b),
    )


def _compiler(root: Path, study: live.Study, campaign: live.Campaign) -> live.Comparison:
    pairs, _ = compiler_study.audit(
        root, host=study.host, checkout=study.checkout, manifest_sha256=campaign.manifest
    )
    manifest = json.loads(matched.checked(root, "manifest.json", campaign.manifest))
    pins = manifest["pins"]
    observations: list[str] = []
    workloads: set[str] = set()
    service = [True, True]
    for profile, mode in compiler_study.ORDER:
        if not mode.startswith("sample-"):
            continue
        name = f"{profile}-{mode}.json"
        entry = json.loads(matched.checked(root, name, pins[name]))
        sample = compiler_study.Sample.model_validate_json(json.dumps(entry["observation"]))
        observations.append(digest(sample.rows))
        workloads.add(sample.workload)
        i = compiler_study.PROFILES.index(profile)
        p99 = pairs[int(mode[-1]) - 1][i]
        service[i] &= _service(sample.rows, study.rate, p99)

    def build(profile: str) -> live.Build:
        return live.Build(
            plan=manifest["plan"],
            recipe=digest(manifest["recipes"][profile]),
            executable=pins[profile],
        )

    if len(workloads) != 1:
        raise ValueError("Unmatched compiler workloads.")
    return live.Comparison(
        study=study,
        campaign=campaign,
        builds=(build("release"), build("thin-lto")),
        workload=workloads.pop(),
        observations=tuple(observations),
        completion_p99_ns=cast(tuple[live.Pair, live.Pair, live.Pair], pairs),
        signal=matched.direction(pairs),
        service_passed=(service[0], service[1]),
    )


@dataclass(frozen=True)
class Archive:
    """A trusted local evidence root containing one directory per attempt UUID."""

    root: Path

    def audit(self, study: live.Study, campaign: live.Campaign) -> live.Comparison:
        study = live.Study.model_validate(study)
        campaign = live.Campaign.model_validate(campaign)
        path = self.root.resolve(strict=True) / str(campaign.attempt)
        if path.resolve(strict=True) != path or not path.is_dir():
            raise ValueError("Expected an unaliased campaign directory.")
        run.eligible(path)
        if (path / "request.json").exists():
            expected = {"study": study.model_dump(mode="json"), "attempt": str(campaign.attempt)}
            if (
                json.loads(matched.retained_bytes(path, "request.json")) != expected
                or matched.retained_bytes(path, "complete") != campaign.manifest.encode()
            ):
                raise ValueError("Interrupted or different study attempt.")
        matched.checked(path, "manifest.json", campaign.manifest)
        if not __debug__ or run.host_identity() != study.host or revision() != study.checkout:
            raise ValueError("Unexpected environment.")
        audit = _depth if study.protocol == "e08-depth-v1" else _compiler
        result = audit(path, study, campaign)
        matched.recheck(path, {"manifest.json": campaign.manifest})
        if run.host_identity() != study.host or revision() != study.checkout:
            raise ValueError("Changed environment.")
        return result


def execute_depth(
    archive: Archive,
    study: live.Study,
    *,
    attempt: UUID,
    authorized_study: str,
    timeout_seconds: int,
) -> live.Comparison:
    """Run one complete E08 after external approval and exclusive host reservation."""
    study = live.Study.model_validate(study)
    if (
        not __debug__
        or study.protocol != "e08-depth-v1"
        or study.digest != authorized_study
        or type(attempt) is not UUID
        or type(timeout_seconds) is not int
        or timeout_seconds <= 0
    ):
        raise ValueError("Expected an approved bounded E08 request.")
    root = archive.root.resolve(strict=True)
    checkout = Path(__file__).resolve().parents[3]
    if Path.cwd() != checkout or root.is_relative_to(checkout):
        raise ValueError("Use the checkout root and a separate campaign directory.")
    path = root / str(attempt)
    affinity = os.sched_getaffinity(0)
    if not placement.CPUS.issubset(affinity):
        raise ValueError("Peer and client CPUs unavailable.")

    deadline = time.monotonic() + timeout_seconds

    def guard() -> float:
        if (
            affinity != os.sched_getaffinity(0)
            or study.host != run.host_identity()
            or study.checkout != revision()
        ):
            raise ValueError("Host or checkout drift.")
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            raise TimeoutError("Campaign budget exhausted.")
        return remaining

    with socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM) as lock:
        # Abstract Linux socket. A concurrent campaign in this namespace fails before building.
        lock.bind(b"\0marketforge-e08-peer-10-client-11")
        guard()
        path.mkdir(mode=0o700)
        request = {"study": study.model_dump(mode="json"), "attempt": str(attempt)}
        (path / "request.json").write_text(json.dumps(request))
        phase = "build"
        try:
            for phase in ("build", "check", "measure"):
                module = "build" if phase == "build" else "run"
                result = processes.run(
                    [sys.executable, "-m", f"workshop.benchmarking.composition.{module}", path]
                    + ([] if phase == "build" else [phase]),
                    env={**os.environ, "CARGO_NET_OFFLINE": "true", "CARGO_BUILD_JOBS": "1"},
                    timeout=guard(),
                )
                (path / f"{phase}.log").write_text(result.stdout + result.stderr)
                result.check_returncode()
            phase = "audit"
            guard()
            campaign = live.Campaign(attempt=attempt, manifest=file_digest(path / "manifest.json"))
            result_audit = _depth(path, study, campaign)
            matched.recheck(path, {"manifest.json": campaign.manifest})
            guard()
            (path / "complete").write_text(campaign.manifest)
            return result_audit
        except BaseException as exc:
            reason = type(exc).__name__
            if isinstance(exc, (TimeoutError, subprocess.TimeoutExpired)):
                reason = "timeout"
            elif isinstance(exc, KeyboardInterrupt):
                reason = "cancelled"
            (path / "supervisor.failed").write_text(json.dumps({"phase": phase, "reason": reason}))
            raise
