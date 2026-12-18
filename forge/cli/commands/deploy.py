"""Offline release rehearsal. Remote operations remain gated."""

import argparse
import json
from dataclasses import asdict
from pathlib import Path

from rich.text import Text

from forge.deployment.local import run
from forge.shared.errors import MarketForgeError
from forge.startup.context import ApplicationContext


def configure(parser: argparse.ArgumentParser) -> None:
    parser.add_argument("target", help="Target profile name.")
    parser.add_argument("instance", help="Enrolled fixture instance.")
    parser.add_argument("--fixture", type=Path, help="Local Linux rehearsal directory.")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--plan", action="store_true", help="Preview without changing the fixture.")
    mode.add_argument(
        "--status", action="store_true", help="Inspect fixture readiness and selection."
    )
    mode.add_argument(
        "--rollback", metavar="RELEASE", help="Activate an installed release by SHA-256."
    )
    parser.set_defaults(service_handler=execute)


def execute(arguments: argparse.Namespace, context: ApplicationContext) -> int:
    if arguments.fixture is None:
        raise MarketForgeError(
            "Remote deployment unavailable. Supply --fixture for a local rehearsal."
        )
    try:
        report = run(
            context.paths,
            arguments.target,
            arguments.instance,
            arguments.fixture,
            plan=arguments.plan,
            status=arguments.status,
            rollback=arguments.rollback,
        )
    except BlockingIOError as exc:
        raise MarketForgeError("Instance busy. Retry after the current attempt.") from exc
    except (OSError, ValueError, RecursionError) as exc:
        raise MarketForgeError(
            "Check the fixture, target profile, release ID and installed files."
        ) from exc
    output = {"schema_version": 1, "mode": "fixture", **asdict(report)}
    if arguments.as_json:
        print(json.dumps(output))
    else:
        context.console.print(Text(json.dumps(output, indent=2)))
    return 0 if report.ok else 1
