"""Scoped template names, explicit parameter contracts and deterministic resolution."""

import keyword
import math
import re
from collections.abc import Sequence
from typing import Annotated, Literal, Self

from pydantic import BaseModel, ConfigDict, Field, model_validator

from forge.shared.errors import MarketForgeError

type Scalar = str | int | float | bool


class Schema(BaseModel):
    model_config = ConfigDict(extra="forbid", strict=True)


class Parameter(Schema):
    type: Literal["string", "integer", "float", "boolean", "enum"]
    required: bool = False
    default: Scalar | None = None
    allowed: list[Scalar] = Field(default_factory=list[Scalar])
    minimum: int | float | None = None
    maximum: int | float | None = None
    description: str = Field(default="", max_length=256)

    def check(self, value: object) -> Scalar:
        expected = {"string": str, "integer": int, "float": float, "boolean": bool, "enum": str}
        if not isinstance(value, (str, int, float)) or type(value) is not expected[self.type]:
            raise MarketForgeError(f"Expected {self.type} parameter.")
        if isinstance(value, str):
            if len(value) > 4096:
                raise MarketForgeError("Parameter string too long.")
        elif (
            isinstance(value, float)
            and not math.isfinite(value)
            or self.minimum is not None
            and value < self.minimum
            or self.maximum is not None
            and value > self.maximum
        ):
            raise MarketForgeError("Parameter outside bounds.")
        if self.allowed and value not in self.allowed:
            raise MarketForgeError("Parameter outside allowed values.")
        return value

    @model_validator(mode="after")
    def consistent(self) -> Self:
        if self.type == "enum" and not self.allowed:
            raise ValueError("Enum requires allowed strings")
        for bound in (self.minimum, self.maximum):
            if bound is not None and (
                self.type not in ("integer", "float")
                or isinstance(bound, float)
                and not math.isfinite(bound)
            ):
                raise ValueError("Invalid numeric bound")
        if self.minimum is not None and self.maximum is not None and self.minimum > self.maximum:
            raise ValueError("Reversed bounds")
        if self.required and self.default is not None:
            raise ValueError("Required parameters cannot have defaults")
        for item in self.allowed:
            self.check(item)
        if self.default is not None:
            self.check(self.default)
        return self


class Identity(Schema):
    name: str = Field(pattern=r"^[a-zA-Z0-9][a-zA-Z0-9_-]{0,95}$")
    version: str = Field(pattern=r"^[0-9]+\.[0-9]+\.[0-9]+$", max_length=48)
    category: str = Field(pattern=r"^[a-z]+/[a-z]+$")
    description: str = Field(default="", max_length=256)


type Requirement = Annotated[
    str, Field(min_length=1, max_length=160, pattern=r"^[^\s\x00-\x1f\x7f][^\x00-\x1f\x7f]*$")
]


class Dependencies(Schema):
    """Bounded declarations only. Never resolve or install from a template."""

    python: list[Requirement] = Field(default_factory=list, max_length=32)
    rust: list[Requirement] = Field(default_factory=list, max_length=32)
    capabilities: list[Requirement] = Field(default_factory=list, max_length=32)
    project_types: list[Requirement] = Field(default_factory=list, max_length=32)
    minimum_schema: int = Field(default=1, ge=1, le=1)


class Descriptor(Schema):
    schema_version: int = Field(ge=1, le=1)
    template: Identity
    dependencies: Dependencies = Field(default_factory=Dependencies)
    parameters: dict[str, Parameter] = Field(default_factory=dict, max_length=64)

    @model_validator(mode="after")
    def names(self) -> Self:
        for name in self.parameters:
            if not re.fullmatch(r"[a-zA-Z][a-zA-Z0-9_]{0,63}", name) or keyword.iskeyword(name):
                raise ValueError("Invalid parameter name")
        return self

    def resolve(self, supplied: dict[str, object]) -> dict[str, Scalar]:
        if supplied.keys() - self.parameters.keys():
            raise MarketForgeError("Unknown template parameter.")
        result: dict[str, Scalar] = {}
        for name, spec in sorted(self.parameters.items()):
            if name in supplied:
                result[name] = spec.check(supplied[name])
            elif spec.required:
                raise MarketForgeError(f"Missing parameter {name}.")
            elif spec.default is not None:
                result[name] = spec.default
        return result


class Template(Schema):
    scope: Literal["builtin", "workspace", "project"]
    descriptor: Descriptor
    fingerprint: str

    @property
    def reference(self) -> str:
        t = self.descriptor.template
        return f"{self.scope}:{t.category}/{t.name}@{t.version}"


def resolve[T: Template](options: Sequence[T], reference: str) -> T:
    matches: list[T] = []
    for item in options:
        t = item.descriptor.template
        if reference in {
            prefix + t.name + suffix
            for prefix in ("", f"{item.scope}:", f"{item.scope}:{t.category}/")
            for suffix in ("", f"@{t.version}")
        }:
            matches.append(item)
    if not matches:
        raise MarketForgeError("No matching template.")
    if len(matches) != 1:
        raise MarketForgeError("Ambiguous template. Choose a unique scope, name and version.")
    return matches[0]
