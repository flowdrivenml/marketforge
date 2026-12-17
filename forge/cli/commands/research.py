"""Local project commands."""

import argparse
import json
from dataclasses import asdict

from rich.text import Text

from forge.lab import projects
from forge.shared.errors import MarketForgeError
from forge.startup.context import ApplicationContext


def configure(parser: argparse.ArgumentParser) -> None:
    commands = parser.add_subparsers(dest="research_command", required=True)
    commands.add_parser("list", help="List local research projects and discovery issues.")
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
    parser.set_defaults(service_handler=run)


def _line(project: projects.Project) -> str:
    return f"{project.name}  {project.id}  {project.directory}"


def run(arguments: argparse.Namespace, context: ApplicationContext) -> int:
    paths = context.paths
    action = arguments.research_command
    payload: dict[str, object] = {"schema_version": 1}
    if action == "open":
        if arguments.as_json:
            raise MarketForgeError("Interactive JupyterLab is incompatible with --json.")
        projects.open_lab(paths, arguments.project)
        return 0
    if action == "list":
        inventory = projects.discover(paths)
        payload.update(asdict(inventory))
        lines = [_line(p) for p in inventory.projects]
        lines.extend(f"{issue.directory}: {issue.reason}" for issue in inventory.issues)
        message = "\n".join(lines) or "No local research projects."
    elif action == "notebook":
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
