"""Publish and compare immutable study declarations without opening trial storage."""

import os
from contextlib import ExitStack
from itertools import islice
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
                if [e.name for e in islice(entries, 2)] != [_FILE]:
                    raise ValueError("Expected one study definition.")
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
