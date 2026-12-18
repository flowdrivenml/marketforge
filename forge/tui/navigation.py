"""Ordered, side-effect-free built-in workspace destinations."""

from collections.abc import Iterator
from dataclasses import dataclass
from typing import Literal

from forge.tui import catalogue, workspace_dashboard
from forge.tui.configuration_screen import CONFIG_TABS


@dataclass(frozen=True, slots=True)
class Area:
    name: str
    views: tuple[str, ...]
    placeholder: str = "Search"
    refresh: Literal["overview", "editor", "rows"] = "rows"


@dataclass(frozen=True, slots=True)
class Destination:
    area: Area
    view: str
    raw_complete: bool = False

    @property
    def state_key(self) -> tuple[str, str, bool]:
        return self.area.name, self.view, self.raw_complete


class Navigation:
    def __init__(self, *areas: Area) -> None:
        self.areas = {area.name: area for area in areas}
        if not areas or len(self.areas) != len(areas):
            raise ValueError("Expected distinct workspace areas")
        for area in areas:
            if not area.views or len(set(area.views)) != len(area.views):
                raise ValueError(f"Expected distinct views in {area.name}")

    def resolve(
        self, area: str, view: str | None = None, *, raw_complete: bool = False
    ) -> Destination:
        entry = self.areas[area]
        label = view if view in entry.views else entry.views[0]
        return Destination(entry, label, raw_complete and (area, label) == ("Data", "Raw"))

    def commands(self) -> Iterator[tuple[str, str, str]]:
        for area in self.areas.values():
            for view in area.views:
                yield f"Go to {area.name} · {view}", area.name, view


NAVIGATION = Navigation(
    Area("Overview", ("Workspace",), refresh="overview"),
    Area(
        "Workflows",
        (
            "Pipeline",
            "Acquisition",
            "Normalization",
            "Merge",
            "Conversion",
            "Import",
            "Registration",
        ),
        "Find recipe",
    ),
    Area("Data", workspace_dashboard.STAGES, "Find data"),
    Area("Markets", ("Instruments", "Rankings", "Policies"), "Search instruments"),
    Area("Catalogue", tuple(catalogue.LABELS), "Search catalogue"),
    Area("Runs", ("Retained", "Indexed", "Owned"), "Find retained run"),
    Area("Configs", tuple(CONFIG_TABS), refresh="editor"),
    Area("Instances", ("Builds", "Releases", "Plans"), "Find assessment, build, role or profile"),
    Area(
        "Lab",
        ("Projects", "Notebooks", "Snapshots", "Studies", "Results"),
        "Find project or notebook",
    ),
    Area(
        "Workshop",
        ("Components", "Validation", "Benchmarks"),
        "Find implementation, binding or verification",
    ),
)
AREAS = tuple(NAVIGATION.areas)
VIEWS = {name: area.views for name, area in NAVIGATION.areas.items()}
