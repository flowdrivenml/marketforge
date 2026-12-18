"""Fixed paired studies of generated Live executables. No measurement on import."""

import hashlib
import json
import os
import re
from collections.abc import Callable
from contextlib import ExitStack
from pathlib import Path
from statistics import median
from typing import TYPE_CHECKING, Annotated, Literal, Self
from uuid import UUID

from pydantic import BaseModel, ConfigDict, Field, field_validator, model_validator

from forge.lab import projects
from forge.lab.optimization import Label, placement
from forge.lab.tracking import files

if TYPE_CHECKING:
    import optuna

type Digest = Annotated[str, Field(pattern="^[0-9a-f]{64}$")]
type Rate = Literal[1000, 10000]
type Signal = Literal["lower", "higher", "inconclusive"]
type Pair = tuple[Annotated[int, Field(gt=0)], Annotated[int, Field(gt=0)]]
type Option = Literal["direct", "prefix", "release", "thin-lto"]


class _Record(BaseModel):
    model_config = ConfigDict(
        strict=True, frozen=True, extra="forbid", revalidate_instances="always"
    )


class Study(_Record):
    """The protocol fixes the financial fixture, arm order and three repetitions."""

    study_id: UUID
    revision: int = Field(gt=0)
    protocol: Literal["e08-depth-v1", "compiler-pairs-v1"]
    rate: Rate
    host: Label = Field(max_length=1024)
    node: Label | None = Field(default=None, max_length=255)
    affinity: tuple[int, ...] | None = Field(default=None, max_length=8192)
    checkout: str = Field(pattern=r"^[0-9a-f]{40}$")

    @field_validator("rate", mode="before")
    @classmethod
    def exact_rate(cls, value: object) -> int:
        if type(value) is not int:
            raise ValueError("Expected integer rate.")
        return value

    @model_validator(mode="after")
    def supported(self) -> Self:
        if self.affinity is not None and (
            self.node is None
            or min(self.affinity, default=-1) < 0
            or tuple(sorted(set(self.affinity))) != self.affinity
            or not placement.CPUS.issubset(self.affinity)
        ):
            raise ValueError("Expected a designated node and effective CPU allocation.")
        if self.protocol == "compiler-pairs-v1" and self.rate != 1000:
            raise ValueError("Compiler pairs require the 1000 frames/s workload.")
        return self

    @property
    def options(self) -> tuple[Option, Option]:
        if self.protocol == "compiler-pairs-v1":
            return "release", "thin-lto"
        return "direct", "prefix"

    @property
    def digest(self) -> str:
        return _digest(_serialize(Study.model_validate(self)))


class Campaign(_Record):
    attempt: UUID
    manifest: Digest
    receipt: Digest | None = None


class Build(_Record):
    plan: Digest
    recipe: Digest
    executable: Digest


class Comparison(_Record):
    """An exhaustive two-arm result. Each pair is one independent process repetition."""

    study: Study
    campaign: Campaign
    builds: tuple[Build, Build]
    workload: Digest
    observations: tuple[Digest, ...]
    completion_p99_ns: tuple[Pair, Pair, Pair]
    signal: Signal
    service_passed: tuple[bool, bool]

    @model_validator(mode="after")
    def complete(self) -> Self:
        expected = 96 if self.study.protocol == "e08-depth-v1" else 6
        if len(self.observations) != expected or len(set(self.observations)) != expected:
            raise ValueError("Missing or repeated timing trials.")
        if self.builds[0].recipe == self.builds[1].recipe:
            raise ValueError("Expected distinct build recipes.")
        return self

    @property
    def objectives_ns(self) -> tuple[int, int]:
        return (
            int(median(x for x, _ in self.completion_p99_ns)),
            int(median(y for _, y in self.completion_p99_ns)),
        )

    @property
    def candidate(self) -> Option | None:
        if self.signal == "inconclusive" or not all(self.service_passed):
            return None
        return self.study.options[1 if self.signal == "lower" else 0]

    @property
    def digest(self) -> str:
        return _digest(_serialize(Comparison.model_validate(self)))


class Profile(_Record):
    """A benchmark-only execution profile. Never a deployment or Builder override."""

    schema_version: Literal["paired-loopback-v1"] = "paired-loopback-v1"
    option: Literal["direct", "prefix"]
    search: Comparison
    validation: Comparison

    @model_validator(mode="after")
    def independent(self) -> Self:
        a, b = self.search, self.validation
        if (
            a.study.protocol != "e08-depth-v1"
            or a.study.affinity is None
            or not a.campaign.receipt
            or not b.campaign.receipt
            or a.campaign.receipt == b.campaign.receipt
            or a.study.model_copy(update={"rate": 10000 if a.study.rate == 1000 else 1000})
            != b.study
            or a.builds != b.builds
            or a.workload == b.workload
            or a.campaign.attempt == b.campaign.attempt
            or a.campaign.manifest == b.campaign.manifest
            or not set(a.observations).isdisjoint(b.observations)
        ):
            raise ValueError("Expected a distinct schedule and independent compatible campaign.")
        if a.candidate != self.option or b.candidate != self.option:
            raise ValueError("Both campaigns must support the requested option.")
        return self


