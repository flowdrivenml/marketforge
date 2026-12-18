"""Explicit discovery. Only locally selected typed providers are authorities."""

import hashlib
from collections.abc import Callable, Iterator
from pathlib import Path

from pydantic import BaseModel, ConfigDict, Field, JsonValue, TypeAdapter

from workshop.conformance import processes
from workshop.conformance.evidence import canonical

Values = dict[str, JsonValue]
Provider = Callable[[], str]


def digest(value: object) -> str:
    return hashlib.sha256(canonical(value).encode()).hexdigest()


class Record(BaseModel):
    model_config = ConfigDict(extra="forbid", frozen=True, str_min_length=1)


class Declaration(Record):
    implementation: str
    version: str
    contract: str
    revision: str
    requirements: tuple[str, ...] = Field(min_length=1)
    representation: str
    constraints: tuple[str, ...]
    family: str
    constructor: str
    execution: str
    parameters: Values
    defaults: Values


class Compiler(Record):
    """Where the declaration consumer compiled, without claiming portability."""

    os: str
    arch: str


class Binding(Record):
    declaration: Declaration
    compiler: Compiler
    configuration: Values
    capabilities: Values


class Provenance(Record):
    source: str
    dependencies: str
    features: str


class Candidate(Record):
    provenance: Provenance
    binding: Binding

    @property
    def revision(self) -> str:
        return digest([self.provenance.model_dump(), self.binding.declaration.model_dump()])

    @property
    def identity(self) -> str:
        # A conflicting capability claim cannot mint a new configuration.
        return digest(
            [self.revision, self.binding.compiler.model_dump(), self.binding.configuration]
        )


def _builtin(trades: str | None, depth: str | None, financial: bool) -> str:
    return processes.run(
        [
            "cargo",
            "run",
            "--quiet",
            "--locked",
            "--offline",
            "-p",
            "marketforge-declarations",
            "--all-features",
            "--example",
            "registry",
            *(["--", "--financial"] if financial else []),
            *(["--", "--depth"] if depth is not None else []),
            *(["--", "--trades"] if trades is not None else []),
        ],
        input=(trades or "") if depth is None else depth,
        cwd=Path(__file__).resolve().parents[2],
        check=True,
        timeout=300,
    ).stdout


def _read(provider: Provider) -> Iterator[Binding]:
    rows = TypeAdapter(list[Binding]).validate_json(provider(), strict=True)
    if not rows:
        raise ValueError("Empty provider")
    yield from rows


class Inventory:
    """Collect fresh B07 and explicitly trusted user exports for a registration run."""

    def __init__(
        self,
        *providers: Provider,
        trades: str | None = None,
        depth: str | None = None,
        financial: bool = False,
    ):
        if (
            type(financial) is not bool
            or sum((trades is not None, depth is not None, financial)) > 1
        ):
            raise ValueError("Select one declaration adapter")
        contracts: dict[tuple[str, str], tuple[str, ...]] = {}
        definitions: dict[tuple[str, str, str, str], str] = {}
        self._exports: dict[str, str] = {}
        owners: set[str] = set()

        def builtin() -> str:
            return _builtin(trades, depth, financial)

        for provider in (builtin, *providers):
            current: set[str] = set()
            for binding in _read(provider):
                d = binding.declaration
                contract = d.contract, d.revision
                key = d.implementation, d.version, *contract
                if provider is builtin:
                    contracts.setdefault(contract, d.requirements)
                if contracts.get(contract) != d.requirements or len(set(d.requirements)) != len(
                    d.requirements
                ):
                    raise ValueError("Unknown contract or incompatible requirement set")
                definition = canonical(d.model_dump())
                if (
                    d.implementation in owners
                    or definitions.setdefault(key, definition) != definition
                ):
                    raise ValueError("Conflicting implementation declaration")
                current.add(d.implementation)
                snapshot = digest([key, binding.configuration])
                if snapshot in self._exports:
                    raise ValueError("Duplicate configuration")
                self._exports[snapshot] = canonical(binding.model_dump())
            owners.update(current)

    def __iter__(self) -> Iterator[Binding]:
        for row in self._exports.values():
            yield Binding.model_validate_json(row)

    def validate(self, binding: Binding) -> Binding:
        """Compare every field, including constraints and conditional claims."""
        d = binding.declaration
        snapshot = digest(
            [(d.implementation, d.version, d.contract, d.revision), binding.configuration]
        )
        row = self._exports.get(snapshot)
        if row is None or canonical(binding.model_dump()) != row:
            raise ValueError("Binding differs from the trusted typed export")
        return Binding.model_validate_json(row)
