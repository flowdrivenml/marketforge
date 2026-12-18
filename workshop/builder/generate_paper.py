"""One local, synthetic spot policy with statically fixed admission limits."""

from typing import Annotated, Literal

from pydantic import ConfigDict, Field

from workshop.registry.catalog import Record

PositiveUnits = Annotated[int, Field(strict=True, gt=0, lt=2**32)]


class PaperRobot(Record):
    model_config = ConfigDict(revalidate_instances="always")

    policy: Literal["direct", "reprice"]
    goal: PositiveUnits
    max_position: PositiveUnits
    max_price: PositiveUnits
    latency_ms: int = Field(strict=True, ge=0, lt=2**64)
    fee_bps: int = Field(strict=True, ge=0, le=10_000)


def emit_paper(spec: PaperRobot) -> str:
    """No externally supplied code, credentials or runtime policy dispatch."""
    spec = PaperRobot.model_validate(spec, strict=True)
    policy = {"direct": "Direct", "reprice": "Reprice"}[spec.policy]
    return f"""mod paper_command;
mod paper_object;

use marketforge_execution::paper;

fn main() -> std::process::ExitCode {{
    let plan = paper::Plan {{
        goal: {spec.goal},
        max_position: {spec.max_position},
        max_price: {spec.max_price},
        latency_ms: {spec.latency_ms},
        fee_bps: {spec.fee_bps},
    }};
    paper_command::run(plan, paper::{policy})
}}
"""
