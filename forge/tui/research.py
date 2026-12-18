"""Review a Data basket before explicitly publishing a Lab notebook."""

from __future__ import annotations

import asyncio
import json
from collections.abc import Sequence
from copy import deepcopy
from typing import TYPE_CHECKING

from forge.historical.archives.storage.files import disk
from forge.lab import handoff, projects
from forge.lab.projects import templates
from forge.shared import templates as catalogue
from forge.shared.errors import MarketForgeError
from forge.shared.ownership import WorkspaceOwnership
from forge.shared.presentation.template import requirements
from forge.tui import lab
from forge.tui.actions import Action, Field, Values
from forge.tui.controller import document
from forge.tui.resources import Row
from forge.tui.screens import Confirm, Detail, EntityChoices, EntityPicker, Form

if TYPE_CHECKING:
    from forge.tui.app import ForgeApp

_TITLE = "Use in Research"


class _Dismissed(Exception):
    """The user backed out or the source view changed."""


def _form(item: templates.Notebook, groups: Sequence[handoff.Group]) -> Form:
    fields = [Field("name", "Notebook name", required=True)]
    for i, group in enumerate(groups, 1):
        request = group.members[0].request
        fields.extend(
            (
                Field(
                    f"clock-{i}",
                    f"{i}. {request.stream_id} · clock",
                    "choice",
                    choices=("event_timestamp_ns", "system_timestamp_ns"),
                    default=request.time_field,
                    required=True,
                    help=group.label,
                ),
                Field(
                    f"start-{i}",
                    f"{i}. Start ns (inclusive)",
                    "integer",
                    default="" if request.start is None else request.start,
                ),
                Field(
                    f"end-{i}",
                    f"{i}. End ns (exclusive)",
                    "integer",
                    default="" if request.end is None else request.end,
                ),
            )
        )
    for key, spec in item.descriptor.parameters.items():
        fields.append(
            Field(
                f"param-{key}",
                f"{key} · JSON {spec.type}",
                required=spec.required,
                default="" if spec.default is None else json.dumps(spec.default),
                help=f"{spec.description}\nAllowed: {spec.allowed or 'any within bounds'}\n"
                f"Minimum: {spec.minimum} · maximum: {spec.maximum}",
            )
        )
    return Form(
        Action(_TITLE, "Data", tuple(fields)),
        local=True,
        initial_focus="name",
        submit_label="Preview",
    )


def _intervals(groups: Sequence[handoff.Group], values: Values) -> tuple[handoff.Group, ...]:
    def bound(key: str) -> int | None:
        return int(values[key]) if values.get(key, "") != "" else None

    return tuple(
        group.interval(
            start=bound(f"start-{i}"), end=bound(f"end-{i}"), time_field=str(values[f"clock-{i}"])
        )
        for i, group in enumerate(groups, 1)
    )


def _scope(group: handoff.Group) -> str:
    request = group.members[0].request
    start = request.start if request.start is not None else "unbounded"
    end = request.end if request.end is not None else "unbounded"
    return f"{group.label}\n{request.time_field} [{start}, {end}) ns"


