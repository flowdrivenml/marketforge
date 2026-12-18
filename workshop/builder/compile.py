"""Materialize a standalone local Cargo workspace for the selected composition."""

import hashlib
import json
import logging
import os
import stat
import tomllib
from collections.abc import Callable
from pathlib import Path
from typing import Literal

import tomlkit
from pydantic import Field

from workshop.builder import cpu as host_cpu
from workshop.builder.depth import Depth, DepthPair
from workshop.builder.generate import emit
from workshop.builder.generate_depth import emit_depth
from workshop.builder.generate_paper import PaperRobot, emit_paper
from workshop.builder.inputs import ROOT, file_digest
from workshop.builder.plan import Trades
from workshop.conformance import processes
from workshop.registry.catalog import Record, digest

Profile = Literal["release", "thin-lto", "x86-64-v2"]


def _settings(profile: Profile) -> dict[str, dict[str, str]]:
    if profile in ("release", "x86-64-v2"):
        return {}
    if profile == "thin-lto":
        return {"release": {"lto": "thin"}}
    raise ValueError(f"Unknown compiler profile: {profile!r}")


BINARY = "generated-trades"
_TOOL_TIMEOUT = 600
_CRATES = (
    "sdk",
    "numerical",
    "conversion",
    "trades",
    "websocket",
    "exchanges",
    "heartbeat",
    "subscription",
)
_DIRECT: dict[str, dict[str, list[str]]] = {
    "marketforge-sdk": {},
    "marketforge-exchanges": {},
    "marketforge-numerical": {},
    "marketforge-heartbeat": {},
    "marketforge-subscription": {},
    "marketforge-websocket": {},
    "marketforge-trades": {"features": ["normalize"]},
    "thiserror": {},
    "tokio": {"features": ["rt", "net", "io-util", "time", "sync", "macros"]},
}


def _local(path: Path) -> bytes:
    if path.resolve() != ROOT / path or not path.is_file():
        raise ValueError(f"Expected a local source file: {path}")
    return path.read_bytes()


