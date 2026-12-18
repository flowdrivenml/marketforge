"""Guided local release rehearsals. Browsing never contacts a target."""

import asyncio
from collections.abc import Callable
from dataclasses import asdict, dataclass
from datetime import UTC, datetime
from pathlib import Path
from typing import TYPE_CHECKING, Literal

from forge.deployment import local
from forge.deployment.activation import Report
from forge.historical.archives.storage.files import disk
from forge.tui.actions import Action
from forge.tui.controller import Operation, document
from forge.tui.inspection import ActionMenu
from forge.tui.presentation import Cell
from forge.tui.resources import Row
from forge.tui.screens import Confirm, Detail

if TYPE_CHECKING:
    from forge.tui.app import ForgeApp


@dataclass(frozen=True)
class Instance:
    target: str
    instance: str
    fixture: Path


async def page(
    app: "ForgeApp", search: str, offset: int, size: int
) -> tuple[list[Row], bool, tuple[str, ...]]:
    entries, issues = await disk(local.inventory, app.context.paths)
    matches = [
        Instance(target, instance, fixture)
        for target, instance, fixture in entries
        if search.casefold() in f"{target} {instance}".casefold()
    ]
    rows = [
        Row(
            f"fixture:{item.target}:{item.instance}",
            item.instance,
            "Release",
            "Local fixture",
            item,
        )
        for item in matches[offset : offset + size]
    ]
    if not entries and not issues:
        issues = ("No local fixtures. Prepare a target under workspace/deployments.",)
    return rows, offset + len(rows) < len(matches), issues


def columns(row: Row) -> tuple[Cell, ...]:
    item = row.value
    assert isinstance(item, Instance)
    return (
        Cell("Target", item.target, 16),
        Cell("Instance", item.instance, 20),
        Cell("Scope", row.state, 14),
        Cell("Service", f"marketforge-{item.instance}.service", 32, priority=1),
    )


def describe(report: Report) -> str:
    lines = [
        f"Local fixture · {report.target} / {report.instance}",
        f"{report.service} · {report.build_target}",
        f"Profile SHA-256  {report.profile_sha256}",
        f"Healthy release  {report.healthy or '—'}",
        f"Outcome  {report.outcome}",
        f"Candidate  {report.candidate or '—'}",
        f"Selected  {report.selected or '—'}",
        f"Active  {report.active or '—'}",
        f"Pending  {report.pending or '—'}",
        f"Simulated readiness  {'ready' if report.ready else 'not ready'}",
    ]
    if report.attempt:
        lines.extend((f"Recorded attempt  {report.attempt}", "Refresh status for current state."))
    if report.rollback:
        lines.append(f"Recovery  {report.rollback}")
    if report.reasons:
        lines.append("Check  " + ", ".join(report.reasons))
    if report.actions:
        lines.append("Steps  " + " → ".join(report.actions))
    return "\n".join(lines)


