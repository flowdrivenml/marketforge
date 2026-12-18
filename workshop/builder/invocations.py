"""Retain and check the actual Cargo and rustc arguments for isolated experiments."""

import shlex
import shutil
from pathlib import Path
from tempfile import TemporaryDirectory

from workshop.builder import artifact, compile
from workshop.conformance.evidence import Sha256, canonical
from workshop.conformance.sources import LoadedSource, file_digest
from workshop.registry.catalog import Record

SOURCE = LoadedSource(__file__)


class Commands(Record):
    recipe: Sha256
    executable: Sha256
    cargo: tuple[str, ...]
    rustc: tuple[tuple[str, ...], ...]


def _invocations(stderr: str) -> tuple[tuple[str, ...], ...]:
    commands: list[tuple[str, ...]] = []
    for line in stderr.splitlines():
        stripped = line.strip()
        if stripped.startswith("Running `") and stripped.endswith("`"):
            command = tuple(shlex.split(stripped[9:-1]))
            if "--crate-name" in command:
                commands.append(command)
    return tuple(commands)


def _values(command: tuple[str, ...], key: str) -> list[str]:
    return [value for option, value in zip(command, command[1:], strict=False) if option == key]


def check(commands: Commands, recipe: compile.Recipe, pgo: compile.Pgo) -> None:
    """Check captured target codegen and exclusion of flags from host tools."""
    targets = _values(commands.cargo, "--target-dir")
    if len(targets) != 1 or not Path(targets[0]).is_absolute():
        raise ValueError("Invalid target directory")
    args = compile.build_args(recipe, Path(targets[0]), pgo, verbose=True)
    if (
        commands.recipe != recipe.identity
        or commands.cargo[1:] != args
        or file_digest(commands.cargo[0]) != recipe.compiler.tools["cargo"]
    ):
        raise ValueError("Invalid experimental Cargo invocation")
    expected = []
    if pgo is not None:
        expected = [
            "profile-generate" if pgo == "generate" else f"profile-use={pgo.resolve(strict=True)}"
        ]
    compilers = {cmd[0] for cmd in commands.rustc if cmd}
    if len(compilers) != 1 or file_digest(compilers.pop()) != recipe.compiler.tools["rustc"]:
        raise ValueError("Unexpected rustc")
    binary = recipe.binary.replace("-", "_")
    final = hosts = dependencies = 0
    for cmd in commands.rustc:
        crates = _values(cmd, "--crate-name")
        targets = _values(cmd, "--target")
        if len(crates) != 1 or targets not in ([], [recipe.compiler.target]):
            raise ValueError("Unexpected compilation unit")
        flags = _values(cmd, "-C") + [s[2:] for s in cmd if s.startswith("-C") and s != "-C"]
        profile = [f for f in flags if f.startswith(("profile-generate", "profile-use"))]
        if profile != (expected if targets else []) or any(
            flag.startswith(("target-cpu", "target-feature")) for flag in flags
        ):
            raise ValueError("Unexpected CPU or LLVM profiling flags")
        if not targets:
            hosts += 1
            continue
        if (
            "proc-macro" in _values(cmd, "--crate-type")
            or crates[0].startswith("build_script_")
            or [f for f in flags if f.startswith("opt-level=")] != ["opt-level=3"]
        ):
            raise ValueError("Invalid target or optimization level")
        if crates == [binary]:
            final += 1
            thin = recipe.compiler.profile == "thin-lto"
            if _values(cmd, "--crate-type") != ["bin"] or [
                f for f in flags if f.startswith("lto")
            ] != (["lto=thin"] if thin else []):
                raise ValueError("Invalid final profile")
        else:
            dependencies += 1
    if final != 1 or not hosts or not dependencies:
        raise ValueError("Incomplete compiler evidence")


def verify(directory: Path, recipe: compile.Recipe, pgo: compile.Pgo) -> Commands:
    if compile.workspace_files(directory) != {"commands.json", recipe.binary}:
        raise ValueError("Unexpected experimental build files")
    commands = Commands.model_validate_json((directory / "commands.json").read_bytes(), strict=True)
    if file_digest(directory / recipe.binary) != commands.executable:
        raise ValueError("Experimental executable changed")
    check(commands, recipe, pgo)
    return commands


def build(source: Path, recipe: compile.Recipe, directory: Path, pgo: compile.Pgo) -> Commands:
    """A fresh target records every crate. Reuse an entire checked result or refuse it."""
    if directory.resolve() != directory.absolute():
        raise ValueError("Unexpected experimental directory")
    if directory.exists():
        compile.verify_inputs(source, recipe)
        return verify(directory, recipe, pgo)
    directory.parent.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=directory.parent) as tmp:
        target = Path(tmp) / "target"
        stage = Path(tmp) / "receipt"
        stage.mkdir()
        captured: list[tuple[tuple[str, ...], str]] = []
        binary = compile.compile_target(
            source, recipe, target, pgo, capture=lambda cmd, log: captured.append((cmd, log))
        )
        ((cargo, log),) = captured
        shutil.copy2(binary, stage / recipe.binary)
        commands = Commands(
            recipe=recipe.identity,
            executable=file_digest(binary),
            cargo=cargo,
            rustc=_invocations(log),
        )
        (stage / "commands.json").write_text(canonical(commands.model_dump()))
        verify(stage, recipe, pgo)
        compile.verify_inputs(source, recipe)
        artifact.publish_new(stage, directory)
    return commands
