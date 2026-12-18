"""Cross-resource navigation without creating a second execution index."""

import json
from collections.abc import Callable, Mapping
from typing import TYPE_CHECKING

from rich.markup import escape

from forge.historical.archives.storage.files import disk
from forge.lab import Research, projects
from forge.lab.optimization import Selection
from forge.lab.tracking import registry
from forge.shared.errors import MarketForgeError
from forge.shared.paths import ProjectPaths
from forge.shared.presentation.redaction import redact_fields
from forge.tui import lab
from forge.tui.clipboard import safe_text
from forge.tui.controller import document
from forge.tui.inspection import ActionMenu
from forge.tui.observation import Observation
from forge.tui.resources import Row
from forge.tui.screens import Detail

if TYPE_CHECKING:
    from forge.tui.app import ForgeApp

_REPORTS = "Live, bootstrap and collector · local"
_PROJECT_VIEWS = {
    "Experiment snapshots · local": "Snapshots",
    "Studies and trials · local": "Studies",
    "Research results · registry": "Results",
}
_DESTINATIONS = {
    "Owned by this session": ("Runs", "Owned"),
    "Projects · local": ("Lab", "Projects"),
    "Build assessments · local": ("Instances", "Builds"),
    "Release attempts · local fixtures": ("Instances", "Releases"),
    "Validation history · registry": ("Workshop", "Validation"),
    "Benchmark history · registry": ("Workshop", "Benchmarks"),
}


async def choose(app: "ForgeApp") -> None:
    """Let the producer resolve current records after an explicit navigation."""
    context, version = app.context, app.version

    def current() -> bool:
        return app.context is context and app.version == version and app.screen == app.root_screen

    if app.area not in {"Overview", "Runs"} or not current():
        return
    try:
        page = await disk(lab.page, context.paths, "Projects", None, "", 0, 4096)
        available = [r.value for r in page.rows if isinstance(r.value, projects.Project)]
        count = "1 project" if len(available) == 1 else f"{len(available)} projects"
        if len(available) != len(page.rows):
            count += " · issues in Lab"
    except (MarketForgeError, OSError):
        count, available = "Project inventory unavailable", []
    if not current():
        return
    controller = app.controller
    latest = controller.current
    options = [*_DESTINATIONS, _REPORTS]
    if available:
        options[2:2] = _PROJECT_VIEWS
    if latest:
        label = "Active" if controller.active() else "Latest"
        title = safe_text(latest.title)[:32]
        state = safe_text(latest.state)[:15]
        options.insert(0, escape(f"{label} · {title} · {state}"))
    choice = await app.push_screen_wait(ActionMenu(f"Run sources · {count}", tuple(options)))
    if not choice or not current():
        return
    if choice == _REPORTS:
        app.push_screen(Observation())
        return
    if choice in _DESTINATIONS:
        await app.switch(*_DESTINATIONS[choice])
        return
    if latest and choice == options[0]:
        if latest is controller.current or any(latest is op for op in controller.history):
            app.show_operation(latest)
        else:
            app.notify("The selected operation left session history.", severity="warning")
        return

    # Select explicitly, even with one project. Registry reads start only in Results.
    offset = 0
    while current():
        entries = {
            f"{project.name[:20]} · {project.id}": project
            for project in available[offset : offset + 10]
        }
        labels = list(entries)
        if offset:
            labels.append("Previous projects")
        if offset + 10 < len(available):
            labels.append("Next projects")
        selected = await app.push_screen_wait(ActionMenu(choice, tuple(labels)))
        if not selected or not current():
            return
        if selected in entries:
            try:
                project = await disk(lab.current, context.paths, entries[selected])
            except (MarketForgeError, OSError):
                if current():
                    app.notify("Project changed. Open Run sources again.", severity="warning")
                return
            if not current():
                return
            app.select_lab(project.id)
            await app.switch("Lab", _PROJECT_VIEWS[choice])
            return
        offset += 10 if selected == "Next projects" else -10


def _trial(paths: ProjectPaths, project_id: str, payload: Mapping[str, object]) -> str:
    """Retain the immutable selection and distinguish the current local observation."""
    chosen = Selection.model_validate_json(json.dumps(payload["selection"], allow_nan=False))
    if str(chosen.definition.project_id) != project_id:
        raise ValueError("Selected trial belongs to a different project.")
    project = Research.open(project_id, root=paths.root, data_root=paths.data_root)
    observation = registry.observe_trial(project, chosen, count_completed=False)
    evidence = {
        "study": str(chosen.definition.study_id),
        "trial": chosen.trial_number,
        "state": chosen.state,
        "method": chosen.method,
        "backend_version": chosen.backend_version,
        "baseline": chosen.baseline_digest or chosen.definition.digest,
        "completed_at_selection": chosen.completed,
        "at_registration": payload.get("trial_observation"),
        "local_history": observation,
        "parameters": chosen.parameters,
        "objectives": chosen.objectives,
        "constraints": chosen.constraints,
        "registered_run": payload.get("run_id"),
        "registered_artifacts": payload.get("artifacts"),
        "definition": chosen.definition.model_dump(mode="json"),
    }
    text = json.dumps(redact_fields(evidence), indent=2, ensure_ascii=False)
    if len(text) > 64000:
        text = text[:64000] + "\nDisplay truncated. Inspect full values with the Lab API."
    return text


def trial_links(
    app: "ForgeApp", row: Row, result: Mapping[str, object], valid: Callable[[], bool]
) -> dict[str, Callable[[], object]]:
    """Follow a checked registration to the precise trial, never a search by name."""
    item = row.value
    payload = document(result.get("payload"))
    if (
        payload.get("selection") is None
        or not isinstance(item, lab.History)
        or not item.registry
        or item.project != result.get("project_id")
        or item.digest != result.get("digest")
        or row.name != result.get("result_id")
    ):
        return {}
    context, version, request = app.context, app.version, app.local_detail_version

    def current() -> bool:
        return (
            app.context is context
            and app.version == app.local_page_version == version
            and app.local_detail_version == request
            and app.screen == app.root_screen
            and valid()
        )

    async def inspect() -> None:
        if not current():
            return
        failed = False
        try:
            text = await disk(_trial, context.paths, item.project, payload)
        except (OSError, ValueError, MarketForgeError):
            text = "Cannot match the registered trial to this project and local study."
            failed = True
        if current():
            app.push_screen(Detail(f"Selected trial · {row.name}", text, raw=True, error=failed))

    return {"Selected trial": lambda: app.run_worker(inspect())}
