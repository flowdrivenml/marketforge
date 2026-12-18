"""Inspect Workshop records without loading the Workshop toolchain."""

import argparse
import asyncio
import json
from dataclasses import asdict

from rich.text import Text

from forge.cli.environment import add_database_options
from forge.orchestration import workshop
from forge.startup.context import ApplicationContext


def configure(parser: argparse.ArgumentParser) -> None:
    parser.add_argument("view", choices=tuple(view.lower() for view in workshop.VIEWS))
    parser.add_argument(
        "--search", default="", help="Literal substring of summary, IDs or outcome."
    )
    parser.add_argument("--offset", type=int, default=0, help="Skip this many matching records.")
    parser.add_argument("--limit", type=int, default=25, help="Page size from 1 to 100.")
    parser.add_argument("--id", help="Inspect a single record by its full ID.")
    add_database_options(parser)
    parser.set_defaults(service_handler=run)


def run(arguments: argparse.Namespace, context: ApplicationContext) -> int:
    view = arguments.view.title()
    page = asyncio.run(
        workshop.browse(
            context.paths.root,
            view,
            testing=context.testing,
            search=arguments.search,
            offset=arguments.offset,
            limit=arguments.limit,
            identity=arguments.id,
        )
    )
    next_offset = arguments.offset + len(page.records) if page.more else None
    if arguments.as_json:
        print(
            json.dumps(
                {
                    "schema_version": 1,
                    "view": view,
                    "notice": workshop.HISTORY,
                    "next_offset": next_offset,
                    **asdict(page),
                }
            )
        )
        return 0
    lines = [workshop.HISTORY, f"{view} · registry {page.registry}"]
    for item in page.records:
        lines.extend(
            (
                f"{item.id}  {item.recorded_at}",
                f"  {item.implementation} · {item.contract} · {item.state} · {item.summary}",
            )
        )
        if item.evidence is not None:
            lines.extend(
                (
                    f"Binding  {item.binding or '—'}",
                    f"Revision  {item.revision or '—'}",
                    f"Verification  {item.verification or '—'}",
                    item.evidence,
                )
            )
    if not page.records:
        lines.append("No matching records.")
    if next_offset is not None:
        lines.append(f"Next page with --offset {next_offset}")
    context.console.print(Text("\n".join(lines)))
    return 0
