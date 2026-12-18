"""Sequential local studies. Import this module only when running Optuna."""

import fcntl
import json
import os
import sqlite3
from collections.abc import Callable, Generator, Sequence
from contextlib import ExitStack, closing, contextmanager
from dataclasses import dataclass
from itertools import islice
from typing import Any
from uuid import UUID

try:
    import optuna
    from optuna.trial import TrialState
except ImportError as exc:
    raise ImportError("Install the Forge lab dependency group to run Optuna studies.") from exc

from sqlalchemy.exc import SQLAlchemyError

from forge.lab import Research, projects
from forge.lab.optimization import Selection, StudyDefinition, baselines, compare
from forge.lab.tracking import files


@dataclass(frozen=True)
class Session:
    definition: StudyDefinition
    study: optuna.Study
    baseline_digest: str | None = None

    @property
    def interrupted(self) -> tuple[int, ...]:
        return tuple(t.number for t in self.study.get_trials(states=(TrialState.RUNNING,)))

    def fail_interrupted(self, number: int) -> None:
        if type(number) is not int or number not in self.interrupted:
            raise ValueError("Expected an unresolved trial number.")
        self.study.tell(number, state=TrialState.FAIL)

    def optimize(
        self, objective: Callable[[optuna.Trial], float | Sequence[float]], *, n_trials: int
    ) -> None:
        trials = self.study.trials
        if any(t.state == TrialState.RUNNING for t in trials):
            raise ValueError("Reconcile interrupted trials before continuing.")
        # Optuna consumes queued slots first. Surplus reservations still count.
        waiting = sum(t.state == TrialState.WAITING for t in trials)
        if (
            type(n_trials) is not int
            or n_trials < 1
            or len(trials) + max(0, n_trials - waiting) > self.definition.trial_ceiling
        ):
            raise ValueError("Requested trials outside the remaining budget.")
        self.study.optimize(objective, n_trials=n_trials, n_jobs=1)

    def selection(
        self, number: int, *, method: str, constraints: dict[str, bool] | None = None
    ) -> Selection:
        history = self.study.trials
        if len(history) > self.definition.trial_ceiling:
            raise ValueError("Native trials exceed the study budget.")
        trials = [t for t in history if t.state == TrialState.COMPLETE]
        for trial in trials:
            if type(number) is int and trial.number == number and trial.values is not None:
                return Selection(
                    definition=self.definition,
                    baseline_digest=self.baseline_digest,
                    backend_version=optuna.__version__,
                    trial_number=number,
                    completed=len(trials),
                    state="COMPLETE",
                    method=method,
                    parameters=trial.params,
                    objectives=tuple(trial.values),
                    constraints=constraints or {},
                )
        raise ValueError("Select a completed trial.")


def _connect(folder: int, mode: str) -> sqlite3.Connection:
    return sqlite3.connect(f"file:/proc/self/fd/{folder}/trials.db?mode={mode}", uri=True)


@contextmanager
def _storage(folder: int, mode: str) -> Generator[optuna.storages.RDBStorage]:
    # Disposing an engine allows the next checkout to create another pool.
    # A retained native Study must never use a recycled directory descriptor.
    active = True

    def connect() -> sqlite3.Connection:
        if not active:
            raise ValueError("The study session is closed.")
        return _connect(folder, mode)

    storage = optuna.storages.RDBStorage(
        "sqlite:///trials.db", engine_kwargs={"creator": connect}, skip_table_creation=mode != "rwc"
    )
    try:
        yield storage
    finally:
        active = False
        storage.remove_session()
        storage.engine.dispose()


def _backend(stack: ExitStack, folder: int, *, recover: bool = False) -> int:
    backend = stack.enter_context(files.directory(folder, "optuna"))
    with os.scandir(backend) as entries:
        names = {e.name for e in islice(entries, 3)}
    if names not in ({"trials.db"}, {"trials.db", "trials.db-journal"}):
        raise ValueError("Unexpected study storage contents.")
    for file in names:
        with files.regular(backend, file):
            pass
    if recover and "trials.db-journal" in names:
        # A schema read lets SQLite roll back a hot journal before the read-only
        # Optuna checks. Never open Optuna writable to perform this recovery.
        with closing(_connect(backend, "rw")) as db:
            db.execute("PRAGMA schema_version").fetchone()
    return backend


