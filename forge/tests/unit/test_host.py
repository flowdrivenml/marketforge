"""Contract checks for Linux configuration admission and isolated trial ownership."""

import asyncio
import os
import re
import subprocess
import sys
from pathlib import Path
from unittest.mock import patch

import pytest

from forge.deployment import ArtifactRequirements, Facts, Profile, canonical_json, host
from forge.deployment.release import write
from forge.lab.optimization import placement
from forge.shared.ownership import OwnershipConflictError
from forge.tests.unit.test_deployment import example as example
from forge.tests.unit.test_deployment import paths as paths

(GUIDE,) = re.findall(
    r"```python\n(.*?)```", Path(host.__file__).with_name("HOST.md").read_text(), re.DOTALL
)


@pytest.fixture
def observed(
    example: tuple[Profile, ArtifactRequirements, Facts],
) -> tuple[host.Capabilities, host.Plan]:
    profile, artifact, facts = example
    scope: dict[str, object] = {"profile": profile, "artifact": artifact, "facts": facts}
    exec(GUIDE, scope)
    machine, reviewed = scope["observed"], scope["reviewed"]
    assert isinstance(machine, host.Capabilities) and isinstance(reviewed, host.Plan)
    return machine, reviewed


@pytest.fixture
def provisioned(
    tmp_path: Path, observed: tuple[host.Capabilities, host.Plan]
) -> tuple[host.Fixture, host.Plan]:
    machine, reviewed = observed
    return host.Fixture.create(tmp_path / "trial", machine, reviewed.original), reviewed


def test_rehearsal(provisioned: tuple[host.Fixture, host.Plan]) -> None:
    fixture, reviewed = provisioned
    with patch.object(subprocess, "Popen", side_effect=AssertionError):
        with fixture.trial(reviewed, attempt="a") as active:
            assert fixture.effective() == active == reviewed.requested
            assert active.nice == 5 and active.rx_usecs == 0 and active.affinity == (1, 2)
            with (
                pytest.raises(OwnershipConflictError),
                host.Fixture(fixture.root).trial(reviewed, attempt="b"),
            ):
                pytest.fail("A competing owner must not enter")
        with pytest.raises(ValueError, match="fresh"), fixture.trial(reviewed, attempt="a"):
            pytest.fail("Completed attempts must stay immutable")
    saved = fixture.history("a")
    assert saved.plan == reviewed and saved.effective == reviewed.requested
    assert saved.outcome == "completed" and not fixture.pending.exists()
    assert fixture.effective() == reviewed.original


@pytest.mark.parametrize(
    ("changes", "expected"),
    [
        ({"allowed": (2, 3, 4)}, "allocation"),
        ({"reserved": (1, 2, 4)}, "physical core"),
        ({"reserved": (0, 1, 2, 3, 4)}, "housekeeping"),
        ({"cores": ((0,), (1, 3), (2, 3))}, "topology"),
        ({"cores": ((0,), (1, 2), (3, 4))}, "physical core"),
        ({"affinity_writable": False}, "Affinity changes"),
        ({"reversible_nice": (5,)}, "Scheduling"),
        ({"reversible_nice": (0,)}, "Scheduling"),
        ({"interface": None}, "interface"),
        ({"facts": Facts()}, "topology"),
    ],
)
def test_unavailable(
    observed: tuple[host.Capabilities, host.Plan], changes: dict[str, object], expected: str
) -> None:
    machine, reviewed = observed
    with pytest.raises(ValueError, match=expected):
        host.plan(
            reviewed.target,
            reviewed.requirements,
            machine.model_copy(update=changes),
            reviewed.original,
            reviewed.requested,
            workload=reviewed.workload,
        )


@pytest.mark.parametrize(
    "changes",
    [
        {"dedicated": False},
        {"writable": False},
        {"adaptive": True},
        {"fixed_rx_usecs": (16,)},
        {"fixed_rx_usecs": (0,)},
    ],
)
def test_interface(
    observed: tuple[host.Capabilities, host.Plan], changes: dict[str, object]
) -> None:
    machine, reviewed = observed
    assert machine.interface
    changed = machine.model_copy(update={"interface": machine.interface.model_copy(update=changes)})
    with pytest.raises(ValueError, match="moderation"):
        host.plan(
            reviewed.target,
            reviewed.requirements,
            changed,
            reviewed.original,
            reviewed.requested,
            workload=reviewed.workload,
        )


