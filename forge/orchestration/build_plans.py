"""Inspect explicitly saved pre-build plans without invoking discovery or compilation."""

import hashlib
import os
import re
from dataclasses import dataclass
from itertools import islice
from pathlib import Path

from pydantic import ValidationError

from forge.orchestration.build_files import read, store
from forge.shared.errors import MarketForgeError
from forge.shared.presentation.runs import safe_text

NOTICE = (
    "Snapshot only. Source freshness, evidence authenticity and build eligibility are unchecked."
)
_NAME = re.compile(r"[A-Za-z0-9][A-Za-z0-9_.-]{0,95}\.json")


@dataclass(frozen=True)
class Source:
    name: str
    digest: str


@dataclass(frozen=True)
class Inspection:
    source: Source
    decision: str
    selection: str
    execution: str
    resources: str
    findings: tuple[str, ...]


def _load(folder: int, name: str) -> tuple[Source, bytes]:
    data = read(folder, name)
    return Source(name, hashlib.sha256(data).hexdigest()), data


def inventory(
    root: Path, search: str, offset: int, limit: int
) -> tuple[list[Source], bool, tuple[str, ...]]:
    if offset < 0 or not 1 <= limit <= 100:
        raise MarketForgeError("Specify a nonnegative offset and a limit from 1 to 100.")
    issues: list[str] = []
    rows: list[Source] = []
    try:
        with store(root, "plans") as folder, os.scandir(folder) as entries:
            names = [entry.name for entry in islice(entries, 4097)]
            if len(names) > 4096:
                issues.append("Plan scan incomplete.")
            matches = sorted(
                name
                for name in names[:4096]
                if _NAME.fullmatch(name) and search.casefold() in name.casefold()
            )
            for name in matches[offset : offset + limit]:
                try:
                    source, _ = _load(folder, name)
                except (OSError, ValueError):
                    source = Source(name, "")
                rows.append(source)
    except FileNotFoundError:
        return [], False, ()
    except OSError:
        raise MarketForgeError("Local plan directory unavailable.") from None
    return rows, offset + limit < len(matches), tuple(issues)


def inspect(root: Path, name: str, expected: str | None = None) -> Inspection:
    if not _NAME.fullmatch(name):
        raise MarketForgeError("Use a plan filename such as pair.json.")
    try:
        with store(root, "plans") as folder:
            source, data = _load(folder, name)
    except (OSError, ValueError):
        raise MarketForgeError(
            "Plan unavailable, unsafe or larger than 256 KiB. Refresh the list."
        ) from None
    if expected is not None and source.digest != expected:
        raise MarketForgeError("Plan changed. Refresh the list before inspecting it.")
    try:
        from workshop.builder.plan import inspect_snapshot
    except ImportError:
        raise MarketForgeError(
            "Plan inspection requires a compatible Workshop installation."
        ) from None
    try:
        plan, report = inspect_snapshot(data.decode("utf-8"))
    except ValidationError:
        raise MarketForgeError(
            "Invalid snapshot, unsupported layout or malformed specification."
        ) from None
    except (ValueError, KeyError, TypeError, IndexError, ArithmeticError, RecursionError) as error:
        if str(error).startswith("Incorrect wiring:"):
            raise MarketForgeError(
                "Inconsistent plan. Wiring does not match the selected topology."
            ) from None
        raise MarketForgeError(
            "Inconsistent plan. Check canonical format, wiring, provider provenance and stored decision."
        ) from None

    costs: list[str] = []
    for label in ("sockets", "book_slots", "writer_threads", "queue_lines"):
        maximum = getattr(report.limits, label)
        bound = "unbounded" if maximum is None else str(maximum)
        costs.append(f"{label} {getattr(report, label)} / {bound}")
    resources = " · ".join(costs)
    findings = [f"Rejected · {safe_text(reason)[:320]}" for reason in report.rejected]
    for role, occurrence in report.occurrences.items():
        if occurrence.node:
            for requirement, finding in occurrence.node.requirements.items():
                findings.append(
                    f"{role} · {safe_text(requirement)[:100]} · {finding.status} · {safe_text(finding.reason)[:200]}"
                )
    if len(findings) > 128:
        findings = [*findings[:128], "Further findings omitted."]
    return Inspection(
        source, plan.status, plan.identity, plan.execution_summary, resources, tuple(findings)
    )


def describe(result: Inspection) -> str:
    return "\n".join(
        (
            NOTICE,
            result.source.name,
            f"Snapshot  {result.source.digest}",
            f"Selection  {result.selection}",
            f"Decision  {result.decision}",
            result.execution,
            result.resources,
            "Recorded requirements",
            *result.findings,
        )
    )
