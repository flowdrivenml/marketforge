"""Retain and check the actual Cargo and rustc arguments for isolated experiments."""

import json
import re
import shlex
import shutil
from pathlib import Path
from tempfile import TemporaryDirectory
from typing import Literal

from workshop.builder import artifact, compile
from workshop.conformance.evidence import Sha256, canonical
from workshop.conformance.sources import LoadedSource, file_digest
from workshop.registry.catalog import Record

SOURCE = LoadedSource(__file__)


class Unit(Record):
    """Independent Cargo compiler-artifact message for a single cold Rust unit."""

    package: str
    name: str
    kind: Literal["lib", "proc-macro", "bin", "custom-build"]
    source: str
    outputs: tuple[str, ...]
    runs_build_script: bool


def units(root: Path, stdout: str) -> tuple[Unit, ...]:
    collected: list[Unit] = []
    messages = [json.loads(line) for line in stdout.splitlines()]
    scripts = {m["package_id"] for m in messages if m["reason"] == "build-script-executed"}
    for message in messages:
        if message["reason"] != "compiler-artifact":
            continue
        if message["fresh"] is not False:
            raise ValueError("Expected a complete cold build")
        target = message["target"]
        (kind,) = target["kind"]
        source = Path(target["src_path"])
        collected.append(
            Unit(
                package=message["package_id"].rsplit("#", 1)[-1],
                name=target["name"],
                kind=kind,
                source=str(source.relative_to(root) if source.is_relative_to(root) else source),
                outputs=tuple(message["filenames"]),
                runs_build_script=message["package_id"] in scripts,
            )
        )
    return tuple(collected)


class Commands(Record):
    recipe: Sha256
    executable: Sha256
    cargo: tuple[str, ...]
    rustc: tuple[tuple[str, ...], ...]
    units: tuple[Unit, ...]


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


def _codegen(cmd: tuple[str, ...], *, target: bool, kind: str, thin: bool, pgo: compile.Pgo) -> str:
    """Check all optimizer settings, including implicit release defaults."""
    flags = _values(cmd, "-C") + [s[2:] for s in cmd if s.startswith("-C") and s != "-C"]
    metadata = [s for s in flags if re.fullmatch("metadata=[0-9a-f]{16}", s)]
    suffix = [s for s in flags if re.fullmatch("extra-filename=-[0-9a-f]{16}", s)]
    expected = ["strip=debuginfo", *metadata, *suffix]
    if target:
        expected.append("opt-level=3")
        expected.append(
            ("lto=thin" if kind == "bin" else "linker-plugin-lto") if thin else "embed-bitcode=no"
        )
        if pgo is not None:
            expected.append(
                "profile-generate"
                if pgo == "generate"
                else f"profile-use={pgo.resolve(strict=True)}"
            )
    else:
        expected.extend(("debug-assertions=off", "embed-bitcode=no"))
        if kind == "proc-macro":
            expected.append("prefer-dynamic")
    if (
        len(metadata) != 1
        or len(suffix) != 1
        or sorted(flags) != sorted(expected)
        or any(
            s.startswith(
                ("--codegen", "--target=", "--extern=", "--crate-type=", "-Z", "-O", "-g", "@")
            )
            for s in cmd
        )
    ):
        raise ValueError("Unexpected experimental code generation flags")
    return suffix[0].removeprefix("extra-filename=")


def _externs(
    cmd: tuple[str, ...],
    unit: Unit,
    target: bool,
    products: dict[str, tuple[Unit, bool]],
    referenced: set[tuple[str, ...]],
) -> None:
    seen: set[str] = set()
    for arg in _values(cmd, "--extern"):
        alias, _, path = arg.partition("=")
        if not alias or alias in seen:
            raise ValueError("Repeated external dependency")
        seen.add(alias)
        if arg == "proc_macro" and unit.kind == "proc-macro":
            continue
        if path not in products:
            raise ValueError("Missing compiled dependency")
        dependency, compiled_target = products[path]
        if target != compiled_target and not (target and dependency.kind == "proc-macro"):
            raise ValueError("Wrong host or target dependency")
        referenced.add(dependency.outputs)


