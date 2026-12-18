"""Explicit plan filenames, selection pinning and unavailable inputs in the workspace."""

import json
import sys
from pathlib import Path
from unittest.mock import patch

import pytest

from forge.cli.main import main
from forge.orchestration import build_plans
from forge.shared.errors import MarketForgeError
from forge.tests.unit.tui.test_build_views import settled, workspace
from forge.tui.screens import Detail


def test_plan_sources(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    root = tmp_path / "target/workshop/plans"
    assert build_plans.inventory(tmp_path, "", 0, 5) == ([], False, ())
    assert not root.exists()
    root.mkdir(parents=True)
    (root / "pair.json").write_text("{}")
    (root / "other.json").symlink_to(root / "pair.json")
    (root / "big.json").write_bytes(b"x" * (256 * 1024 + 1))
    assert (
        main(
            ["--json", "workshop", "plans", "--testing", "--limit", "2"],
            context=workspace(tmp_path).context,
        )
        == 0
    )
    payload = json.loads(capsys.readouterr().out)
    assert payload["next_offset"] == 2
    assert payload["records"] == [
        {"name": "big.json", "digest": ""},
        {"name": "other.json", "digest": ""},
    ]
    for name in ("../pair.json", "other.json", "big.json", "absent.json"):
        with pytest.raises(MarketForgeError):
            build_plans.inspect(tmp_path, name)
    with patch.dict(sys.modules, {"workshop.builder.plan": None}):
        with pytest.raises(MarketForgeError, match="compatible Workshop"):
            build_plans.inspect(tmp_path, "pair.json")
    with pytest.raises(MarketForgeError, match="Invalid snapshot"):
        build_plans.inspect(tmp_path, "pair.json")


@pytest.mark.asyncio
@pytest.mark.parametrize("size", [(80, 24), (140, 40)])
async def test_stale_plan_selection(tmp_path: Path, size: tuple[int, int]) -> None:
    path = tmp_path / "target/workshop/plans/pair.json"
    path.parent.mkdir(parents=True)
    path.write_text("{}")
    app = workspace(tmp_path)
    async with app.run_test(size=size) as pilot:
        await settled(app)
        await app.switch("Instances", "Plans")
        await settled(app)
        assert app.state.selection == "pair.json"
        path.write_text('{"bad":1}')
        app.resource_table().focus()
        await pilot.press("enter")
        await pilot.pause()
        assert isinstance(app.screen, Detail)
        assert "Plan changed" in app.screen.value_text
        await pilot.press("escape", "ctrl+r")
        await settled(app)
        await pilot.press("enter")
        await pilot.pause()
        assert isinstance(app.screen, Detail)
        assert "Invalid snapshot" in app.screen.value_text
