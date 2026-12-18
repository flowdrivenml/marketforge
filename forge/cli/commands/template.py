"""Manage local notebook templates without executing notebook content."""

import argparse
import json
from pathlib import Path

from rich.text import Text

from forge.lab import projects
from forge.lab.projects import bundles, templates
from forge.shared.errors import MarketForgeError
from forge.shared.templates import Template, resolve
from forge.startup.context import ApplicationContext


def configure(parser: argparse.ArgumentParser) -> None:
    commands = parser.add_subparsers(dest="template_command", required=True)
    for action, help_text in (
        ("list", "List notebook and project templates."),
        ("show", "Show a template descriptor and source fingerprint."),
        ("validate", "Validate template structure without running cells."),
        ("create", "Import a notebook or selected project files."),
    ):
        sub = commands.add_parser(action, help=help_text)
        sub.add_argument(
            "--project", help="Include the selected project's templates or import there."
        )
        if action != "list":
            sub.add_argument("reference", help="Template name or qualified reference.")
        if action == "create":
            sub.add_argument(
                "--include",
                action="append",
                default=[],
                help="Relative project file to import. Repeat to select more.",
            )
            sub.add_argument(
                "--from",
                dest="source",
                required=True,
                type=Path,
                help="Existing .ipynb file or project directory with --include.",
            )
    parser.set_defaults(service_handler=run)


def run(arguments: argparse.Namespace, context: ApplicationContext) -> int:
    paths = context.paths
    project = projects.resolve(paths, arguments.project) if arguments.project is not None else None
    action = arguments.template_command
    output: dict[str, object] = {"schema_version": 1}
    if action == "create":
        if arguments.include:
            if project:
                raise MarketForgeError("Project bundles are workspace templates.")
            path = bundles.create(paths, arguments.reference, arguments.source, arguments.include)
        else:
            path = templates.create(paths, project, arguments.reference, arguments.source)
        output["path"] = str(path)
        message = str(path)
    else:
        items: list[Template] = [*templates.inventory(paths, project), *bundles.inventory(paths)]
        if action == "list":
            refs = sorted(i.reference for i in items)
            output["templates"] = refs
            message = "\n".join(refs)
        else:
            item = resolve(items, arguments.reference)
            if action == "validate":
                if isinstance(item, templates.Notebook):
                    templates.validate(item)
                elif isinstance(item, bundles.Bundle):
                    bundles.validate(item)
                output["valid"] = True
            output.update(
                reference=item.reference,
                fingerprint=item.fingerprint,
                descriptor=item.descriptor.model_dump(),
            )
            message = json.dumps(output, indent=2)
    if arguments.as_json:
        print(json.dumps(output))
    else:
        context.console.print(Text(message))
    return 0


def parameters(values: list[str]) -> dict[str, object]:
    result: dict[str, object] = {}
    for text in values:
        name, sep, value = text.partition("=")
        if not name or not sep or name in result:
            raise MarketForgeError("Use each --param NAME=JSON once.")
        try:
            result[name] = json.loads(value)
        except (ValueError, RecursionError) as exc:
            raise MarketForgeError("Expected a JSON parameter value.") from exc
    return result