def test_platform_and_baseline(observed: tuple[host.Capabilities, host.Plan]) -> None:
    machine, reviewed = observed
    incompatible = reviewed.requirements.model_copy(update={"cpu_flags": ("missing",)})
    with pytest.raises(ValueError, match="Ineligible target"):
        host.plan(
            reviewed.target,
            incompatible,
            machine,
            reviewed.original,
            reviewed.requested,
            workload=reviewed.workload,
        )
    fixed = host.Settings(affinity=(1,), nice=0)
    unchanged = host.plan(
        reviewed.target,
        reviewed.requirements,
        machine.model_copy(
            update={"interface": None, "affinity_writable": False, "reversible_nice": ()}
        ),
        fixed,
        fixed,
        workload=reviewed.workload,
    )
    assert unchanged.original == unchanged.requested == fixed
    with pytest.raises(ValueError):
        host.Settings(affinity=(1, 1), nice=0)
    with pytest.raises(ValueError):
        host.Settings(affinity=(1,), nice=20)


def test_shutdown_and_drift(provisioned: tuple[host.Fixture, host.Plan]) -> None:
    fixture, reviewed = provisioned
    with pytest.raises(asyncio.CancelledError), fixture.trial(reviewed, attempt="cancelled"):
        raise asyncio.CancelledError
    assert fixture.effective() == reviewed.original
    assert fixture.history("cancelled").outcome == "cancelled"
    with pytest.raises(RuntimeError, match="stopped"), fixture.trial(reviewed, attempt="stopped"):
        raise RuntimeError("stopped")
    assert fixture.history("stopped").outcome == "workload-failed"
    assert fixture.effective() == reviewed.original
    with pytest.raises(ValueError, match="changed"), fixture.trial(reviewed, attempt="drift"):
        write(fixture.root / "effective.json", canonical_json(reviewed.original))
    assert fixture.history("drift").outcome == "drift"
    assert fixture.effective() == reviewed.original
    with (
        patch.object(fixture, "_set"),
        pytest.raises(ValueError, match="changed"),
        fixture.trial(reviewed, attempt="ignored"),
    ):
        pytest.fail("An accepted write with unchanged readback cannot authorize a workload")
    assert fixture.history("ignored").outcome == "apply-failed"
    assert fixture.effective() == reviewed.original


def test_failed_restoration_fences_new_trials(provisioned: tuple[host.Fixture, host.Plan]) -> None:
    fixture, reviewed = provisioned

    def ignore_restore(settings: host.Settings) -> None:
        if settings == reviewed.requested:
            write(fixture.root / "effective.json", canonical_json(settings))

    with (
        patch.object(fixture, "_set", side_effect=ignore_restore),
        pytest.raises(ValueError, match="changed"),
        fixture.trial(reviewed, attempt="failed"),
    ):
        assert fixture.effective() == reviewed.requested
    copied = host.Fixture(fixture.root)
    with pytest.raises(ValueError, match="pending"), copied.trial(reviewed, attempt="next"):
        pytest.fail("Missing restoration must block future trials")
    with pytest.raises(ValueError, match="differs"):
        copied.recover(reviewed.model_copy(update={"workload": "f" * 64}), attempt="failed")
    assert copied.recover(reviewed, attempt="failed").outcome == "interrupted"
    assert copied.effective() == reviewed.original
    with copied.trial(reviewed, attempt="next"):
        assert copied.effective() == reviewed.requested


def test_stale_host_and_recovery(provisioned: tuple[host.Fixture, host.Plan]) -> None:
    fixture, reviewed = provisioned
    original = fixture.discover()
    changed = original.model_copy(update={"kernel": "6.9.0"})
    path = fixture.root / "capabilities.json"
    write(path, canonical_json(changed))
    with pytest.raises(ValueError, match="stale"), fixture.trial(reviewed, attempt="a"):
        pytest.fail("Changed kernel requires fresh review")
    assert not fixture.pending.exists()
    write(path, canonical_json(original))
    with (
        pytest.raises(ValueError, match="Restoration pending"),
        fixture.trial(reviewed, attempt="a"),
    ):
        write(path, canonical_json(changed))
    with pytest.raises(ValueError, match="Restoration pending"):
        fixture.recover(reviewed, attempt="a")
    write(path, canonical_json(original))
    assert fixture.recover(reviewed, attempt="a").outcome == "interrupted"


def test_abrupt_exit(provisioned: tuple[host.Fixture, host.Plan]) -> None:
    fixture, reviewed = provisioned
    run = subprocess.run(
        [
            sys.executable,
            "-c",
            """
import os,sys
from pathlib import Path
from forge.deployment.host import Fixture, Plan
root = Path(sys.argv[1])
with Fixture(root).trial(Plan.model_validate_json(sys.stdin.buffer.read()), attempt="abandoned"):
    os._exit(91)
""",
            str(fixture.root),
        ],
        input=canonical_json(reviewed),
        timeout=10,
        capture_output=True,
        env={**os.environ, "PYTHONPATH": str(Path(host.__file__).resolve().parents[2])},
    )
    assert run.returncode == 91, run.stderr
    assert fixture.effective() == reviewed.requested
    assert fixture.recover(reviewed, attempt="abandoned").outcome == "interrupted"
    assert fixture.effective() == reviewed.original


