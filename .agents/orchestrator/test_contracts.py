"""Read-only legacy projection and local subprocess contract tests."""

import sys
from pathlib import Path

import pytest
from pydantic import ValidationError

from .manifest import freeze
from .models import Config
from .process import Stop, execute
from .repository import revision

ROOT = Path(__file__).resolve().parents[2]


def test_batch_14_read_only_projection() -> None:
    manifest = freeze(ROOT, revision(ROOT), Config(), batch=14)
    tasks = {t.id: t for t in manifest.tasks}
    assert {"E04.1", "E04.2", "E04.3"} <= tasks.keys() and "E04" not in tasks
    item = tasks["E04.3"]
    assert item.capability == "E04" and item.history
    assert item.dependencies == ["C04", "C07", "E04.2"]
    assert any("collector-implementation.md §1–5" in ref for ref in item.design)
    assert item.source in item.hashes and "AGENTS.md" in item.hashes
    if "E04.4" in tasks:
        assert "E04.3" in tasks["E04.4"].dependencies
        assert any("trade-normalization.md §3" in ref for ref in tasks["E04.4"].design)
    if "E04.5" in tasks:
        assert "E04.4" in tasks["E04.5"].dependencies
    capability = freeze(ROOT, revision(ROOT), Config(), task="E04").tasks[0]
    assert capability.planning and any("partial assignments" in b for b in capability.blockers)


@pytest.mark.parametrize(
    "value",
    [
        {"roles": {"worker": [{"provider": "api", "model": "fake"}]}},
        {"roles": {"reviewer": [{"provider": "claude", "model": "fake"}]}},
        {"roles": {"worker": [{"provider": "local", "model": "qwen:cloud"}]}},
        {"roles": {"worker": [{"provider": "local", "model": "qwen:1", "effort": "high"}]}},
        {
            "roles": {
                "worker": [
                    {"provider": "local", "model": "qwen:1"},
                    {"provider": "local", "model": "qwen:2"},
                ]
            }
        },
        {"tasks": {"A01": {"paths": ["../checkout"]}}},
        {"tasks": {"A01": {"checks": [["test", "--api-key=private"]]}}},
    ],
)
def test_invalid_policy(value: dict[str, object]) -> None:
    with pytest.raises(ValidationError):
        Config.model_validate(value)


def test_process_limits(tmp_path: Path) -> None:
    with pytest.raises(Stop, match="output limit"):
        execute([sys.executable, "-c", "print('x'*9000000)"], tmp_path, {}, 5)
    with pytest.raises(Stop, match="timeout"):
        execute([sys.executable, "-c", "import signal; signal.pause()"], tmp_path, {}, 1)


def test_documented_roles() -> None:
    import tomllib

    example = Path(__file__).with_name("example.toml").read_text()
    local = Config.model_validate(tomllib.loads(example))
    assert local.roles["reviewer"][0].provider == "local"
    hosted = example[example.index("# overages_disabled") : example.index("# Illustrative")]
    config = Config.model_validate(tomllib.loads(hosted.replace("# ", "")))
    assert config.roles["reviewer"][0].effort == "ultra"
    assert config.roles["worker"][1].provider == "local"
    with pytest.raises(ValidationError):
        Config.model_validate(tomllib.loads(hosted.replace("# ", "").replace("true", "false")))