def _check(
    storage: optuna.storages.RDBStorage, definition: StudyDefinition, digest: str
) -> tuple[int, int]:
    key = storage.get_study_id_from_name(str(definition.study_id))
    attrs = storage.get_study_user_attrs(key)
    directions = [d.name.lower() for d in storage.get_study_directions(key)]
    if attrs.get("identity") != {
        "definition": digest,
        "optuna": optuna.__version__,
    } or directions != [o.direction for o in definition.objectives]:
        raise ValueError("Incompatible study storage.")
    ceiling = attrs.get("ceiling")
    if type(ceiling) is not int or ceiling <= 0:
        raise ValueError("Invalid trial ceiling.")
    return key, ceiling


@contextmanager
def _reader(
    project: Research, study_id: UUID, digest: str
) -> Generator[tuple[optuna.storages.RDBStorage, int, int, StudyDefinition]]:
    definition = baselines.reopen(project, study_id, digest=digest)
    with ExitStack() as stack:
        folder = projects.open_directory(stack, project.experiments / "studies" / str(study_id))
        fcntl.flock(folder, fcntl.LOCK_SH | fcntl.LOCK_NB)
        backend = _backend(stack, folder)
        try:
            with _storage(backend, "ro") as storage:
                key, ceiling = _check(storage, definition, digest)
                if ceiling < definition.trial_ceiling:
                    raise ValueError("Trial ceiling below baseline.")
                yield storage, key, ceiling, definition
        except (
            KeyError,
            RuntimeError,
            SQLAlchemyError,
            optuna.exceptions.StorageInternalError,
        ) as exc:
            raise ValueError("Unable to inspect Optuna history.") from exc


def observe(
    project: Research, selection: Selection, *, count_completed: bool = True
) -> dict[str, Any]:
    """Check selected values. Only registration needs the current completed count."""
    definition = selection.definition
    digest = selection.baseline_digest or definition.digest
    with _reader(project, definition.study_id, digest) as (storage, key, ceiling, original):
        if (
            compare(original, definition).outcome not in {"equal", "extension"}
            or selection.backend_version != optuna.__version__
        ):
            raise ValueError("Incompatible selected study.")
        trial_id = storage.get_trial_id_from_study_id_trial_number(key, selection.trial_number)
        trial = storage.get_trial(trial_id)
        if (
            trial.state != TrialState.COMPLETE
            or json.dumps(trial.params, sort_keys=True)
            != json.dumps(selection.parameters, sort_keys=True)
            or trial.values != list(selection.objectives)
            or ceiling < definition.trial_ceiling
        ):
            raise ValueError("Selected trial differs from storage.")
        # Trial numbers are contiguous and zero-based. Probe the first forbidden
        # slot without loading unrelated trial parameters or intermediate values.
        if ceiling < 2**63:
            try:
                storage.get_trial_id_from_study_id_trial_number(key, ceiling)
            except KeyError:
                pass
            else:
                raise ValueError("Native trials exceed the study budget.")
        if not count_completed:
            return dict(status="observed", baseline_digest=digest, count_status="not inspected")
        completed = storage.get_n_trials(key, state=TrialState.COMPLETE)
        if not selection.completed <= completed <= ceiling:
            raise ValueError("Selected trial count differs from storage.")
        return dict(status="observed", baseline_digest=digest, completed=completed)


