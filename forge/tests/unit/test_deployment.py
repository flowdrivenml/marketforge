"""Profile intake and offline compatibility without host inspection."""

import os
import re
import socket
import subprocess
from pathlib import Path
from unittest.mock import patch

import pytest

from forge import deployment
from forge.deployment import ArtifactRequirements, Facts, Profile, compare, load_profile
from forge.shared.paths import ProjectPaths

GUIDE = Path(deployment.__file__).with_name("README.md").read_text()
TOML, EXAMPLE = re.findall(r"```(?:toml|python)\n(.*?)```", GUIDE, re.DOTALL)


@pytest.fixture
def paths(tmp_path: Path) -> ProjectPaths:
    (tmp_path / "engine").mkdir()
    (tmp_path / "forge").mkdir()
    (tmp_path / "forge/pyproject.toml").touch()
    workspace = ProjectPaths.resolve(root=tmp_path)
    directory = workspace.config_dir / "targets"
    directory.mkdir(parents=True)
    (directory / "demo.toml").write_text(TOML)
    return workspace


@pytest.fixture
def example(
    paths: ProjectPaths, monkeypatch: pytest.MonkeyPatch
) -> tuple[Profile, ArtifactRequirements, Facts]:
    monkeypatch.chdir(paths.root)
    monkeypatch.delenv("MARKETFORGE_PROJECT_ROOT", raising=False)
    scope: dict[str, object] = {}
    original = os.open

    def read_only(path: str, flags: int, *, dir_fd: int | None = None) -> int:
        assert not flags & (os.O_WRONLY | os.O_RDWR | os.O_CREAT | os.O_TRUNC)
        return original(path, flags, dir_fd=dir_fd)

    with (
        patch.object(os, "open", read_only),
        patch.object(socket, "socket", side_effect=AssertionError),
        patch.object(subprocess, "Popen", side_effect=AssertionError),
        patch("psycopg.connect", side_effect=AssertionError),
        patch.object(Path, "write_text", side_effect=AssertionError),
    ):
        exec(EXAMPLE, scope)
    profile, artifact, facts = scope["profile"], scope["artifact"], scope["facts"]
    assert (
        isinstance(profile, Profile)
        and isinstance(artifact, ArtifactRequirements)
        and isinstance(facts, Facts)
    )
    return profile, artifact, facts


@pytest.mark.parametrize(
    "name", ["", "../demo", "/demo", "-demo", "a/b", "a\\b", "demo\n", "a;cmd"]
)
def test_name(paths: ProjectPaths, name: str) -> None:
    with pytest.raises(ValueError, match="name"):
        load_profile(paths, name)


@pytest.mark.parametrize(
    ("key", "value"),
    [
        ("ssh_alias", '"-ProxyCommand"'),
        ("ssh_alias", '"user@host"'),
        ("ssh_alias", '"x;SECRET"'),
        ("layout", '"/"'),
        ("layout", '"srv"'),
        ("layout", '"/a/../b"'),
        ("layout", '"/x//a"'),
        ("layout", '"/x/."'),
        ("layout", '"/x/SECRET;cmd"'),
        ("layout", '"/x/-o"'),
        ("version", "true"),
        ("version", "2"),
        ("min_glibc", "2.10"),
        ("min_glibc", '"2.10.0"'),
        ("cpu_flags", '["sse2", "sse2"]'),
        ("cpu_flags", '"sse2"'),
        ("min_writable_bytes", "true"),
        ("min_writable_bytes", "-1"),
        ("architecture", '"arm64"'),
        ("libc", '"musl"'),
        ("target", '"x86_64-unknown-linux-musl"'),
        ("os_name", '"windows"'),
    ],
)
def test_fields(paths: ProjectPaths, key: str, value: str) -> None:
    path = paths.config_dir / "targets/demo.toml"
    path.write_text(re.sub(rf"^{key} = .*", f"{key} = {value}", TOML, flags=re.MULTILINE))
    with pytest.raises(ValueError, match=key) as error:
        load_profile(paths, "demo")
    assert "SECRET" not in str(error.value)


@pytest.mark.parametrize(
    "suffix", [b"\xff", b'secret="SECRET"', b"version=1", b"[SECRET", b"#" * 65536]
)
def test_document(paths: ProjectPaths, suffix: bytes) -> None:
    (paths.config_dir / "targets/demo.toml").write_bytes(TOML.encode() + suffix)
    with pytest.raises(ValueError) as error:
        load_profile(paths, "demo")
    assert "SECRET" not in str(error.value)


def test_unsafe_files(paths: ProjectPaths) -> None:
    directory = paths.config_dir / "targets"
    file = directory / "demo.toml"
    (directory / "link.toml").symlink_to(file)
    os.mkfifo(directory / "pipe.toml")
    (directory / "hard.toml").hardlink_to(file)
    for name in ("link", "pipe", "hard", "absent"):
        with pytest.raises(ValueError):
            load_profile(paths, name)
    (directory / "hard.toml").unlink()
    directory.symlink_to(directory.rename(paths.root / "other"))
    with pytest.raises(ValueError):
        load_profile(paths, "demo")


type Example = tuple[Profile, ArtifactRequirements, Facts]


@pytest.mark.parametrize(
    ("field", "value"),
    [
        ("os_name", "windows"),
        ("architecture", "aarch64"),
        ("target", "other"),
        ("libc", "musl"),
        ("libc_version", "2.9"),
        ("layout", "/srv/other"),
        ("writable", False),
        ("writable_bytes", 2047),
        ("online", (0, 0)),
    ],
)
def test_mismatch(example: Example, field: str, value: object) -> None:
    profile, artifact, facts = example
    bad = compare(profile, artifact, facts.model_copy(update={field: value}))
    assert bad.outcome == "incompatible" and bad.mismatches == (field,)
    missing = compare(profile, artifact, facts.model_copy(update={field: None}))
    assert missing.outcome == "incomplete" and missing.missing == (field,)
    assert compare(profile, artifact, facts).outcome == "compatible"


def test_cpu_coverage(example: Example) -> None:
    profile, artifact, facts = example
    for ids in ((0, 2), (2, 0)):
        result = compare(
            profile,
            artifact,
            Facts.model_validate({**facts.model_dump(), "online": ids, "processors": {2: ()}}),
        )
        assert result.missing == ("processors.0",)
        assert result.mismatches == ("processors.2.popcnt", "processors.2.sse2")
        assert result.outcome == "incompatible"
    assert compare(profile, artifact, Facts()).outcome == "incomplete"
    with pytest.raises(ValueError):
        compare(profile, artifact, facts.model_copy(update={"writable_bytes": True}))


def test_both_requirements(example: Example) -> None:
    profile, artifact, facts = example
    stronger = profile.model_copy(update={"min_glibc": "2.11", "min_writable_bytes": 2049})
    assert compare(stronger, artifact, facts).mismatches == ("libc_version", "writable_bytes")
    other = artifact.model_copy(update={"target": "other"})
    assert compare(profile, other, facts).mismatches == ("artifact.target",)
    reordered = profile.model_copy(update={"cpu_flags": ("sse2", "popcnt")})
    assert Profile.model_validate(reordered).cpu_flags == ("popcnt", "sse2")