async def select_attempt(
    app: "ForgeApp", item: Instance, current: Callable[[], bool], rollback: bool
) -> Report | None:
    before = None
    while current():
        reports = await disk(
            local.history,
            app.context.paths,
            item.target,
            item.instance,
            item.fixture,
            before=before,
            limit=11,
        )
        if not current():
            return None
        choices: dict[str, Report] = {}
        for index, report in enumerate(reports[:10], 1):
            if rollback and not (report.ok and report.ready and report.active):
                continue
            stamp = datetime.fromtimestamp((report.recorded_ns or 0) // 10**9, UTC)
            label = f"{index} · {stamp:%Y-%m-%d %H:%M} UTC · {report.outcome} · {(report.candidate or '')[:12]}"
            choices[label] = report
        labels = tuple(choices)
        if len(reports) > 10:
            labels += ("Older attempts…",)
        if not labels:
            app.notify("No earlier successful release." if rollback else "No recorded attempts.")
            return None
        selection = await app.push_screen_wait(
            ActionMenu("Choose a recorded release" if rollback else "Local attempts", labels)
        )
        if not selection or not current():
            return None
        if selection in choices:
            return choices[selection]
        if len(reports) <= 10:
            return None
        before = reports[9].attempt
    return None


type Mode = Literal["preview", "status", "deploy", "rollback", "history"]


async def inspect(app: "ForgeApp", row: Row, mode: Mode = "preview") -> None:
    item = row.value
    if not isinstance(item, Instance) or not app.current_build(row):
        return
    paths, version = app.context.paths, app.version
    app.local_detail_version += 1
    request = app.local_detail_version

    def current() -> bool:
        return (
            request == app.local_detail_version
            and version == app.version
            and paths == app.context.paths
            and app.current_build(row)
            and app.screen == app.root_screen
        )

    rollback = None
    try:
        if mode in ("history", "rollback"):
            attempt = await select_attempt(app, item, current, mode == "rollback")
            if attempt is None:
                return
            if mode == "history":
                app.push_screen(
                    Detail(
                        "Recorded local attempt", describe(attempt), raw=True, error=not attempt.ok
                    )
                )
                return
            rollback = attempt.active
        status = mode == "status"
        report = await disk(
            local.run,
            paths,
            item.target,
            item.instance,
            item.fixture,
            plan=not status,
            status=status,
            rollback=rollback,
        )
        if not current():
            return
        if status or mode == "preview" or not report.ok or report.outcome == "unchanged":
            app.push_screen(
                Detail(
                    "Fixture status" if status else "Release preview",
                    describe(report),
                    raw=True,
                    error=not report.ok,
                )
            )
            return
        verb = "Roll back" if rollback else "Deploy"
        if app.controller.active():
            app.notify("Wait for the current operation to finish.", severity="warning")
            return
        if (
            not await app.push_screen_wait(
                Confirm(
                    f"{verb} local fixture?",
                    describe(report) + "\nOnly local fixture files will change.",
                    destructive=True,
                    confirm_label=verb,
                )
            )
            or not current()
        ):
            return

        async def apply() -> object:
            # Once dispatched, activation owns recovery and the durable receipt.
            # Keep workspace ownership through Stop and preserve the actual result.
            transaction = asyncio.create_task(
                asyncio.to_thread(
                    local.run,
                    paths,
                    item.target,
                    item.instance,
                    item.fixture,
                    rollback=rollback,
                    reviewed=report,
                )
            )
            try:
                result = await asyncio.shield(transaction)
            except asyncio.CancelledError:
                result = await transaction
            return {
                "state": "complete" if result.ok else "failed",
                "mode": "fixture",
                **asdict(result),
            }

        op = await asyncio.shield(
            app.controller.launch(
                Action(f"{verb} fixture", "Instances", effect="write"),
                {"reference": f"{item.target}/{item.instance}"},
                apply,
            )
        )
        if current():
            app.show_operation(op)
            app.request_query()
    except (OSError, ValueError, OverflowError):
        if current():
            app.push_screen(
                Detail(
                    "Fixture unavailable",
                    "Check the profile, instance files and release identity. Refresh after any active operation finishes.",
                    raw=True,
                    error=True,
                )
            )


def actions(app: "ForgeApp", row: Row | None) -> dict[str, Callable[[], object]]:
    if row is None or not isinstance(row.value, Instance):
        return {}

    def launch(mode: Mode) -> Callable[[], object]:
        return lambda: app.run_worker(inspect(app, row, mode))

    return {
        "Preview release": launch("preview"),
        "Service status": launch("status"),
        "Deploy fixture…": launch("deploy"),
        "Roll back…": launch("rollback"),
        "Attempt history": launch("history"),
    }


def operation_links(app: "ForgeApp", op: Operation) -> dict[str, Callable[[], object]]:
    """Link an owned operation to its exact receipt and a separate fresh status query."""
    result = document(op.result)
    if result.get("mode") != "fixture" or op.title not in {"Deploy fixture", "Roll back fixture"}:
        return {}
    target, instance, attempt = result.get("target"), result.get("instance"), result.get("attempt")
    if not isinstance(target, str) or not isinstance(instance, str) or not isinstance(attempt, str):
        return {}

    async def open_record(status: bool) -> None:
        paths, screen = app.context.paths, app.screen
        try:
            report = await disk(local.recorded, paths, target, instance, attempt)
            if any(result.get(key) != value for key, value in asdict(report).items()):
                raise ValueError("Attempt changed.")
            if status:
                host = paths.root / "workspace" / "deployments" / target
                report = await disk(local.run, paths, target, instance, host, status=True)
            title = "Fixture status" if status else "Recorded local attempt"
            detail = Detail(title, describe(report), raw=True, error=not report.ok)
        except (ValueError, OSError):
            detail = Detail(
                "Release evidence unavailable",
                "Check the selected workspace, fixture and attempt.",
                raw=True,
                error=True,
            )
        if app.screen is screen and paths == app.context.paths:
            app.push_screen(detail)

    return {
        "Inspect release attempt": lambda: app.run_worker(open_record(False)),
        "Refresh fixture status": lambda: app.run_worker(open_record(True)),
    }