type Audit = Callable[[Study, Campaign], Comparison]


def analyze(study: Study, campaign: Campaign, *, audit: Audit) -> "optuna.Study":
    """Import one retained pair into a disposable Optuna study for notebook analysis."""
    import optuna

    study = Study.model_validate(study)
    campaign = Campaign.model_validate(campaign)
    pair = Comparison.model_validate(audit(study, campaign))
    if pair.study != study or pair.campaign != campaign:
        raise ValueError("Unexpected comparison.")
    if not all(pair.service_passed):
        raise ValueError("Failed service constraints.")
    view = optuna.create_study(study_name=pair.digest, direction="minimize")
    parameter = "analytics" if study.protocol == "e08-depth-v1" else "profile"
    choices = optuna.distributions.CategoricalDistribution(study.options)
    for name, value, build in zip(study.options, pair.objectives_ns, pair.builds, strict=True):
        if value > 2**53:
            raise ValueError("Cannot represent the objective exactly in Optuna.")
        view.add_trial(
            optuna.trial.create_trial(
                params={parameter: name},
                distributions={parameter: choices},
                value=value,
                user_attrs={
                    "source": "retained",
                    "study": study.digest,
                    "campaign": campaign.model_dump(mode="json"),
                    "build": build.model_dump(mode="json"),
                    "workload": pair.workload,
                    "paired_signal": pair.signal,
                    "unit": "ns",
                },
            )
        )
    return view


def validate(
    study: Study,
    *,
    option: Literal["direct", "prefix"],
    search: Campaign,
    selected_digest: str,
    validation: Campaign,
    audit: Audit,
) -> Profile:
    """Re-audit the chosen result before consulting a different validation campaign."""
    study = Study.model_validate(study)
    if study.protocol != "e08-depth-v1":
        raise ValueError("No independent compiler holdout protocol.")
    if not study.affinity or not search.receipt or not validation.receipt:
        raise ValueError("Only pinned supervised campaigns qualify for promotion.")
    a = Comparison.model_validate(audit(study, Campaign.model_validate(search)))
    if (
        a.study != study
        or a.campaign != search
        or a.digest != selected_digest
        or a.candidate != option
    ):
        raise ValueError("Inapplicable selection.")
    other = study.model_copy(update={"rate": 10000 if study.rate == 1000 else 1000})
    b = Comparison.model_validate(audit(other, Campaign.model_validate(validation)))
    if b.campaign != validation:
        raise ValueError("Unexpected validation campaign.")
    return Profile(option=option, search=a, validation=b)


def _serialize(record: _Record) -> bytes:
    return json.dumps(
        record.model_dump(mode="json"), sort_keys=True, separators=(",", ":")
    ).encode()


def _digest(raw: bytes) -> str:
    return hashlib.sha256(raw).hexdigest()


def _verify(profile: Profile, audit: Audit) -> None:
    profile = Profile.model_validate(profile)
    checked = validate(
        profile.search.study,
        option=profile.option,
        search=profile.search.campaign,
        selected_digest=profile.search.digest,
        validation=profile.validation.campaign,
        audit=audit,
    )
    if checked != profile:
        raise ValueError("Changed evidence.")


def _read(parent: int, pin: str) -> bytes:
    with files.directory(parent, pin) as folder:
        with os.scandir(folder) as entries:
            if any(entry.name != "profile.json" for entry in entries):
                raise ValueError("Unexpected profile files.")
        with files.regular(folder, "profile.json") as stream:
            raw = stream.read(65537)
        if len(raw) > 65536 or _digest(raw) != pin:
            raise ValueError("Invalid profile pin.")
        if not os.path.samestat(
            os.fstat(folder), os.stat(pin, dir_fd=parent, follow_symlinks=False)
        ):
            raise ValueError("Changed profile directory.")
        return raw


def register(root: Path, profile: Profile, *, audit: Audit) -> str:
    """Explicit, exclusive publication after repeating both audits with the owning adapter."""
    _verify(profile, audit)
    raw = _serialize(profile)
    if ".." in root.parts or len(raw) > 65536:
        raise ValueError("Invalid archive root or oversized profile.")
    pin = _digest(raw)
    with ExitStack() as stack:
        parent = projects.open_directory(stack, root.absolute(), create=True)
        if not files.occupied(parent, pin):
            with files.stage(parent) as (stage, folder):
                with files.create(folder, "profile.json") as stream:
                    stream.write(raw)
                os.fsync(folder)
                try:
                    files.commit(parent, stage, pin)
                except FileExistsError:
                    pass
        if _read(parent, pin) != raw:
            raise ValueError("Conflicting execution profile.")
    return pin


def reopen(root: Path, digest: str, *, audit: Audit) -> Profile:
    """Check the saved bytes against an independent pin and repeat the original audits."""
    if ".." in root.parts or not re.fullmatch("[0-9a-f]{64}", digest):
        raise ValueError("Invalid profile location.")
    with ExitStack() as stack:
        parent = projects.open_directory(stack, root.absolute())
        raw = _read(parent, digest)
    profile = Profile.model_validate_json(raw)
    if _serialize(profile) != raw:
        raise ValueError("Unexpected profile serialization.")
    _verify(profile, audit)
    return profile
