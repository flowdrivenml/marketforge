"""Portable compiler controls for the fixed SBE shared-trio diagnostic."""

import json
from dataclasses import dataclass, replace
from pathlib import Path

from workshop.builder import shared_trio_verification as shared
from workshop.builder.artifact import Artifact, build
from workshop.builder.compile import Profile, Recipe
from workshop.builder.plan import Plan, Trades
from workshop.conformance.observations import subject
from workshop.conformance.shared_trio_cases import SUITE, Result, Session

CASES = ("Accepted", "Exhausted")


@dataclass(frozen=True)
class Arm:
    recipe: Recipe
    executable_bytes: int
    observations: tuple[Result, ...]


@dataclass(frozen=True)
class Comparison:
    release: Arm
    thin_lto: Arm


def _arm(item: Artifact, profile: Profile, results: tuple[Result, ...]) -> Arm:
    path = item.executable.parent / "manifest.json"
    if path.is_symlink() or not path.is_file():
        raise ValueError("Invalid compiler control manifest")
    manifest = json.loads(path.read_bytes())
    recipe = Recipe.model_validate(manifest["recipe"])
    pin = subject(item)
    if (
        recipe.identity != manifest["build"]
        or recipe.identity != pin.build
        or manifest["executable"] != pin.executable
        or recipe.compiler.profile != profile
        or tuple(r.scope.name for r in results) != CASES
        or any(r.scope.profile != profile or r.scope.subject != pin for r in results)
    ):
        raise ValueError("Compiler control subject mismatch")
    return Arm(recipe, item.executable.stat().st_size, results)


async def compare(
    plan: Plan,
    release_session: Session,
    thin_session: Session,
    *,
    reuse: bool,
    store: Path | None = None,
) -> Comparison:
    """Check both profiles or inspect existing session results, including misses."""
    spec = plan.specification
    if not isinstance(spec, Trades) or spec.encoding != "sbe" or SUITE.fixture(spec)[0] != "fixed3":
        raise ValueError("Expected the fixed SBE shared trio")

    profiles: tuple[Profile, Profile] = ("release", "thin-lto")
    sessions = (release_session, thin_session)
    observations = [
        await shared.verify(plan, session, profile=p, cases=CASES, reuse=reuse, store=store)
        for p, session in zip(profiles, sessions, strict=True)
    ]
    built: list[Artifact] = []
    for p, session, results in zip(profiles, sessions, observations, strict=True):
        current = await shared.verify(
            plan, session, profile=p, cases=CASES, reuse=True, store=store
        )
        # A concurrent check can supersede an observation without changing its scope.
        if len(current) != len(results) or any(
            replace(now, reused=then.reused) != then
            for now, then in zip(current, results, strict=True)
        ):
            raise ValueError("Compiler control inputs changed")
        built.append(await build(plan, profile=p, store=store))
    release, thin = (
        _arm(item, profile, results)
        for item, profile, results in zip(built, profiles, observations, strict=True)
    )
    a, b = release.recipe, thin.recipe
    if (
        a.compiler.model_copy(update={"profile": "thin-lto"}) != b.compiler
        or a.graph != b.graph
        or {k: v for k, v in a.files.items() if k != "Cargo.toml"}
        != {k: v for k, v in b.files.items() if k != "Cargo.toml"}
        or a.identity == b.identity
        or any(
            replace(left.scope, profile="thin-lto", subject=right.scope.subject) != right.scope
            for left, right in zip(release.observations, thin.observations, strict=True)
        )
    ):
        raise ValueError("Compiler controls differ beyond profile")
    # The last build can yield to another check in either session. Do not
    # suspend between checking these verdicts together and returning them.
    if not release_session.matches(release.observations) or not thin_session.matches(
        thin.observations
    ):
        raise ValueError("Compiler control inputs changed")
    return Comparison(release, thin)