def test_preserve_unowned_settings(provisioned: tuple[host.Fixture, host.Plan]) -> None:
    fixture, reviewed = provisioned
    cpu_only = reviewed.requested.model_copy(update={"rx_usecs": reviewed.original.rx_usecs})
    reviewed = reviewed.model_copy(update={"requested": cpu_only})
    unrelated = cpu_only.model_copy(update={"rx_usecs": 0})
    path = fixture.root / "effective.json"
    with pytest.raises(ValueError, match="Unowned"), fixture.trial(reviewed, attempt="cpu"):
        write(path, canonical_json(unrelated))
    assert fixture.effective() == unrelated
    with pytest.raises(ValueError, match="Unowned"):
        fixture.recover(reviewed, attempt="cpu")
    write(path, canonical_json(cpu_only))
    assert fixture.recover(reviewed, attempt="cpu").outcome == "interrupted"
    assert fixture.effective() == reviewed.original


def test_effective_allocation_screen(
    tmp_path: Path, observed: tuple[host.Capabilities, host.Plan]
) -> None:
    machine, reviewed = observed
    changed = machine.model_copy(
        update={
            "allowed": (10, 11),
            "reserved": (10, 11),
            "cores": ((0,), (10,), (11,)),
            "facts": machine.facts.model_copy(
                update={
                    "online": (0, 10, 11),
                    "processors": {i: ("popcnt", "sse2") for i in (0, 10, 11)},
                }
            ),
        }
    )
    original = host.Settings(affinity=(10,), nice=0)
    candidate = host.Settings(affinity=(10, 11), nice=0)
    fixture = host.Fixture.create(tmp_path / "pair", changed, original)
    plan = host.plan(
        reviewed.target,
        reviewed.requirements,
        fixture.discover(),
        fixture.effective(),
        candidate,
        workload=reviewed.workload,
    )

    def usable() -> bool:
        return placement.screen(
            reviewed.target,
            reviewed.requirements,
            fixture.discover().facts,
            allowed=fixture.effective().affinity,
        ).eligible

    assert not usable()
    with fixture.trial(plan, attempt="pair"):
        assert usable()
    assert not usable()


def test_malformed_records_are_not_recoverable(provisioned: tuple[host.Fixture, host.Plan]) -> None:
    fixture, reviewed = provisioned
    with pytest.raises(ValueError), fixture.trial(reviewed, attempt="../name"):
        pytest.fail("Unsafe attempt was used")
    write(fixture.pending, b'{"attempt":"missing-plan"}')
    with pytest.raises(ValueError):
        fixture.recover(reviewed, attempt="missing-plan")
    assert fixture.pending.exists() and fixture.effective() == reviewed.original
    with pytest.raises(ValueError, match="pending"), fixture.trial(reviewed, attempt="new"):
        pytest.fail("Unrecoverable restoration record was discarded")
    os.link(fixture.root / "host.lock", fixture.root / "alias")
    with (
        pytest.raises(ValueError, match="deployment file"),
        fixture.trial(reviewed, attempt="alias"),
    ):
        pytest.fail("Aliased host lock was accepted")


def test_attempt_must_fit_terminal_history(
    tmp_path: Path, observed: tuple[host.Capabilities, host.Plan]
) -> None:
    machine, reviewed = observed
    pending = host.Attempt(attempt="long", plan=reviewed, outcome="pending")
    suffix = "x" * (65536 - len(canonical_json(pending)))
    target = reviewed.target.model_copy(update={"layout": reviewed.target.layout + suffix})
    facts = machine.facts.model_copy(update={"layout": target.layout})
    machine = machine.model_copy(update={"facts": facts})
    reviewed = host.plan(
        target,
        reviewed.requirements,
        machine,
        reviewed.original,
        reviewed.requested,
        workload=reviewed.workload,
    )
    fixture = host.Fixture.create(tmp_path / "large", machine, reviewed.original)
    assert len(canonical_json(pending.model_copy(update={"plan": reviewed}))) == 65536
    with pytest.raises(ValueError, match="64 KiB"), fixture.trial(reviewed, attempt="long"):
        pytest.fail("The pending record would be impossible to retire")
    assert fixture.effective() == reviewed.original
    assert not fixture.pending.exists() and not list(fixture.attempts.iterdir())
