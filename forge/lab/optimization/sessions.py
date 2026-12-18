"""Sequential local studies. Import this module only when running Optuna."""

import fcntl
import os
from collections.abc import Callable, Generator, Sequence
from contextlib import ExitStack, contextmanager
from dataclasses import dataclass
from itertools import islice

try:
    import optuna
    from optuna.trial import TrialState
except ImportError as exc:
    raise ImportError("Install the Forge lab dependency group to run Optuna studies.") from exc

from forge.lab import Research, projects
from forge.lab.optimization import Selection, StudyDefinition, baselines
from forge.lab.tracking import files


@dataclass(frozen=True)
class Session:
    definition: StudyDefinition
    study: optuna.Study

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
        if self.interrupted:
            raise ValueError("Reconcile interrupted trials before continuing.")
        if (
            type(n_trials) is not int
            or n_trials < 1
            or len(self.study.trials) + n_trials > self.definition.trial_ceiling
        ):
            raise ValueError("Requested trials outside the remaining budget.")
        self.study.optimize(objective, n_trials=n_trials, n_jobs=1)

    def selection(
        self, number: int, *, method: str, constraints: dict[str, bool] | None = None
    ) -> Selection:
        trials = self.study.get_trials(states=(TrialState.COMPLETE,))
        for trial in trials:
            if type(number) is int and trial.number == number and trial.values is not None:
                return Selection(
                    definition=self.definition,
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


@contextmanager
def _storage(folder: int, mode: str) -> Generator[optuna.storages.RDBStorage]:
    # Bind the directory for the lifetime of the engine, avoiding user path URL syntax.
    url = f"sqlite:///file:/proc/self/fd/{folder}/trials.db?mode={mode}&uri=true"
    storage = optuna.storages.RDBStorage(url, skip_table_creation=mode != "rwc")
    try:
        yield storage
    finally:
        storage.remove_session()
        storage.engine.dispose()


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
        backend = stack.enter_context(files.directory(folder, "optuna"))
        with os.scandir(backend) as entries:
            names = {e.name for e in islice(entries, 3)}
        if names not in ({"trials.db"}, {"trials.db", "trials.db-journal"}):
            raise ValueError("Unexpected study storage contents.")
        for file in names:
            with files.regular(backend, file):
                pass
        with _storage(backend, "ro") as storage:
            saved = optuna.load_study(
                study_name=name, storage=storage, sampler=sampler, pruner=pruner
            )
            if (
                saved.user_attrs.get("identity") != identity
                or [d.name.lower() for d in saved.directions] != directions
            ):
                raise ValueError("Incompatible study storage.")
            ceiling = saved.user_attrs.get("ceiling")
            if (
                type(ceiling) is not int
                or not len(saved.trials) <= ceiling <= definition.trial_ceiling
            ):
                raise ValueError("Incompatible trial ceiling.")
        with _storage(backend, "rw") as storage:
            study = optuna.load_study(
                study_name=name, storage=storage, sampler=sampler, pruner=pruner
            )
            if ceiling != definition.trial_ceiling:
                study.set_user_attr("ceiling", definition.trial_ceiling)
            yield Session(definition, study)
