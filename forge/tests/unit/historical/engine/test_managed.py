"""Managed build failure/publication contracts, isolated from real installations."""

import json
import os
from pathlib import Path
from typing import Any

import pytest

from forge.cli.main import build_parser
from forge.historical.engine.managed import (
    TARGETS,
    build,
    checksum,
    inventory,
    plan,
    resolve,
    select,
)
from forge.shared.errors import MarketForgeError
from forge.shared.ownership import acquire_file_lock
from forge.shared.paths import ProjectPaths


@pytest.fixture
def fake(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Any:
    paths = ProjectPaths(tmp_path / "project", tmp_path / "data")
    (paths.root / "engine").mkdir(parents=True)
    tools = tmp_path / "tools"
    tools.mkdir()
    artifact = tmp_path / "custom-target/release/marketforge-normalize"
    artifact.parent.mkdir(parents=True)
    artifact.write_text("#!/bin/sh\nprintf '%s\\n' 'usage --batch --help'\n")
    artifact.chmod(0o755)
    (tools / "rustc").write_text(
        "#!/bin/sh\nprintf '%s\\n' 'rustc test' 'host: x86_64-unknown-linux-gnu'\n"
    )
    cargo = tools / "cargo"
    cargo.write_text("""#!/usr/bin/env python3
import json,os,sys
if '--version' in sys.argv:
 print('cargo fake');sys.exit(int(os.environ.get('FAKE_MODE') == 'version-failure'))
with open(os.environ['FAKE_ARTIFACT'] + '.json', 'w') as stream:
 json.dump({'argv': sys.argv[1:], 'compiler': os.environ.get('RUSTC')}, stream)
mode=os.environ.get('FAKE_MODE','ok')
if mode=='fail': sys.exit(1)
if mode!='missing':
 print(json.dumps({'reason':'compiler-artifact','package_id':'path+file:///engine#marketforge-engine@0.1.0','target':{'name':'marketforge-normalize','kind':['bin']},'executable':os.environ['FAKE_ARTIFACT']}))
 if mode=='ambiguous':
  print(json.dumps({'reason':'compiler-artifact','package_id':'marketforge-engine 0.1.0','target':{'name':'marketforge-normalize','kind':['bin']},'executable':os.environ['FAKE_ARTIFACT']+'-other'}))
""")
    cargo.chmod(0o755)
    (tools / "rustc").chmod(0o755)
    monkeypatch.setenv("PATH", str(tools) + os.pathsep + os.environ["PATH"])
    monkeypatch.setenv("FAKE_ARTIFACT", str(artifact))
    monkeypatch.setenv("CARGO_HOME", str(tmp_path / "cargo-home"))
    monkeypatch.setenv("HOME", str(tmp_path / "home"))
    for name in ("RUSTC", "CARGO_BUILD_RUSTC", "CARGO_BUILD_TARGET"):
        monkeypatch.delenv(name, raising=False)
    return paths, artifact


def test_plan_is_read_only_and_exact(fake: Any) -> None:
    paths, _ = fake
    proposed = plan(paths, TARGETS["normalize"], offline=True, jobs=4)
    argv = proposed["command"]
    assert "--locked" in argv and "--offline" in argv
    assert argv[argv.index("--target") + 1] == "<rustc-host>"
    assert argv[argv.index("--features") + 1] == "historical,monitor-tui"
    assert argv[argv.index("--jobs") + 1] == "4"
    assert not {"--bins", "--all-targets", "--workspace", "--all-features"} & set(argv)
    assert not paths.bin_dir.exists()
    assert select(None) == select("normalize")
    assert not paths.bin_dir.exists()


def test_merge_installation_dispatch(fake: Any) -> None:
    paths, _ = fake
    args = build_parser().parse_args(["engine", "build", "merge", "--dry-run"])
    (target,) = select(args.target)
    proposed = plan(paths, target)
    argv = proposed["command"]
    assert argv[argv.index("--bin") + 1] == "marketforge-merge"
    assert proposed["destination"] == str(paths.bin_dir / "marketforge-merge")
    assert target.smoke == ("--help",)


@pytest.mark.parametrize("target", ["live", "diagnostic", "unknown"])
def test_rejects_unapproved_target(target: str) -> None:
    with pytest.raises(MarketForgeError):
        select(target)


@pytest.mark.parametrize("jobs", ["0", "-1"])
def test_cli_jobs_positive(jobs: str) -> None:
    with pytest.raises(SystemExit):
        build_parser().parse_args(["engine", "build", "normalize", "--jobs", jobs])


def test_install_is_independent_and_verified(fake: Any) -> None:
    paths, artifact = fake
    paths.bin_dir.mkdir()
    (paths.bin_dir / "mf").write_text("unrelated launcher")
    entry = build(paths, TARGETS["normalize"])
    destination = resolve(paths)
    assert destination.stat().st_ino != artifact.stat().st_ino
    assert destination.stat().st_mode & 0o777 == 0o755
    assert checksum(destination) == entry["sha256"]
    assert inventory(paths)["targets"][0]["status"] == "verified"
    assert (paths.bin_dir / "mf").read_text() == "unrelated launcher"
    destination.write_text("modified")
    assert inventory(paths)["targets"][0]["status"] == "checksum_mismatch"


@pytest.mark.parametrize("mode", ["fail", "missing", "ambiguous", "version-failure"])
def test_failed_build_preserves_old_bytes(
    fake: Any, monkeypatch: pytest.MonkeyPatch, mode: str
) -> None:
    paths, _ = fake
    build(paths, TARGETS["normalize"])
    old = resolve(paths).read_bytes()
    monkeypatch.setenv("FAKE_MODE", mode)
    with pytest.raises(MarketForgeError):
        build(paths, TARGETS["normalize"])
    assert resolve(paths).read_bytes() == old


def test_smoke_failure_and_competing_publisher(fake: Any) -> None:
    paths, artifact = fake
    build(paths, TARGETS["normalize"])
    old = resolve(paths).read_bytes()
    artifact.write_text("#!/bin/sh\nexit 1\n")
    with pytest.raises(MarketForgeError, match="smoke"):
        build(paths, TARGETS["normalize"])
    assert resolve(paths).read_bytes() == old
    lock = acquire_file_lock(paths.root / ".marketforge-engine.lock")
    try:
        with pytest.raises(MarketForgeError, match="Another"):
            build(paths, TARGETS["normalize"])
    finally:
        lock.close()


def test_metadata_recovery_and_status_does_not_execute(fake: Any) -> None:
    paths, _ = fake
    build(paths, TARGETS["normalize"])
    manifest = paths.bin_dir / "manifest.json"
    manifest.write_text("{")
    assert inventory(paths)["targets"][0]["status"] == "malformed_manifest"
    build(paths, TARGETS["normalize"])
    assert inventory(paths)["targets"][0]["status"] == "verified"
    resolve(paths).chmod(0o644)
    assert inventory(paths)["targets"][0]["status"] == "not_executable"
    manifest.unlink()
    assert inventory(paths)["manifest_status"] == "missing_manifest"


def test_foreign_target_and_symlink_destinations(
    fake: Any, monkeypatch: pytest.MonkeyPatch
) -> None:
    paths, artifact = fake
    monkeypatch.setenv("CARGO_BUILD_TARGET", "aarch64-apple-darwin")
    with pytest.raises(MarketForgeError, match="incompatible"):
        build(paths, TARGETS["normalize"])
    monkeypatch.delenv("CARGO_BUILD_TARGET")
    paths.bin_dir.mkdir()
    (paths.bin_dir / "marketforge-normalize").symlink_to(artifact)
    with pytest.raises(MarketForgeError, match="Unsafe"):
        build(paths, TARGETS["normalize"])


def test_bounded_supervision_reaps_only_owned_children(tmp_path: Path) -> None:
    import subprocess
    import sys

    from forge.historical.engine.managed import supervised

    unrelated = subprocess.Popen(
        [sys.executable, "-c", "import time; time.sleep(10)"], start_new_session=True
    )
    try:
        with pytest.raises(MarketForgeError, match="timed out"):
            supervised(
                [sys.executable, "-c", "import time; time.sleep(10)"], cwd=tmp_path, timeout=0.05
            )
        assert unrelated.poll() is None
    finally:
        unrelated.terminate()
        unrelated.wait(timeout=5)


@pytest.mark.parametrize("relative", [False, True])
def test_foreign_target_from_effective_cargo_home_is_refused_before_build(
    fake: Any, monkeypatch: pytest.MonkeyPatch, relative: bool
) -> None:
    paths, artifact = fake
    cargo_home = paths.root / "engine" / "alternate"
    cargo_home.mkdir()
    monkeypatch.setenv("CARGO_HOME", "alternate" if relative else str(cargo_home))
    (cargo_home / "config.toml").write_text('[build]\ntarget = "aarch64-apple-darwin"')
    with pytest.raises(MarketForgeError, match="incompatible"):
        build(paths, TARGETS["normalize"])
    assert not artifact.with_suffix(".json").exists()
    assert not paths.bin_dir.exists()


@pytest.mark.parametrize("configured_by", ["RUSTC", "CARGO_BUILD_RUSTC", "config"])
def test_compiler_probe_and_cargo_use_the_same_native_target(
    fake: Any, monkeypatch: pytest.MonkeyPatch, configured_by: str
) -> None:
    paths, artifact = fake
    # Global config outside CARGO_HOME must not override this project.
    home_config = Path.home() / ".cargo"
    home_config.mkdir(parents=True)
    (home_config / "config").write_text('[build]\ntarget = "another-host"')
    compiler = paths.root / "tools" / "selected"
    compiler.parent.mkdir()
    compiler.write_text(
        "#!/bin/sh\nprintf '%s\\n' 'rustc selected' 'host: x86_64-unknown-linux-gnu'\n"
    )
    compiler.chmod(0o755)
    local = paths.root / ".cargo"
    local.mkdir()
    if configured_by == "config":
        (local / "config.toml").write_text('[build]\nrustc = "tools/selected"')
    else:
        (local / "config.toml").write_text('[build]\nrustc = "missing"')
        monkeypatch.setenv(configured_by, "../tools/selected")
    entry = build(paths, TARGETS["normalize"], offline=True, jobs=1)
    called = json.loads(artifact.with_suffix(".json").read_text())
    argv = called["argv"]
    assert argv.count("--target") == 1
    assert argv[argv.index("--target") + 1] == "x86_64-unknown-linux-gnu"
    assert Path(called["compiler"]).samefile(compiler)
    assert entry["rustc"] == "rustc selected\nhost: x86_64-unknown-linux-gnu"
    assert entry["effective_target"] == entry["host"] == "x86_64-unknown-linux-gnu"


@pytest.mark.parametrize("host", ["", "host: ", "host: one\nhost: two"])
def test_invalid_compiler_host_never_reaches_cargo(
    fake: Any, monkeypatch: pytest.MonkeyPatch, host: str
) -> None:
    paths, artifact = fake
    compiler = paths.root / "invalid"
    compiler.write_text(f"#!/bin/sh\nprintf '%s\\n' 'rustc invalid' '{host}'\n")
    compiler.chmod(0o755)
    monkeypatch.setenv("RUSTC", str(compiler))
    with pytest.raises(MarketForgeError, match="Rust host"):
        build(paths, TARGETS["normalize"])
    assert not artifact.with_suffix(".json").exists()


def test_config_precedence_and_missing_compiler(fake: Any, monkeypatch: pytest.MonkeyPatch) -> None:
    paths, artifact = fake
    local = paths.root / "engine" / ".cargo"
    local.mkdir()
    (local / "config").write_text('[build]\ntarget = "x86_64-unknown-linux-gnu"')
    (local / "config.toml").write_text('[build]\ntarget = "another-host"')
    entry = build(paths, TARGETS["normalize"])
    assert entry["effective_target"] == "x86_64-unknown-linux-gnu"
    artifact.with_suffix(".json").unlink()
    monkeypatch.setenv("RUSTC", "absent-test-compiler")
    proposed = plan(paths, TARGETS["normalize"])
    assert proposed["missing_prerequisites"] == ["absent-test-compiler"]
    with pytest.raises(MarketForgeError, match="Missing build prerequisites"):
        build(paths, TARGETS["normalize"])
    assert not artifact.with_suffix(".json").exists()
    assert resolve(paths).read_bytes() == artifact.read_bytes()


@pytest.mark.parametrize("contents", ["[build", "build = 1", "build.rustc = 42"])
def test_invalid_build_config_fails_before_invoking_cargo(fake: Any, contents: str) -> None:
    paths, artifact = fake
    local = paths.root / ".cargo"
    local.mkdir()
    (local / "config.toml").write_text(contents)
    with pytest.raises(MarketForgeError, match="Cargo"):
        build(paths, TARGETS["normalize"])
    assert not artifact.with_suffix(".json").exists()
