"""Publish and compare immutable declarations. Inventory can also inspect local ceilings."""

import os
import re
from contextlib import ExitStack
from itertools import islice
from typing import Any
from uuid import UUID

from forge.lab import Research, projects
from forge.lab.optimization import Comparison, StudyDefinition, compare
from forge.lab.tracking import files

_LIMIT = 4 * 1024 * 1024
_FILE = "definition.json"


def _current(project: Research) -> None:
    if projects.resolve(project.paths, project.project.id) != project.project:
        raise ValueError("Reopen the relocated project.")


def _unchanged(project: Research, parent: int) -> None:
    _current(project)
    with ExitStack() as stack:
        latest = projects.open_directory(stack, project.experiments / "studies")
        if not os.path.samestat(os.fstat(parent), os.fstat(latest)):
            raise ValueError("Study root changed.")


def reopen(project: Research, study_id: UUID, *, digest: str) -> StudyDefinition:
    """Verify a declaration against the caller's independently retained digest."""
    if type(study_id) is not UUID:
        raise ValueError("Expected a study UUID.")
    _current(project)
    name = str(study_id)
    with ExitStack() as stack:
        parent = projects.open_directory(stack, project.experiments / "studies")
        with files.directory(parent, name) as folder:
            with os.scandir(folder) as entries:
                names = [e.name for e in islice(entries, 65)]
                visible = {
                    name for name in names if not re.fullmatch(r"\.[0-9a-f-]{36}\.tmp", name)
                }
                if len(names) > 64 or visible not in ({_FILE}, {_FILE, "optuna"}):
                    raise ValueError("Expected one study definition.")
            if files.occupied(folder, "optuna"):
                with files.directory(folder, "optuna"):
                    pass
            with files.regular(folder, _FILE) as stream:
                raw = stream.read(_LIMIT + 1)
            if len(raw) > _LIMIT:
                raise ValueError("Oversized study definition.")
            saved = StudyDefinition.load(raw.decode())
            if (
                saved.study_id != study_id
                or str(saved.project_id) != project.project.id
                or saved.export().encode() != raw
                or saved.digest != digest
            ):
                raise ValueError("Study identity, content or digest mismatch.")
            _unchanged(project, parent)
            if not os.path.samestat(
                os.fstat(folder), os.stat(name, dir_fd=parent, follow_symlinks=False)
            ):
                raise ValueError("Study directory changed.")
            return saved


def create(project: Research, study: StudyDefinition) -> str:
    """Publish once or verify an identical retry. Return the SHA-256 digest."""
    _current(project)
    data = study.export().encode()
    if len(data) > _LIMIT or str(study.project_id) != project.project.id:
        raise ValueError("Oversized or foreign study definition.")
    name = str(study.study_id)
    with ExitStack() as stack:
        parent = projects.open_directory(stack, project.experiments / "studies", create=True)
        for directory in (
            project.experiments,
            project.experiments.parent,
            project.paths.root / "workspace",
        ):
            os.fsync(projects.open_directory(stack, directory))
        if not files.occupied(parent, name):
            with files.stage(parent) as (stage, folder):
                with files.create(folder, _FILE) as stream:
                    stream.write(data)
                os.fsync(folder)
                _unchanged(project, parent)
                if not os.path.samestat(
                    os.fstat(folder), os.stat(stage, dir_fd=parent, follow_symlinks=False)
                ):
                    raise ValueError("Study staging directory changed.")
                try:
                    files.commit(parent, stage, name)
                except FileExistsError:
                    pass  # The winning declaration must pass the same pinned read.
        os.fsync(parent)
    return reopen(project, study.study_id, digest=study.digest).digest


def preflight(
    project: Research, study_id: UUID, requested: StudyDefinition, *, digest: str
) -> Comparison:
    """Check proposed changes without updating the baseline or resuming a study."""
    return compare(reopen(project, study_id, digest=digest), requested)


def discover(project: Research, *, offset: int = 0, limit: int = 25) -> dict[str, Any]:
    """List local declarations. Unpinned discovery never establishes resumability."""
    if type(offset) is not int or offset < 0 or type(limit) is not int or not 1 <= limit <= 100:
        raise ValueError("Invalid study page.")
    _current(project)
    studies: list[dict[str, Any]] = []
    issues: list[str] = []
    page: dict[str, Any] = dict(studies=studies, issues=issues, next_offset=None, truncated=False)
    with ExitStack() as stack:
        try:
            root = projects.open_directory(stack, project.experiments / "studies")
        except FileNotFoundError:
            return page
        with os.scandir(root) as entries:
            names = sorted(e.name for e in islice(entries, 4096) if not e.name.startswith("."))
            page["truncated"] = next(entries, None) is not None
        end = offset + limit
        page["next_offset"] = end if end < len(names) else None
        for name in names[offset:end]:
            try:
                if str(UUID(name)) != name:
                    raise ValueError
                with files.directory(root, name) as folder:
                    with files.regular(folder, _FILE) as stream:
                        raw = stream.read(_LIMIT + 1)
                    if len(raw) > _LIMIT:
                        raise ValueError
                    study = StudyDefinition.load(raw.decode())
                    if (
                        study.study_id != UUID(name)
                        or str(study.project_id) != project.project.id
                        or raw != study.export().encode()
                    ):
                        raise ValueError
                    backend = files.occupied(folder, "optuna")
                    ceiling: int | None = study.trial_ceiling
                    if backend:
                        try:
                            from forge.lab.optimization.sessions import history

                            ceiling = history(
                                project, study.study_id, digest=study.digest, limit=1
                            )["trial_ceiling"]
                        except (ImportError, OSError, ValueError):
                            ceiling = None
                            issues.append(name)
                    studies.append(
                        dict(
                            study_id=name,
                            digest=study.digest,
                            trial_ceiling=ceiling,
                            baseline_ceiling=study.trial_ceiling,
                            revision=study.revision,
                            objectives=[o.name for o in study.objectives],
                            backend=backend,
                        )
                    )
            except (OSError, ValueError):
                issues.append(name)
    return page
