"""Validated, local-only policy and persisted run contracts."""

import re
from pathlib import Path
from typing import Annotated, Literal

from pydantic import BaseModel, ConfigDict, Field, StringConstraints, model_validator

type Text = Annotated[str, StringConstraints(strip_whitespace=True, min_length=1)]
type Identifier = Annotated[str, StringConstraints(pattern=r"^[A-Z]+[0-9]+([.-][A-Z0-9]+)?$")]
type Commit = Annotated[str, StringConstraints(pattern=r"^[0-9a-f]{40}$")]
type Role = Literal["worker", "reviewer", "correction", "planner"]
type Provider = Literal["codex", "local", "claude"]
type Command = Annotated[list[Text], Field(min_length=1)]


class Model(BaseModel):
    model_config = ConfigDict(extra="forbid", strict=True, hide_input_in_errors=True)


class Route(Model):
    provider: Provider
    model: str = Field(pattern=r"^[a-zA-Z0-9][a-zA-Z0-9_./:-]{0,150}$")
    effort: Literal["low", "medium", "high", "xhigh", "max", "ultra", "persistent"] | None = None

    @model_validator(mode="after")
    def supported(self) -> "Route":
        if self.provider == "local":
            if self.effort or ":" not in self.model or "cloud" in self.model.lower():
                raise ValueError("local requires an explicit installed tag without effort")
        elif (
            "/" in self.model
            or ":" in self.model
            or self.provider == "claude"
            and self.effort in {"ultra", "persistent"}
            or self.model.startswith("sk-")
        ):
            raise ValueError("unsupported hosted model or effort")
        return self


class Policy(Model):
    paths: list[Text] = []
    checks: list[Command] = []
    design: list[Text] = []
    dependencies: list[Identifier] = []
    plan_batch: int | None = Field(default=None, ge=1)
    rust_performance: bool = False

    @model_validator(mode="after")
    def safe(self) -> "Policy":
        for check in self.checks:
            if re.search(
                r"(?i)sk-[a-z0-9_-]{12,}|bearer |api[_-]?key|password|token|secret", " ".join(check)
            ):
                raise ValueError("credential-like check arguments")
        for name in self.paths:
            path = Path(name)
            if (
                path.is_absolute()
                or not path.parts
                or ".." in path.parts
                or path.parts[0] in {".agents", ".git", ".codex", ".claude", "AGENTS.md", "mf-dev"}
            ):
                raise ValueError("unsafe worker path")
        return self


class Config(Model):
    roles: dict[Role, Annotated[list[Route], Field(min_length=1, max_length=2)]] = {}
    tasks: dict[Identifier, Policy] = {}
    milestones: dict[Identifier, list[Identifier]] = {}
    accepted: dict[Identifier, Commit] = {}
    subscriptions: list[Route] = []
    overages_disabled: bool = False
    timeout: int = Field(default=900, ge=1, le=14400)
    retries: int = Field(default=2, ge=0, le=10)
    parallelism: Literal["auto", "sequential"] | Annotated[int, Field(gt=0)] = "auto"

    @model_validator(mode="after")
    def routes(self) -> "Config":
        for routes in self.roles.values():
            if routes[0].provider == "local" and len(routes) > 1:
                raise ValueError("local cannot fall back")
            for route in routes:
                if route.provider != "local" and (
                    route not in self.subscriptions or not self.overages_disabled
                ):
                    raise ValueError("hosted route needs explicit subscription-only confirmation")
        return self


class Task(Model):
    id: Identifier
    capability: Identifier
    batch: int | None
    description: str
    dependencies: list[Identifier]
    source: str
    scope: str
    acceptance: str
    design: list[str]
    skills: list[str]
    hashes: dict[str, str]
    policy: Policy
    blockers: list[str]
    planning: bool = False
    history: bool = False


class Manifest(Model):
    scope: str
    baseline: Commit
    tasks: list[Task]
    accepted: dict[Identifier, Commit]
    pause_every: int | None = None
    audit_base: Commit | None = None


class Work(Model):
    status: Literal["verified", "ready", "blocked", "decision", "failed"]
    evidence: Text
    limitations: list[Text]


class Plan(Work):
    specification: Text


class Finding(Model):
    id: Text
    defect: Text
    evidence: Text
    kind: Literal["confirmed in scope", "advice", "amendment"]


class Review(Model):
    verdict: Literal["ACCEPTABLE", "CORRECTIONS REQUIRED", "INCONCLUSIVE"]
    commit: Commit
    evidence: Text
    findings: list[Finding]
    limitations: list[Text]
    checks_passed: bool

    def defects(self) -> list[Finding]:
        return [f for f in self.findings if f.kind == "confirmed in scope"]


class State(Model):
    run: str = Field(pattern=r"^[0-9a-f]{16}$")
    manifest: Manifest
    config_hash: str
    workspace: str
    head: Commit
    status: Literal["complete", "running", "paused", "blocked", "exhausted"] = "running"
    next_action: str = "select ready assignment"
    phase: Literal[
        "select",
        "plan",
        "worker",
        "correction",
        "check",
        "reviewer",
        "report",
        "integrate",
        "verify",
        "finish",
    ] = "select"
    done: dict[str, Commit] = {}
    task: str = ""
    baseline: Commit | None = None
    candidate: Commit | None = None
    previous: Commit | None = None
    provider: Route | None = None
    work: Work | None = None
    review: Review | None = None
    checks: list[str] = []
    retries: int = 0
    findings: list[str] = []
    fallback: bool = False
    pid: int | None = None
    batches: list[int] = []
    planning: bool = False
    attempts: int = 0
    reports: list[str] = []
    events: list[str] = []
    batch_base: dict[str, Commit] = {}
    cleaned: bool = False
