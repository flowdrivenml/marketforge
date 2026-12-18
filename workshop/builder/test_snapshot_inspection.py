"""Cross-check real offline pre-build exports with the Forge reader."""

import json
from pathlib import Path
from unittest.mock import Mock, patch

import pytest

from forge.cli.main import main
from forge.orchestration import build_plans
from forge.shared.errors import MarketForgeError
from forge.tests.unit.tui.test_build_views import settled, workspace
from forge.tui.screens import Detail
from workshop.benchmarking.composition.specs import OBS
from workshop.builder.plan import Limits, export_snapshot, inspect_snapshot, resolve
from workshop.builder.test_allocation import PAIR
from workshop.registry.evidence import Assessment


@pytest.mark.asyncio
async def test_offline_snapshot_decisions(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    folder = tmp_path / "target/workshop/plans"
    folder.mkdir(parents=True)
    for name, spec in [
        ("pair", PAIR),
        ("limited", PAIR.model_copy(update={"limits": Limits(sockets=1)})),
        ("depth", OBS),
    ]:
        empty = Assessment(verified=(), incomplete=(), eligible=False, results={})
        with (
            patch("workshop.builder.plan.discover", return_value=[]),
            patch("workshop.builder.plan.adverse", return_value=empty),
        ):
            plan = await resolve(spec, db=Mock() if name == "pair" else None)
        path = folder / f"{name}.json"
        with patch("subprocess.run", side_effect=AssertionError("unexpected discovery")):
            export_snapshot(plan, path)
            with pytest.raises(FileExistsError):
                export_snapshot(plan, path)
            result = build_plans.inspect(tmp_path, path.name)
            assert (
                main(
                    ["--json", "workshop", "plans", "--testing", "--id", path.name],
                    context=workspace(tmp_path).context,
                )
                == 0
            )
            payload = json.loads(capsys.readouterr().out)
            assert payload["inspection"]["decision"] == plan.status
        with pytest.raises(ValueError, match="canonical"):
            inspect_snapshot('{"status":"experimental",' + plan.snapshot()[1:])
        assert result.selection == plan.identity
        assert result.decision == ("incompatible" if name == "limited" else "experimental")
        if name == "limited":
            assert "aggregate sockets: 2 exceeds 1" in build_plans.describe(result)
            app = workspace(tmp_path)
            async with app.run_test(size=(80, 24)) as pilot:
                await settled(app)
                await app.switch("Instances", "Plans")
                await settled(app)
                assert app.state.selection == "limited.json"
                app.resource_table().focus()
                await pilot.press("enter")
                await pilot.pause()
                assert isinstance(app.screen, Detail)
                assert "aggregate sockets: 2 exceeds 1" in app.screen.value_text
                assert app.screen.error
            stale = plan.model_copy(update={"rejected": (), "status": "experimental"})
            path.write_text(type(plan).model_validate_json(stale.model_dump_json()).snapshot())
            with pytest.raises(MarketForgeError, match="Inconsistent"):
                build_plans.inspect(tmp_path, path.name)
        else:
            expected = "unresolved" if name == "pair" else "declared"
            assert any(expected in row for row in result.findings)
            malformed = plan.model_copy(update={"wiring": plan.wiring[:-1]})
            with pytest.raises(ValueError, match="Incorrect wiring"):
                inspect_snapshot(
                    type(plan).model_validate_json(malformed.model_dump_json()).snapshot()
                )
