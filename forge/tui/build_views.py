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


def _ownership(record: Build) -> list[str]:
    topology = record.topology
    if topology is None:
        return ["Topology unavailable"]
    trades = record.key.kind == "trades"
    unit = "Frame" if trades else "Publication"
    lines = [
        f"Derived topology  {topology.layout}",
        f"Output  {topology.output}",
        f"{unit} limit per owner  {topology.limit or 'Not recorded'}",
        f"Acknowledgment timeout per owner (ms)  {topology.ack_ms or 'Not recorded'}",
    ]
    for owner, group in enumerate(topology.groups):
        allowance = "shared" if len(group) > 1 else "independent"
        lines.append(f"Owner {owner}  {allowance} allowance")
        for local, logical in enumerate(group):
            position = f"Logical {logical} → local {local}" if trades else f"Stream {logical}"
            lines.append(f"  {position}  {topology.symbols[logical]}")
    if len(topology.groups) > 1:
        lines.append(
            "No ordering across owners."
            if trades
            else "Ordinary and RPI have separate liquidity and publication order."
        )
    return lines


def _evidence(record: Build) -> list[str]:
    lines = ["Recorded wiring"]
    if not record.wiring:
        lines.append("Not recorded")
    for wire in record.wiring:
        sink = " (callback)" if wire.consumer not in record.roles else ""
        lines.append(f"{wire.provider} → {wire.consumer}{sink}  {wire.value or 'Not recorded'}")
    lines.extend(("", "Recorded requirements by role"))
    for role in record.occurrences:
        lines.append(f"{role.name}  {role.identity}")
        if not role.findings:
            lines.append("  No findings recorded")
        for finding in role.findings:
            lines.append(f"  {finding.requirement}  {finding.status}  {finding.reason}".rstrip())
            lines.extend(
                f"    {ref}" for ref in finding.references or ("Case references unavailable",)
            )
    return lines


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
            f"Execution  {record.execution or 'Not recorded'}",
            f"Dispatch  {record.dispatch or 'Not recorded'}",
            "",
            *_ownership(record),
            "",
            f"Verification gaps  {', '.join(record.gaps) or 'None recorded'}",
            "",
            *_evidence(record),
            "",
            "Historical metadata only. Executable bytes and current eligibility have not been checked.",
        )
    )
