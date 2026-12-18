"""Local project commands."""

import argparse
import asyncio
import json
from dataclasses import asdict
from pathlib import Path
from uuid import UUID

from rich.text import Text

from forge.cli.commands.template import parameters
from forge.features import workloads
from forge.lab import Research, projects, tracking
from forge.lab.projects import templates
from forge.shared.errors import MarketForgeError
from forge.startup.context import ApplicationContext


def configure(parser: argparse.ArgumentParser) -> None:
    commands = parser.add_subparsers(dest="research_command", required=True)
    commands.add_parser("list", help="List local research projects and discovery issues.")
    replay = commands.add_parser("replay", help="Run a managed local Spectra or paper workload.")
    replay.add_argument("target", choices=("spectra", "paper"))
    replay.add_argument("input", type=Path, help="Local JSON workload file.")
    snapshots = commands.add_parser("snapshots", help="List or verify local unregistered results.")
    snapshots.add_argument("project", help="Project name or UUID.")
    snapshots.add_argument("run", nargs="?", help="Run UUID to verify, including artifacts.")
    snapshots.add_argument("--offset", type=int, help="Skip this many candidates.")
    snapshots.add_argument("--limit", type=int, help="Page size from 1 to 100 (default 25).")
    init = commands.add_parser("init", help="Create a local research project.")
    init.add_argument("name", help="New project name.")
    for action, description in (
        ("show", "Show local project metadata."),
        ("notebook", "Create an empty Python notebook."),
        ("open", "Launch local JupyterLab in the project directory."),
    ):
        command = commands.add_parser(action, help=description)
        command.add_argument("project", help="Project name or UUID.")
        if action == "notebook":
            command.add_argument("name", help="Notebook name without the extension.")
            command.add_argument("--template", help="Template name or qualified reference.")
            command.add_argument(
                "--param",
                action="append",
                default=[],
                metavar="NAME=JSON",
                help="Set a declared parameter.",
            )
            mode = command.add_mutually_exclusive_group()
            mode.add_argument(
                "--preview", action="store_true", help="Show destination and confirmation digest."
            )
            mode.add_argument("--confirm", metavar="DIGEST", help="Publish the previewed notebook.")
    parser.set_defaults(service_handler=run)


def _line(project: projects.Project) -> str:
    return f"{project.name}  {project.id}  {project.directory}"


def _snapshots(
    arguments: argparse.Namespace, context: ApplicationContext, payload: dict[str, object]
) -> str:
    paths = context.paths
    project = Research.open(arguments.project, root=paths.root, data_root=paths.data_root)
    if arguments.run is not None:
        if arguments.offset is not None or arguments.limit is not None:
            raise MarketForgeError("Paging options apply only to snapshot listings.")
        try:
            run = UUID(arguments.run)
            if str(run) != arguments.run:
                raise ValueError
        except ValueError as exc:
            raise MarketForgeError("Expected a canonical run UUID.") from exc
        try:
            saved = tracking.inspect(project, run)
        except (ValueError, OSError) as exc:
            raise MarketForgeError(
                f"Cannot verify snapshot {run}. Check its manifest and files."
            ) from exc
        payload.update(manifest=saved.manifest, changes=saved.changes)
        return "Verified local snapshot (unregistered)\n" + json.dumps(payload, indent=2)
    try:
        page = tracking.discover(
            project,
            offset=arguments.offset if arguments.offset is not None else 0,
            limit=arguments.limit if arguments.limit is not None else 25,
        )
    except ValueError as exc:
        raise MarketForgeError(str(exc)) from exc
    payload.update(asdict(page))
    lines = ["Unregistered local snapshots (manifest only)"]
    lines.extend(
        f"{item.run_id}  {item.created_ns} ns  {item.metrics} metrics  {item.artifacts} artifacts"
        for item in page.summaries
    )
    lines.extend(f"{ascii(issue.entry)}  {issue.reason}" for issue in page.issues)
    if not page.summaries and not page.issues:
        lines.append("No snapshots on this page.")
    if page.next_offset is not None:
        lines.append(f"Continue with --offset {page.next_offset}")
    if page.truncated:
        lines.append("Incomplete inventory. Directory scan limit reached.")
    return "\n".join(lines)


def run(arguments: argparse.Namespace, context: ApplicationContext) -> int:
    paths = context.paths
    action = arguments.research_command
    payload: dict[str, object] = {"schema_version": 1}
    if action == "open":
        if arguments.as_json:
            raise MarketForgeError("Interactive JupyterLab is incompatible with --json.")
        projects.open_lab(paths, arguments.project)
        return 0
    if action == "replay":
        request = workloads.read(arguments.target, arguments.input)
        payload = asyncio.run(workloads.run(paths, arguments.target, request))
        message = json.dumps(payload, indent=2)
    elif action == "snapshots":
        message = _snapshots(arguments, context, payload)
    elif action == "list":
        inventory = projects.discover(paths)
        payload.update(asdict(inventory))
        lines = [_line(p) for p in inventory.projects]
        lines.extend(f"{issue.directory}: {issue.reason}" for issue in inventory.issues)
        message = "\n".join(lines) or "No local research projects."
    elif action == "notebook" and arguments.template is not None:
        if not arguments.preview and arguments.confirm is None:
            raise MarketForgeError("Choose --preview or --confirm DIGEST with --template.")
        result = templates.generate(
            paths,
            arguments.project,
            arguments.name,
            arguments.template,
            parameters(arguments.param),
            arguments.confirm,
        )
        payload.update(asdict(result), published=not arguments.preview)
        message = f"{result.reference}  {result.cells} cells\n{result.notebook}"
        if arguments.preview:
            message += f"\nConfirm with --confirm {result.preview}"
    elif action == "notebook":
        if arguments.param or arguments.preview or arguments.confirm is not None:
            raise MarketForgeError("Specify --template for template options.")
        path = projects.notebook(paths, arguments.project, arguments.name)
        payload["notebook"] = path
        message = str(path)
    else:
        project = (
            projects.initialize(paths, arguments.name)
            if action == "init"
            else projects.resolve(paths, arguments.project)
        )
        payload["project"] = asdict(project)
        message = _line(project)
    if arguments.as_json:
        print(json.dumps(payload, default=str))
    else:
        context.console.print(Text(message))
    return 0