def sources(spec: Trades | Depth | DepthPair | PaperRobot) -> dict[str, bytes]:
    """Project the production sections only. Reject new build inputs until supported."""
    packages: dict[str, dict[str, list[str]]] = dict(_DIRECT)
    features: dict[str, list[str]] = {}
    if isinstance(spec, PaperRobot):
        files = {
            "src/main.rs": emit_paper(spec).encode(),
            "src/paper_command.rs": _local(Path("workshop/builder/paper_command.rs")),
            "workshop/components/parsing/workload.rs": _local(
                Path("workshop/components/parsing/workload.rs")
            ),
        }
        modules = []
        # The optional causal conversion feature declares exchanges, but it
        # is deliberately absent from the resolved paper dependency graph.
        crates = ["sdk", "numerical", "conversion", "exchanges", "execution"]
        packages = {"marketforge-execution": {"features": ["paper"]}, "serde": {}, "serde_json": {}}
    elif isinstance(spec, (Depth, DepthPair)):
        files = {"src/main.rs": emit_depth(spec).encode()}
        if isinstance(spec, DepthPair) or spec.placement == "writer":
            files["src/diagnostics.rs"] = _local(Path("workshop/builder/diagnostics.rs"))
        if isinstance(spec, DepthPair):
            spec = spec.ordinary
        modules = ["live_depth.rs", "session.rs"]
        del packages["marketforge-trades"]
        packages.update({"serde_json": {}, "futures-util": {}})
        crates = [c for c in _CRATES if c != "trades"]
        additions = ["books", "depth", "depth-decoding", "integrity"]
        if spec.snapshot:
            additions.extend(["http", "recovery"])
            modules.append("allowance.rs")
        for component in additions:
            packages["marketforge-" + component] = {}
        crates.extend(additions)
        if spec.analytics != "none":
            crates.append("book-analytics")
            packages["marketforge-book-analytics"] = {"features": ["decoding"]}
        features = {"default": ["live-depth"] if spec.snapshot else [], "live-depth": []}
    else:
        crates = list(_CRATES)
        modules = ["live_trades.rs", "session.rs"]
        files = {
            "src/main.rs": emit(spec).encode(),
            "src/diagnostics.rs": _local(Path("workshop/builder/diagnostics.rs")),
        }
    for name in modules:
        files[f"src/{name}"] = _local(Path("engine/src/live") / name)
    direct = {k: {"workspace": True, **v} for k, v in packages.items()}
    dependencies = set(direct)
    workspace = tomllib.loads(_local(Path("Cargo.toml")).decode())["workspace"]
    declarations = workspace["dependencies"]
    roots: list[str] = []
    for component in crates:
        name = f"marketforge-{component}"
        root = Path(declarations[name]["path"])
        if root.parts[:1] != ("workshop",) or (root / "build.rs").exists():
            raise ValueError(f"Unsupported package root or build script: {root}")
        roots.append(str(root))
        path = root / "Cargo.toml"
        manifest = tomllib.loads(_local(path).decode())
        if component == "execution":
            # Project the library only. Its standalone, configurable CLI
            # must never become another binary in this static composition.
            manifest.pop("bin", None)
        if (
            set(manifest)
            - {
                "package",
                "features",
                "dependencies",
                "dev-dependencies",
                "bench",
                "test",
                "example",
            }
            or manifest["package"]["name"] != name
        ):
            raise ValueError(f"Unsupported production inputs: {path}")
        for key in ("dev-dependencies", "bench", "test", "example"):
            manifest.pop(key, None)
        files[str(path)] = tomlkit.dumps(manifest).encode()
        dependencies.update(
            name
            for name, dep in manifest.get("dependencies", {}).items()
            if isinstance(dep, dict) and "workspace" in dep
        )
        for source in sorted((root / "src").rglob("*.rs")):
            if component == "execution" and source.name == "paper_main.rs":
                continue
            files[str(source)] = _local(source)
    files["Cargo.toml"] = tomlkit.dumps(
        {
            "package": {
                "name": _binary(files),
                "version": "0.1.0",
                "edition": "2024",
                "publish": False,
            },
            **({"features": features} if features else {}),
            "dependencies": direct,
            "workspace": {
                "resolver": "3",
                "members": roots,
                "dependencies": {k: declarations[k] for k in sorted(dependencies)},
            },
        }
    ).encode()
    return files


def profile_sources(
    spec: Trades | Depth | DepthPair | PaperRobot, profile: Profile
) -> dict[str, bytes]:
    settings = _settings(profile)
    files = sources(spec)
    if settings:
        files["Cargo.toml"] += tomlkit.dumps({"profile": settings}).encode()
    return files


def fingerprints(files: dict[str, bytes]) -> dict[str, str]:
    return {path: hashlib.sha256(data).hexdigest() for path, data in files.items()}


def _environment(root: Path) -> dict[str, str]:
    home = Path.home()
    cargo = Path(os.environ.get("CARGO_HOME", home / ".cargo")).resolve()
    for folder in (cargo, *(d / ".cargo" for d in (root, *root.parents))):
        if any((folder / f).exists() for f in ("config", "config.toml")):
            raise ValueError("Generated builds require an isolated Cargo configuration")
    env = {
        "HOME": str(home),
        "CARGO_HOME": str(cargo),
        "PATH": "/usr/bin:/bin",
        "CC": "/usr/bin/cc",
        "CXX": "/usr/bin/g++",
        "AR": "/usr/bin/ar",
        "CARGO_NET_OFFLINE": "true",
        "TMPDIR": str(cargo),
        "LC_ALL": "C",
    }
    # Use rustup only for discovery. Native build scripts and the linker must
    # never find a different cc, ld or ar through a user installation directory.
    for name in ("cargo", "rustc"):
        tool = processes.run(
            [home / ".cargo/bin/rustup", "which", name],
            cwd=root,
            env=env,
            check=True,
            timeout=10,
        )
        env[name.upper()] = tool.stdout.strip()
    return env


def _output(root: Path, tool: str, *args: str) -> str:
    env = _environment(root)
    command = (env.get(tool.upper(), tool), *args)
    result = processes.run(command, env=env, cwd=root, timeout=_TOOL_TIMEOUT, check=True)
    if tool == "cargo" and args[0] == "build":
        logging.getLogger(__name__).debug("%s", result.stderr)
    return result.stdout.strip()


