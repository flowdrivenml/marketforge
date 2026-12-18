"""Offline screening for fixed Linux loopback campaigns. No target access."""

from dataclasses import dataclass

from forge import deployment

CPUS = frozenset({10, 11})


@dataclass(frozen=True)
class Placement:
    host: deployment.Comparison
    unavailable: tuple[int, ...] | None

    @property
    def eligible(self) -> bool:
        return self.host.outcome == "compatible" and self.unavailable == ()


def screen(
    target: deployment.Profile,
    requirements: deployment.ArtifactRequirements,
    facts: deployment.Facts,
    *,
    allowed: tuple[int, ...] | None,
) -> Placement:
    """Combine the target ABI, storage and ISA checks with the runner's effective CPU set."""
    match = deployment.compare(target, requirements, facts)
    if allowed is None or facts.online is None:
        return Placement(match, None)
    if (
        any(type(cpu) is not int for cpu in allowed)
        or len(allowed) != len(set(allowed))
        or not set(allowed).issubset(facts.online)
    ):
        raise ValueError("Invalid effective CPU set.")
    return Placement(match, tuple(sorted(CPUS.difference(allowed))))
