"""Presentation of historical Builder assessments."""

from forge.tui.build_inventory import Build
from forge.tui.presentation import Cell
from forge.tui.resources import Row


def row(record: Build) -> Row:
    key = record.key
    return Row(
        f"{key.kind}:{key.digest}",
        f"{key.kind} · {key.digest[:12]}",
        "Assessment",
        record.error or record.status,
        record,
    )


def columns(record: Build) -> tuple[Cell, ...]:
    return (
        Cell("Store", record.key.kind, 7),
        Cell("Assessment", record.key.digest[:12], 13),
        Cell("Recorded / error", record.error or record.status, 22),
        Cell("Profile", record.profile, 15),
        Cell("Composition", record.composition, 18),
        Cell("Build", record.build[:12], 13),
    )


def describe(record: Build) -> str:
    heading = f"Store  {record.key.kind}\nAssessment  {record.key.digest}"
    if record.error:
        return f"{heading}\n\nMetadata error  {record.error}\nRefresh the inventory with Ctrl+R."
    return "\n".join(
        (
            heading,
            f"Selection  {record.selection}",
            f"Build  {record.build}",
            f"Executable digest  {record.executable}",
            "",
            f"Recorded plan  {record.status}",
            f"Composition  {record.composition}",
            f"Compiler profile  {record.profile}",
            f"Target  {record.target}",
            f"Limits  {record.limits or 'Not recorded'}",
            f"Roles  {', '.join(record.roles)}",
            f"Verification gaps  {', '.join(record.gaps) or 'None recorded'}",
            "",
            "Historical metadata only. Executable bytes and current eligibility have not been checked.",
        )
    )