class Compiler(Record):
    rustc: str
    cargo: str
    target: str
    tools: dict[str, str]
    environment: str
    profile: Profile = "release"

    cpu: host_cpu.Cpu | None = Field(default=None, exclude_if=lambda value: value is None)

    @classmethod
    def host(cls, root: Path, profile: Profile = "release") -> "Compiler":
        rustc = _output(root, "rustc", "-Vv")
        (target,) = (s.removeprefix("host: ") for s in rustc.splitlines() if s.startswith("host: "))
        env = _environment(root)
        requirement = None
        if profile == "x86-64-v2":
            cfg = _output(root, "rustc", "--print", "cfg", "--target", target, host_cpu.FLAG)
            requirement = host_cpu.requirements(target, cfg)
            host_cpu.preflight(requirement)
        tools = {name: file_digest(env[name.upper()]) for name in ("cargo", "rustc")}
        for tool in ("cc", "g++", "ld", "ar", "as", "cmake", "make"):
            tools[tool] = file_digest(Path("/usr/bin") / tool)
        for helper in ("collect2", "cc1"):
            tools[helper] = file_digest(_output(root, "cc", f"-print-prog-name={helper}"))
        # This rustc's host linker driver invokes the bundled gcc-ld shim
        # and rust-lld. Record both alongside the native toolchain.
        bindir = Path(_output(root, "rustc", "--print", "target-libdir")).parent / "bin"
        tools["ld.lld"] = file_digest(bindir / "gcc-ld/ld.lld")
        tools["rust-lld"] = file_digest(bindir / "rust-lld")
        return cls(
            rustc=rustc,
            cargo=_output(root, "cargo", "-Vv"),
            target=target,
            tools=tools,
            environment=digest(env),
            profile=profile,
            cpu=requirement,
        )


def _binary(files: dict[str, bytes] | dict[str, str]) -> str:
    if "src/paper_command.rs" in files:
        return "generated-paper"
    return "generated-depth" if "src/live_depth.rs" in files else BINARY


class Recipe(Record):
    @property
    def binary(self) -> str:
        return _binary(self.files)

    compiler: Compiler
    files: dict[str, str]
    graph: tuple[str, ...]

    @property
    def identity(self) -> str:
        return digest(self.model_dump())


def _pins(path: Path) -> set[tuple[str, str, str, str]]:
    return {
        (p["name"], p["version"], p["source"], p["checksum"])
        for p in tomllib.loads(path.read_text())["package"]
        if "source" in p
    }


def workspace_files(root: Path) -> set[str]:
    """Inventory regular files without following aliases into other build trees."""
    if root.resolve() != root.absolute():
        raise ValueError("Invalid generated workspace")
    files: set[str] = set()
    for path in root.rglob("*"):
        info = path.lstat()
        if stat.S_ISDIR(info.st_mode):
            continue
        if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1:
            raise ValueError(f"Invalid generated workspace member: {path}")
        files.add(str(path.relative_to(root)))
    return files


def _tree(root: Path, binary: str, target: str, *, locked: bool) -> str:
    return _output(
        root,
        "cargo",
        "tree",
        "--offline",
        "--target",
        target,
        "-p",
        binary,
        "-e",
        "normal,build",
        "--prefix",
        "none",
        "--format",
        "{p} {f}",
        *(("--locked",) if locked else ()),
    )


def _graph(root: Path, binary: str, target: str) -> tuple[str, ...]:
    graph = _tree(root, binary, target, locked=True).replace(str(root), ".")
    return tuple(graph.splitlines())