class Handoff:
    """Snapshot the menu target, including values replaced under the same row ID."""

    def __init__(self, app: ForgeApp, row: Row):
        self.app = app
        self.row, self.rows = deepcopy((row, app.selected_rows(row)))
        self.selection = app.state.selection
        self.paths = app.context.paths
        self.view, self.version = app.view, app.version
        self.registry, self.testing = app.database_id, app.context.testing
        self.lab_project = app.lab_project

    def start(self) -> None:
        self.app.run_worker(self.run(), exit_on_error=False)

    def fresh(self) -> bool:
        app = self.app
        return (
            app.area == "Data"
            and app.view == self.view
            and app.version == self.version
            and app.screen is app.root_screen
            and app.context.paths == self.paths
            and app.database_id == self.registry
            and app.context.testing == self.testing
            and app.lab_project == self.lab_project
            and app.state.selection == self.selection
            and app.state.rows.get(self.row.id) == self.row
            and app.selected_rows(self.row) == self.rows
            and all(app.state.rows.get(row.id, row) == row for row in self.rows)
        )

    def check(self) -> None:
        if not self.fresh():
            raise _Dismissed

    async def pick[T](self, title: str, items: Sequence[tuple[str, T]]) -> T:
        self.check()
        if not items:
            raise ValueError(f"No available {title}.")
        if len(items) == 1:
            return items[0][1]

        async def search(term: str) -> EntityChoices:
            return tuple(
                (label, str(i))
                for i, (label, _) in enumerate(items)
                if term.casefold() in label.casefold()
            )[:100]

        choice = await self.app.push_screen_wait(EntityPicker(title, search, ""))
        self.check()
        if choice is None:
            raise _Dismissed
        return items[int(choice)][1]

    def projects(self) -> list[tuple[str, projects.Project]]:
        inventory = projects.discover(self.paths, limit=4096)
        invalid = {issue.directory for issue in inventory.issues}
        return [(f"{p.name} · {p.id}", p) for p in inventory.projects if p.directory not in invalid]

    async def run(self) -> None:
        app = self.app
        if app.recipe_activation or app.editor_open or not self.fresh():
            return
        app.recipe_activation = True
        try:
            await self.review()
        except _Dismissed:
            return
        except Exception as error:
            if self.fresh():
                app.push_screen(Detail(_TITLE, str(error), raw=True, error=True))
        finally:
            app.recipe_activation = False

    async def review(self) -> None:
        if self.view == "Raw":
            raise ValueError("Normalize Raw data before using it in Research.")
        if self.registry is None:
            raise ValueError("Wait for the registry identity to be verified.")
        options = await handoff.choices(
            self.paths,
            self.view,
            [document(row.value) for row in self.rows],
            registry=self.registry,
            testing=self.testing,
        )
        selected = [
            await self.pick(f"member for row {i}", [(group.label, group) for group in members])
            for i, members in enumerate(options, 1)
        ]
        project = await self.pick("Lab project", await disk(self.projects))
        available = await disk(templates.inventory, self.paths, project)
        reference = await self.pick(
            "notebook template", [(t.reference, t.reference) for t in available]
        )
        item = catalogue.resolve(available, reference)
        values = await self.app.push_screen_wait(_form(item, selected))
        self.check()
        if not values:
            return
        groups = _intervals(selected, values)
        name = str(values["name"])
        params: dict[str, object] = dict(
            item.descriptor.resolve(
                {
                    key: json.loads(str(values[f"param-{key}"]))
                    for key in item.descriptor.parameters
                    if values.get(f"param-{key}", "") != ""
                }
            )
        )
        args = (self.paths, project.id, name, reference, params)
        preview = await handoff.preview(*args, groups)
        await disk(lab.current, self.paths, project)
        self.check()
        if preview.fingerprint != item.fingerprint:
            raise MarketForgeError("The template changed. Start again.")
        target = f"{project.name} · {project.id}\n{preview.notebook}"
        detail = "\n\n".join(
            (
                target,
                f"{self.view} · {'testing' if self.testing else 'production'} · {self.registry}",
                *(_scope(group) for group in groups),
                f"{preview.reference}\n{preview.fingerprint}",
                requirements(preview.parameters, preview.dependencies),
                f"Create one notebook with {preview.cells} cells including the data setup cell. "
                "No cells run and no server starts.",
            )
        )
        if not await self.app.push_screen_wait(Confirm(_TITLE, detail, confirm_label="Create")):
            return
        self.check()
        checked = await handoff.validate(self.paths, groups)
        self.check()

        def publish() -> None:
            with WorkspaceOwnership(self.paths):
                lab.current(self.paths, project)
                self.app.call_from_thread(self.check)
                handoff.publish(*args, checked, preview.preview)

        try:
            await disk(publish)
        except (OSError, asyncio.CancelledError):
            if preview.notebook.name in await disk(projects.notebooks, project):
                self.app.notify(
                    f"Destination exists. Check before retrying: {target}", severity="warning"
                )
            raise
        self.app.notify(f"Created {target}")
        self.check()
        if await self.app.push_screen_wait(
            Confirm(
                "Notebook created",
                target,
                confirm_label="View notebooks",
                back_label="Stay in Data",
            )
        ):
            self.check()
            from forge.tui.app import ViewState

            identity = f"{project.id}:{preview.notebook.name}"
            self.app.select_lab(project.id)
            self.app.states[("Lab", "Notebooks", False)] = ViewState(
                filter=identity, selection=identity
            )
            await self.app.switch("Lab", "Notebooks")
