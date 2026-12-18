"""Explicit, non-executing imports and staged creation of multi-file Lab projects."""

import hashlib
import json
import os
import re
import time
import tomllib
from contextlib import ExitStack
from dataclasses import dataclass
from itertools import islice
from pathlib import Path
from uuid import uuid4

from pydantic import Field

from forge.lab import projects
from forge.lab.projects.templates import check_size, clean_notebook, plain_descriptor, read_source
from forge.lab.tracking import files
from forge.shared import templates
from forge.shared.errors import MarketForgeError
from forge.shared.paths import ProjectPaths

_CATEGORY = "research/projects"
_ALLOWED = re.compile(
    r"(?:README\.md|(?:notebooks|templates)/[\w-]+\.ipynb|src/[\w-]+\.py|config/[\w-]+\.example\.toml)",
    re.ASCII,
)


class Bundle(templates.Template):
    sources: dict[str, bytes] = Field(exclude=True, repr=False)


@dataclass(frozen=True)
class Preview:
    directory: Path
    reference: str
    fingerprint: str
    preview: str
    files: tuple[str, ...]
    project: projects.Project | None
    parameters: dict[str, templates.Scalar]
    dependencies: dict[str, object]


def _root(paths: ProjectPaths) -> Path:
    return paths.root / "workspace/templates" / _CATEGORY


def validate(item: Bundle) -> dict[str, bytes]:
    return _validate(item.sources)


def _contents(root: Path, names: list[str], *, clean: bool = True) -> dict[str, bytes]:
    if not 1 <= len(names) <= 64 or len({name.casefold() for name in names}) != len(names):
        raise MarketForgeError("Choose 1 to 64 distinct project files.")
    result: dict[str, bytes] = {}
    budget = 16 * 1024 * 1024
    for name in sorted(names):
        if not _ALLOWED.fullmatch(name):
            raise MarketForgeError(
                "Unsupported project file. Select notebooks, helpers, example config or README.md."
            )
        data = read_source(root / name)
        budget -= len(data)
        if budget < 0:
            raise MarketForgeError("Project template exceeds 16 MiB.")
        result[name] = data
    return _validate(result) if clean else result


def _validate(sources: dict[str, bytes]) -> dict[str, bytes]:
    result: dict[str, bytes] = {}
    budget = 16 * 1024 * 1024
    for name, data in sources.items():
        try:
            if name.endswith(".ipynb"):
                if name.startswith("templates/"):
                    plain_descriptor(Path(name).stem)
                doc = clean_notebook(data)
                data = json.dumps(doc, sort_keys=True, allow_nan=False).encode()
                check_size(data)
            elif name.endswith(".toml"):
                tomllib.loads(data.decode())
            else:
                data.decode()
        except (ValueError, RecursionError) as exc:
            raise MarketForgeError("Invalid project source or example config.") from exc
        budget -= len(data)
        if budget < 0:
            raise MarketForgeError("Project template exceeds 16 MiB.")
        result[name] = data
    return result


def _publish(parent: Path, name: str, content: dict[str, bytes]) -> None:
    with ExitStack() as stack:
        root = projects.open_directory(stack, parent, create=True)
        with files.stage(root) as (stage, folder):
            for path, data in content.items():
                with ExitStack() as child:
                    dest = folder
                    for part in Path(path).parts[:-1]:
                        if not files.occupied(dest, part):
                            os.mkdir(part, 0o700, dir_fd=dest)
                        dest = child.enter_context(files.directory(dest, part))
                    with files.create(dest, Path(path).name) as stream:
                        stream.write(data)
                    os.fsync(dest)
            os.fsync(folder)
            if not os.path.samestat(
                os.fstat(root), os.fstat(projects.open_directory(stack, parent))
            ) or not os.path.samestat(
                os.fstat(folder), os.stat(stage, dir_fd=root, follow_symlinks=False)
            ):
                raise MarketForgeError("Template destination changed.")
            files.commit(root, stage, name)