def prepare(
    root: Path, spec: Trades | Depth | DepthPair | PaperRobot, *, profile: Profile = "release"
) -> Recipe:
    root = Path(os.path.abspath(root))
    files = profile_sources(spec, profile)
    # Cargo auto-discovers files such as build.rs even without a manifest entry.
    if workspace_files(root) - {*files, "Cargo.lock"}:
        raise ValueError("Unexpected files in generated workspace")
    for name, contents in files.items():
        dest = root / name
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_bytes(contents)
    compiler = Compiler.host(root, profile)
    lock = root / "Cargo.lock"
    lock.write_bytes(_local(Path("Cargo.lock")))
    # Prune unrelated workspace members while retaining existing dependency pins.
    _tree(root, _binary(files), compiler.target, locked=False)
    if not _pins(lock) <= _pins(ROOT / "Cargo.lock"):
        raise ValueError("Generated dependency outside the workspace lock")
    return Recipe(
        compiler=compiler,
        files={**fingerprints(files), "Cargo.lock": file_digest(lock)},
        graph=_graph(root, _binary(files), compiler.target),
    )


def compile_release(root: Path, recipe: Recipe, cache: Path) -> Path:
    return compile_target(root, recipe, cache, None)


def verify_inputs(root: Path, recipe: Recipe) -> None:
    """Check all build inputs before compilation or experimental cache reuse."""
    root = Path(os.path.abspath(root))
    manifest = root / "Cargo.toml"
    settings = _settings(recipe.compiler.profile)
    if workspace_files(root) != recipe.files.keys():
        raise ValueError("Generated workspace differs from recipe")
    if (
        file_digest(manifest) != recipe.files["Cargo.toml"]
        or tomllib.loads(manifest.read_text()).get("profile", {}) != settings
    ):
        raise ValueError("Manifest conflicts with compiler profile")
    target = recipe.compiler.target
    if any(file_digest(root / path) != sha for path, sha in recipe.files.items()):
        raise ValueError("Generated source or lock differs from recipe")
    if recipe.compiler != Compiler.host(root, recipe.compiler.profile):
        raise ValueError("CPU or compiler contract changed before compilation")
    if recipe.graph != _graph(root, recipe.binary, target):
        raise ValueError("Resolved dependency graph differs from recipe")


Pgo = Literal["generate"] | Path | None


def build_args(recipe: Recipe, cache: Path, pgo: Pgo, *, verbose: bool) -> tuple[str, ...]:
    target = recipe.compiler.target
    flags: tuple[str, ...] = ()
    if recipe.compiler.profile == "x86-64-v2":
        if recipe.compiler.cpu is None:
            raise ValueError("Missing CPU compiler contract")
        flags = ("--config", f'target.{target}.rustflags=["{recipe.compiler.cpu.flag}"]')
    elif recipe.compiler.cpu is not None:
        raise ValueError("Portable compiler profile conflicts with CPU contract")
    if pgo is not None:
        if recipe.compiler.profile != "release":
            raise ValueError("PGO requires the portable release baseline")
        flag = (
            "-Cprofile-generate"
            if pgo == "generate"
            else f"-Cprofile-use={pgo.resolve(strict=True)}"
        )
        flags = ("--config", f"target.{target}.rustflags={json.dumps([flag])}")
    return (
        "build",
        *flags,
        *(("--verbose",) if verbose else ()),
        "--offline",
        "--locked",
        "--release",
        "-p",
        recipe.binary,
        "--target",
        target,
        "--target-dir",
        str(cache),
        "--jobs",
        "1",
    )


def compile_target(
    root: Path,
    recipe: Recipe,
    cache: Path,
    pgo: Pgo,
    *,
    capture: Callable[[tuple[str, ...], str, str], None] | None = None,
) -> Path:
    """Keep target-only LLVM flags out of host build scripts and ordinary builds."""
    root = Path(os.path.abspath(root))
    cache = cache.absolute()
    verify_inputs(root, recipe)
    verbose = capture is not None or logging.getLogger(__name__).isEnabledFor(logging.DEBUG)
    args = build_args(recipe, cache, pgo, verbose=verbose)
    if capture is None:
        _output(root, "cargo", *args)
    else:
        env = _environment(root)
        command = (env["CARGO"], *args, "--message-format=json")
        result = processes.run(command, env=env, cwd=root, timeout=_TOOL_TIMEOUT, check=True)
        capture(command, result.stderr, result.stdout)
    return cache / recipe.compiler.target / "release" / recipe.binary