def check(commands: Commands, recipe: compile.Recipe, pgo: compile.Pgo) -> None:
    """Reconcile the locked package graph, Cargo outputs and host/target compiler commands."""
    (directory,) = _values(commands.cargo, "--target-dir")
    root = Path(directory)
    args = compile.build_args(recipe, root, pgo, verbose=True)
    if (
        not root.is_absolute()
        or commands.recipe != recipe.identity
        or commands.cargo[1:] != (*args, "--message-format=json")
        or file_digest(commands.cargo[0]) != recipe.compiler.tools["cargo"]
    ):
        raise ValueError("Invalid experimental Cargo invocation")
    compilers = {cmd[0] for cmd in commands.rustc if cmd}
    if len(compilers) != 1 or file_digest(compilers.pop()) != recipe.compiler.tools["rustc"]:
        raise ValueError("Unexpected rustc")
    packages = {
        name + "@" + version.removeprefix("v")
        for name, version, *_ in (line.split() for line in recipe.graph)
    }
    scripts = {unit.package for unit in commands.units if unit.kind == "custom-build"}
    if (
        not packages
        or packages != {unit.package for unit in commands.units if unit.kind != "custom-build"}
        or len(commands.rustc) != len(commands.units)
    ):
        raise ValueError("Incomplete compiler evidence")
    seen: set[tuple[str, str, bool]] = set()
    products: dict[str, tuple[Unit, bool]] = {}
    referenced: set[tuple[str, ...]] = set()
    for unit, cmd in zip(commands.units, commands.rustc, strict=True):
        crate = unit.name.replace("-", "_")
        kind = "bin" if unit.kind == "custom-build" else unit.kind
        targets = _values(cmd, "--target")
        target = bool(targets)
        key = unit.package, unit.kind, target
        if (
            unit.package not in packages
            or unit.runs_build_script != (unit.package in scripts)
            or key in seen
            or _values(cmd, "--crate-name") != [crate]
            or _values(cmd, "--crate-type") != [kind]
            or unit.source not in cmd
            or targets not in ([], [recipe.compiler.target])
            or target
            and unit.kind in ("custom-build", "proc-macro")
            or unit.kind == "bin"
            and (not target or unit.name != recipe.binary or unit.source != "src/main.rs")
        ):
            raise ValueError("Unexpected or duplicate compilation unit")
        seen.add(key)
        suffix = _codegen(
            cmd, target=target, kind=kind, thin=recipe.compiler.profile == "thin-lto", pgo=pgo
        )
        _externs(cmd, unit, target, products, referenced)
        release = (root / recipe.compiler.target if target else root) / "release"
        folder = release / "deps"
        if unit.kind == "custom-build":
            folder = release / "build" / (unit.package.split("@")[0] + suffix)
            outputs = {str(folder / unit.name)}
        elif unit.kind == "bin":
            outputs = {str(release / recipe.binary)}
        else:
            extensions = ("so",) if kind == "proc-macro" else ("rlib", "rmeta")
            outputs = {str(folder / f"lib{crate}{suffix}.{ext}") for ext in extensions}
            if outputs.intersection(products):
                raise ValueError("Repeated compiler output")
            products.update({path: (unit, target) for path in outputs})
        if _values(cmd, "--out-dir") != [str(folder)] or sorted(unit.outputs) != sorted(outputs):
            raise ValueError("Compiler output differs from Cargo artifact")
    if sum(u.kind == "bin" for u in commands.units) != 1 or referenced != {
        u.outputs for u in commands.units if u.kind in ("lib", "proc-macro")
    }:
        raise ValueError("Unlinked or missing compiler output")


def verify(directory: Path, recipe: compile.Recipe, pgo: compile.Pgo) -> Commands:
    if compile.workspace_files(directory) != {"commands.json", recipe.binary}:
        raise ValueError("Unexpected experimental build files")
    commands = Commands.model_validate_json((directory / "commands.json").read_bytes(), strict=True)
    if file_digest(directory / recipe.binary) != commands.executable:
        raise ValueError("Experimental executable changed")
    check(commands, recipe, pgo)
    return commands


def build(source: Path, recipe: compile.Recipe, directory: Path, pgo: compile.Pgo) -> Commands:
    """A fresh target records every crate. Warm reuse requires an independent pin."""
    if directory.resolve() != directory.absolute():
        raise ValueError("Unexpected experimental directory")
    if directory.exists():
        raise ValueError("Expected a fresh compiler output directory")
    directory.parent.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=directory.parent) as tmp:
        target = Path(tmp) / "target"
        stage = Path(tmp) / "receipt"
        stage.mkdir()
        captured: list[tuple[tuple[str, ...], str, str]] = []
        binary = compile.compile_target(
            source,
            recipe,
            target,
            pgo,
            capture=lambda cmd, log, out: captured.append((cmd, log, out)),
        )
        ((cargo, log, stdout),) = captured
        shutil.copy2(binary, stage / recipe.binary)
        commands = Commands(
            recipe=recipe.identity,
            executable=file_digest(binary),
            cargo=cargo,
            rustc=_invocations(log),
            units=units(source.absolute(), stdout),
        )
        (stage / "commands.json").write_text(canonical(commands.model_dump()))
        verify(stage, recipe, pgo)
        compile.verify_inputs(source, recipe)
        artifact.publish_new(stage, directory)
    return commands