def create(paths: ProjectPaths, name: str, source: Path, include: list[str]) -> Path:
    """Import an explicit list. Never walk the user's research tree."""
    projects.validate_name(name)
    if len(name) > 96:
        raise MarketForgeError("Template name too long.")
    selected = _contents(source.absolute(), include)
    raw = f'schema_version = 1\n[template]\nname = "{name}"\ncategory = "{_CATEGORY}"\nversion = "1.0.0"\n'
    incoming = len(raw) + sum(map(len, selected.values()))
    for item in inventory(paths, incoming_bytes=incoming):
        if item.descriptor.template.name == name and item.descriptor.template.version == "1.0.0":
            raise MarketForgeError("Project template already exists.")
    _publish(
        _root(paths),
        name,
        {"template.toml": raw.encode(), **{"files/" + k: v for k, v in selected.items()}},
    )
    return _root(paths) / name


def _entries(folder: int) -> list[str]:
    with os.scandir(folder) as listing:
        names = sorted(e.name for e in islice(listing, 65))
    if len(names) > 64:
        raise MarketForgeError("Too many project template entries.")
    return names


def inventory(paths: ProjectPaths, *, incoming_bytes: int = 0) -> list[Bundle]:
    result: list[Bundle] = []
    budget = 32 * 1024 * 1024 - max(0, incoming_bytes)
    with ExitStack() as stack:
        try:
            parent = projects.open_directory(stack, _root(paths))
        except FileNotFoundError:
            return []
        entries = _entries(parent)
        if incoming_bytes and len(entries) >= 64:
            raise MarketForgeError("Too many project template entries.")
        for name in entries:
            if name.startswith("."):
                continue
            path = _root(paths) / name
            raw = read_source(path / "template.toml")
            try:
                meta = templates.Descriptor.model_validate(tomllib.loads(raw.decode()))
            except (ValueError, RecursionError) as exc:
                raise MarketForgeError("Invalid project template descriptor.") from exc
            if meta.template.category != _CATEGORY:
                raise MarketForgeError("Expected research/projects template.")
            names: list[str] = []
            with ExitStack() as child:
                root = projects.open_directory(child, path / "files")
                for entry in _entries(root):
                    if entry in {"src", "notebooks", "config", "templates"}:
                        with files.directory(root, entry) as sub:
                            names.extend(entry + "/" + item for item in _entries(sub))
                    else:
                        names.append(entry)
            sources = _contents(path / "files", names, clean=False)
            budget -= len(raw) + sum(map(len, sources.values()))
            if budget < 0:
                raise MarketForgeError("Project template inventory exceeds 32 MiB.")
            digest = hashlib.sha256(raw)
            for key, data in sources.items():
                digest.update(key.encode() + b"\x00" + hashlib.sha256(data).digest())
            result.append(
                Bundle(
                    scope="workspace",
                    descriptor=meta,
                    fingerprint=digest.hexdigest(),
                    sources=sources,
                )
            )
    return result


def generate(
    paths: ProjectPaths,
    name: str,
    reference: str,
    inputs: dict[str, object],
    confirm: str | None = None,
) -> Preview:
    projects.validate_name(name)
    item = templates.resolve(inventory(paths), reference)
    params = item.descriptor.resolve(inputs)
    directory = paths.root / "workspace/research" / name
    if any(p.name == name for p in projects.discover(paths).projects) or os.path.lexists(directory):
        raise MarketForgeError("Project destination already exists.")
    provenance = dict(template=item.reference, fingerprint=item.fingerprint, parameters=params)
    token = hashlib.sha256(
        json.dumps([str(directory), provenance], sort_keys=True).encode()
    ).hexdigest()
    project = None
    contents = validate(item)
    if confirm is not None:
        if confirm != token:
            raise MarketForgeError("Stale project preview. Preview again.")
        project = projects.Project(str(uuid4()), name, directory)
        contents["project.toml"] = projects.descriptor(project).encode()
        contents["generation.json"] = json.dumps(
            {**provenance, "created_ns": time.time_ns()}, sort_keys=True
        ).encode()
        _publish(directory.parent, name, contents)
    return Preview(
        directory,
        item.reference,
        item.fingerprint,
        token,
        tuple(sorted({*item.sources, "project.toml", "generation.json"})),
        project,
        params,
        item.descriptor.dependencies.model_dump(),
    )
