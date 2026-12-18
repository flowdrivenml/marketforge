"""Offline declarations for research studies. No optimizer or storage access."""

import hashlib
import json
from dataclasses import dataclass
from typing import Annotated, Any, Literal, Self
from uuid import UUID

from pydantic import BaseModel, ConfigDict, Field, model_validator

from forge.datasets.metadata import bounds
from forge.lab import StreamRequest

type Label = Annotated[str, Field(pattern=r"^\S(?:[^\r\n]*\S)?$")]
# Opaque name and revision. The caller owns the referenced definition.
type Reference = Annotated[str, Field(pattern=r"^[a-zA-Z0-9._-]+@[a-zA-Z0-9._-]+$")]


class _Record(BaseModel):
    model_config = ConfigDict(
        strict=True, frozen=True, extra="forbid", revalidate_instances="always"
    )


class Objective(_Record):
    name: Label
    revision: Label
    meaning: Label
    unit: Label
    direction: Literal["maximize", "minimize"]


class Input(_Record):
    name: Label
    dataset: Reference
    selection: StreamRequest


class Partition(_Record):
    name: Label
    start_ns: int
    end_ns: int

    @model_validator(mode="after")
    def interval(self) -> Self:
        bounds(self.start_ns, self.end_ns)
        return self


def _unique(items: list[tuple[str, Any]]) -> dict[str, Any]:
    result = dict(items)
    if len(result) != len(items):
        raise ValueError("Duplicate study definition key.")
    return result


def _encode(data: object) -> str:
    return json.dumps(data, sort_keys=True, separators=(",", ":"), allow_nan=False)


class StudyDefinition(_Record):
    """The full declaration, including the total budget. All policies are explicit."""

    schema_version: int = Field(ge=1, le=1)
    project_id: UUID
    study_id: UUID
    revision: int = Field(gt=0)
    objectives: tuple[Objective, ...] = Field(min_length=1)
    inputs: tuple[Input, ...] = Field(min_length=1)
    partitions: tuple[Partition, ...] = Field(min_length=1)
    workload: Reference
    implementation: Reference
    evaluation: Reference
    environment: Reference
    search_space: Reference
    constraints: Reference | None
    sampler: Reference
    pruner: Reference | None
    seed: int | None
    concurrency: int = Field(gt=0)
    storage: Reference
    trial_ceiling: int = Field(gt=0)

    @model_validator(mode="after")
    def distinct_names(self) -> Self:
        for group in (self.objectives, self.inputs, self.partitions):
            if len({item.name for item in group}) != len(group):
                raise ValueError("Duplicate study member name.")
        return self

    def export(self) -> str:
        checked = StudyDefinition.model_validate(self)
        return _encode(checked.model_dump(mode="json"))

    @property
    def digest(self) -> str:
        return hashlib.sha256(self.export().encode()).hexdigest()

    @classmethod
    def load(cls, text: str) -> Self:
        """Accept JSON formatting differences, rejecting coercion and duplicate keys."""
        raw = json.loads(text, object_pairs_hook=_unique)
        study = cls.model_validate_json(text)
        if _encode(raw) != study.export():
            raise ValueError("Expected complete study fields with exact types.")
        return study


@dataclass(frozen=True)
class Comparison:
    outcome: Literal["equal", "extension", "foreign", "revision", "incompatible"]
    differences: tuple[str, ...]


type _Value = str | int | None | list[_Value] | dict[str, _Value]


def _differences(old: _Value, new: _Value, path: str) -> list[str]:
    if isinstance(old, dict) and isinstance(new, dict):
        return [
            field
            for key in sorted(old)
            for field in _differences(old[key], new[key], f"{path}.{key}" if path else key)
        ]
    if isinstance(old, list) and isinstance(new, list) and len(old) == len(new):
        return [
            field
            for i, (before, after) in enumerate(zip(old, new, strict=True))
            for field in _differences(before, after, f"{path}[{i}]")
        ]
    return [] if type(old) is type(new) and old == new else [path]


def compare(saved: StudyDefinition, requested: StudyDefinition) -> Comparison:
    """Compare saved to requested without authorizing any operation on trial history."""
    changes = tuple(_differences(json.loads(saved.export()), json.loads(requested.export()), ""))
    if not changes:
        return Comparison("equal", changes)
    if "project_id" in changes or "study_id" in changes:
        return Comparison("foreign", changes)
    if "revision" in changes:
        return Comparison("revision", changes)
    if changes == ("trial_ceiling",) and requested.trial_ceiling > saved.trial_ceiling:
        return Comparison("extension", changes)
    return Comparison("incompatible", changes)


class Selection(_Record):
    """Explicit, immutable declaration of one completed trial at selection time."""

    definition: StudyDefinition
    baseline_digest: str | None = Field(
        default=None, pattern=r"^[a-f0-9]{64}$", exclude_if=lambda value: value is None
    )
    backend_version: Label
    trial_number: int = Field(ge=0)
    completed: int = Field(gt=0)
    state: Literal["COMPLETE"]
    method: Label
    parameters: dict[str, int | float | str | bool | None]
    objectives: tuple[float, ...]
    constraints: dict[str, bool]

    @model_validator(mode="after")
    def consistent(self) -> Self:
        if len(self.objectives) != len(self.definition.objectives):
            raise ValueError("Missing or unexpected objective values.")
        if (
            self.trial_number >= self.definition.trial_ceiling
            or self.completed > self.definition.trial_ceiling
        ):
            raise ValueError("Selection exceeds trial ceiling.")
        if bool(self.constraints) != (self.definition.constraints is not None):
            raise ValueError("Supply the declared constraint outcomes.")
        _encode([self.objectives, self.parameters])
        return self
