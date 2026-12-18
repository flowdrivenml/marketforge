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
    if topology.stores and all(store.capacity for store in topology.stores):
        slots = sum(2 * store.capacity for store in topology.stores if store.capacity)
        lines.append(f"Configured book slots  {slots}")
    if topology.reconnects:
        lines.append("Native v2  Publication limits span attempts. Retry backoff 1 ms.")
    for owner, group in enumerate(topology.groups):
        allowance = "shared" if len(group) > 1 else "independent"
        lines.append(f"Owner {owner}  {allowance} allowance")
        if topology.reconnects:
            lines.append(f"  Reconnect allowance  {topology.reconnects[owner]}")
        if topology.stores:
            store = topology.stores[owner]
            lines.append(f"  {store.storage} capacity {store.capacity or 'unavailable'}")
            if store.grid:
                lo, hi, step = store.grid
                lines.append(f"  Grid {lo}–{hi} step {step}")
        for local, logical in enumerate(group):
            position = f"Logical {logical} → local {local}" if trades else f"Stream {logical}"
            revision = topology.revisions[logical] if topology.revisions else None
            suffix = f"@{revision}" if revision is not None else ""
            lines.append(f"  {position}  {topology.symbols[logical]}{suffix}")
            if topology.feeds:
                channel = (
                    "public trades (grouped)"
                    if topology.feeds[logical] == "okx"
                    else "business trades-all (individual)"
                )
                lines.append(f"  OKX {channel}")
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


def _difference(left: object, right: object) -> str:
    if not left or not right:
        return "Unavailable"
    return "Same" if left == right else "Changed"


def comparison(baseline: Build, selected: Build) -> str:
    """Summarize differences without interpreting runtime descriptions or raw receipts."""
    left, right = baseline.topology, selected.topology
    lines = ["Historical metadata · baseline → selected", ""]
    for label, before, after in (
        ("Assessment", baseline.key.digest, selected.key.digest),
        ("Selection", baseline.selection, selected.selection),
        ("Build recipe", baseline.build, selected.build),
        ("Executable digest", baseline.executable, selected.executable),
        ("Compiler profile", baseline.profile, selected.profile),
        ("Target", baseline.target, selected.target),
        ("Composition", baseline.composition, selected.composition),
        ("Plan status", baseline.status, selected.status),
        ("Limits", baseline.limits, selected.limits),
        ("Wiring", baseline.wiring, selected.wiring),
        ("Execution", baseline.execution, selected.execution),
        ("Dispatch", baseline.dispatch, selected.dispatch),
    ):
        lines.append(f"{label}  {_difference(before, after)}")
    if left and right:
        for label, a, b in (
            ("Layout", left.layout, right.layout),
            ("Ordered symbols", left.symbols, right.symbols),
            (
                "Instrument revisions",
                left.revisions if None not in left.revisions else None,
                right.revisions if None not in right.revisions else None,
            ),
            ("Owner groups", left.groups, right.groups),
            ("Output", left.output, right.output),
            ("Per-owner limit", left.limit, right.limit),
            ("Acknowledgment timeout", left.ack_ms, right.ack_ms),
        ):
            lines.append(f"{label}  {_difference(a, b)}")
        if left.stores or right.stores:
            if left.reconnects or right.reconnects:
                state = "Same" if left.reconnects == right.reconnects else "Changed"
                lines.append(f"Native reconnect policy  {state}")
            known = all(s.capacity for s in (*left.stores, *right.stores))
            result = _difference(left.stores, right.stores) if known else "Unavailable"
            lines.append(f"Book stores  {result}")
        if left.feeds or right.feeds:
            lines.append(f"Mixed OKX feeds  {'Same' if left.feeds == right.feeds else 'Changed'}")
    else:
        lines.append("Topology  Unavailable")

    lines.extend(("", "Role changes"))
    old = {role.name: role for role in baseline.occurrences}
    new = {role.name: role for role in selected.occurrences}
    for name in sorted(old.keys() | new.keys()):
        if name not in old:
            lines.append(f"{name}  Added")
        elif name not in new:
            lines.append(f"{name}  Removed")
        else:
            identity = _difference(old[name].identity, new[name].identity)
            findings = _difference(old[name].findings, new[name].findings)
            lines.append(f"{name}  Identity {identity} · Findings {findings}")

    lines.extend(("", "Baseline", describe(baseline), "", "Selected", describe(selected)))
    return "\n".join(lines)
