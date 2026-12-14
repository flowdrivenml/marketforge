"""Materialize a standalone local Cargo workspace for the selected composition."""

import hashlib
import os
import subprocess
import tomllib
from pathlib import Path

import tomlkit

from workshop.builder.generate import emit
from workshop.builder.inputs import ROOT, file_digest
from workshop.builder.plan import Trades
from workshop.registry.catalog import Record, digest

BINARY = "generated-trades"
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
_DIRECT = {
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
    if path.resolve() != ROOT / path:
        raise ValueError(f"Expected a local source file: {path}")
    return path.read_bytes()


def sources(spec: Trades) -> dict[str, bytes]:
    """Project the production sections only. Reject new build inputs until supported."""
    files = {"src/main.rs": emit(spec).encode()}
    for name in ("live_trades.rs", "session.rs"):
        files[f"src/{name}"] = _local(Path("engine/src/live") / name)
    direct = {k: {"workspace": True, **v} for k, v in _DIRECT.items()}
    dependencies = set(direct)
    workspace = tomllib.loads(_local(Path("Cargo.toml")).decode())["workspace"]
    declarations = workspace["dependencies"]
    roots: list[str] = []
    for component in _CRATES:
        name = f"marketforge-{component}"
        root = Path(declarations[name]["path"])
        if root.parts[:1] != ("workshop",) or (root / "build.rs").exists():
            raise ValueError(f"Unsupported package root or build script: {root}")
        roots.append(str(root))
        path = root / "Cargo.toml"
        manifest = tomllib.loads(_local(path).decode())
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
        dependencies.update(manifest.get("dependencies", {}))
        for source in sorted((root / "src").rglob("*.rs")):
            files[str(source)] = _local(source)
    files["Cargo.toml"] = tomlkit.dumps(
        {
            "package": {"name": BINARY, "version": "0.1.0", "edition": "2024", "publish": False},
            "dependencies": direct,
            "workspace": {
                "resolver": "3",
                "members": roots,
                "dependencies": {k: declarations[k] for k in sorted(dependencies)},
            },
        }
    ).encode()
    return files


def fingerprints(files: dict[str, bytes]) -> dict[str, str]:
    return {path: hashlib.sha256(data).hexdigest() for path, data in files.items()}


def _environment(root: Path) -> dict[str, str]:
    home = Path.home()
    cargo = Path(os.environ.get("CARGO_HOME", home / ".cargo")).resolve()
    for folder in (cargo, *(d / ".cargo" for d in (root, *root.parents))):
        if any((folder / f).exists() for f in ("config", "config.toml")):
            raise ValueError("Generated builds require an isolated Cargo configuration")
    return {
        "HOME": str(home),
        "CARGO_HOME": str(cargo),
        "PATH": f"{home}/.cargo/bin:/usr/bin:/bin",
        "CARGO_NET_OFFLINE": "true",
        "TMPDIR": str(cargo),
        "LC_ALL": "C",
    }


def _output(root: Path, *args: str) -> str:
    return subprocess.run(
        args,
        check=True,
        capture_output=True,
        text=True,
        timeout=600,
        env=_environment(root),
        cwd=root,
    ).stdout.strip()


class Compiler(Record):
    rustc: str
    cargo: str
    target: str
    tools: dict[str, str]
    environment: str
    profile: str = "release"

    @classmethod
    def host(cls, root: Path) -> "Compiler":
        rustc = _output(root, "rustc", "-Vv")
        (target,) = (s.removeprefix("host: ") for s in rustc.splitlines() if s.startswith("host: "))
        tools = {
            name: file_digest(_output(root, "rustup", "which", name)) for name in ("cargo", "rustc")
        }
        for tool in ("cc", "ld", "ar", "as", "cmake", "make"):
            tools[tool] = file_digest(Path("/usr/bin") / tool)
        return cls(
            rustc=rustc,
            cargo=_output(root, "cargo", "-Vv"),
            target=target,
            tools=tools,
            environment=digest(_environment(root)),
        )


class Recipe(Record):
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


def prepare(root: Path, spec: Trades) -> Recipe:
    files = sources(spec)
    for name, contents in files.items():
        dest = root / name
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_bytes(contents)
    compiler = Compiler.host(root)
    lock = root / "Cargo.lock"
    lock.write_bytes(_local(Path("Cargo.lock")))
    tree = (
        "cargo",
        "tree",
        "--offline",
        "--target",
        compiler.target,
        "-p",
        BINARY,
        "-e",
        "normal,build",
        "--prefix",
        "none",
        "--format",
        "{p} {f}",
    )
    # Prune unrelated workspace members while retaining existing dependency pins.
    _output(root, *tree)
    if not _pins(lock) <= _pins(ROOT / "Cargo.lock"):
        raise ValueError("Generated dependency outside the workspace lock")
    graph = _output(root, *tree, "--locked").replace(str(root), ".")
    return Recipe(
        compiler=compiler,
        files={**fingerprints(files), "Cargo.lock": file_digest(lock)},
        graph=tuple(graph.splitlines()),
    )


def compile_release(root: Path, recipe: Recipe, cache: Path) -> Path:
    target = recipe.compiler.target
    _output(
        root,
        "cargo",
        "build",
        "--offline",
        "--locked",
        "--release",
        "-p",
        BINARY,
        "--target",
        target,
        "--target-dir",
        str(cache),
        "--jobs",
        "4",
    )
    return cache / target / "release" / BINARY