def history(
    project: Research, study_id: UUID, *, digest: str, offset: int = 0, limit: int = 25
) -> dict[str, Any]:
    """Read one bounded page from an inactive backend without resuming or writing it."""
    if (
        type(offset) is not int
        or not 0 <= offset < 2**63 - 101
        or type(limit) is not int
        or not 1 <= limit <= 100
    ):
        raise ValueError("Invalid history page.")
    rows: list[dict[str, Any]] = []
    with _reader(project, study_id, digest) as (storage, key, ceiling, _):
        for number in range(offset, offset + limit + 1):
            try:
                trial_id = storage.get_trial_id_from_study_id_trial_number(key, number)
            except KeyError:
                break
            trial = storage.get_trial(trial_id)
            rows.append(
                dict(
                    number=trial.number,
                    state=trial.state.name,
                    parameters=trial.params,
                    values=trial.values,
                )
            )
        return dict(
            trial_ceiling=ceiling,
            trials=rows[:limit],
            next_offset=offset + limit if len(rows) > limit else None,
        )


@contextmanager
def open_study(
    project: Research, definition: StudyDefinition, *, resume_digest: str | None = None
) -> Generator[Session]:
    """Create explicitly, or resume a matching pinned study. Use the handle only inside with."""
    definition = StudyDefinition.model_validate(definition)
    if definition.concurrency != 1 or str(definition.project_id) != project.project.id:
        raise ValueError("Expected this project and sequential execution.")
    samplers = {"random@1": optuna.samplers.RandomSampler, "tpe@1": optuna.samplers.TPESampler}
    pruners = {None: optuna.pruners.NopPruner, "median@1": optuna.pruners.MedianPruner}
    if definition.sampler not in samplers or definition.pruner not in pruners:
        raise ValueError("Unsupported sampler or pruner policy.")
    sampler = samplers[definition.sampler](seed=definition.seed)
    pruner = pruners[definition.pruner]()
    name = str(definition.study_id)
    directions = [o.direction for o in definition.objectives]
    if definition.storage == "memory@1" and resume_digest is None:
        study = optuna.create_study(
            study_name=name, directions=directions, sampler=sampler, pruner=pruner
        )
        yield Session(definition, study)
        return
    if definition.storage != "sequential@1":
        raise ValueError("Expected sequential@1 for persistent execution.")
    digest = baselines.create(project, definition) if resume_digest is None else resume_digest
    with ExitStack() as stack:
        folder = projects.open_directory(stack, project.experiments / "studies" / name)
        fcntl.flock(folder, fcntl.LOCK_EX | fcntl.LOCK_NB)
        match = baselines.preflight(project, definition.study_id, definition, digest=digest)
        if match.outcome not in {"equal", "extension"}:
            raise ValueError(f"Incompatible study definition: {match.differences}")
        identity = {"definition": digest, "optuna": optuna.__version__}
        if resume_digest is None:
            if files.occupied(folder, "optuna"):
                raise FileExistsError("Use the original digest to resume.")
            with files.stage(folder) as (stage, temp):
                with _storage(temp, "rwc") as storage:
                    study = optuna.create_study(
                        storage=storage,
                        study_name=name,
                        directions=directions,
                        sampler=sampler,
                        pruner=pruner,
                    )
                    study.set_user_attr("identity", identity)
                    study.set_user_attr("ceiling", definition.trial_ceiling)
                os.fsync(temp)
                files.commit(folder, stage, "optuna")
        backend = _backend(stack, folder, recover=resume_digest is not None)
        with _storage(backend, "ro") as storage:
            key, ceiling = _check(storage, definition, digest)
            count = storage.get_n_trials(key)
            if not count <= ceiling <= definition.trial_ceiling:
                raise ValueError("Incompatible trial ceiling.")
        if count and definition.seed is not None:
            # Give each restart boundary a stable stream without repeating seed zero's prefix.
            sampler = samplers[definition.sampler](seed=(definition.seed + count) % 2**32)
        with _storage(backend, "rw") as storage:
            _check(storage, definition, digest)
            study = optuna.load_study(
                study_name=name, storage=storage, sampler=sampler, pruner=pruner
            )
            if ceiling != definition.trial_ceiling:
                study.set_user_attr("ceiling", definition.trial_ceiling)
            yield Session(definition, study, digest if digest != definition.digest else None)
