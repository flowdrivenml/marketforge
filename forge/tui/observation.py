"""Read-only local producer reports. The viewer owns only the refresh schedule."""

from pathlib import Path
from typing import cast

from textual import on, work
from textual.app import ComposeResult
from textual.binding import Binding
from textual.containers import Horizontal, Vertical, VerticalScroll
from textual.screen import ModalScreen
from textual.widgets import Button, Input, Static

from forge.historical.archives.storage.files import disk
from forge.orchestration import observation
from forge.shared.errors import MarketForgeError
from forge.tui.clipboard import safe_text
from forge.tui.inspection import fields
from forge.tui.screens import WorkspaceHost


class Observation(ModalScreen[None]):
    BINDINGS = [
        Binding("escape", "back", "Back"),
        Binding("ctrl+r", "read_report", "Refresh", priority=True),
        Binding("f5", "follow", "Auto refresh"),
    ]

    def __init__(self) -> None:
        super().__init__()
        self.following = ""
        self.reading = False
        self.request = 0
        self.pending: Path | None = None

    def compose(self) -> ComposeResult:
        with Vertical(classes="dialog dialog-large"):
            yield Static("Local report · Live, bootstrap and collector", classes="dialog-title")
            yield Input(placeholder="Path to a local observation file", id="report-path")
            yield Static(
                "Recorded values only · Age at read · Process liveness and ownership unknown"
            )
            with VerticalScroll(classes="dialog-body"):
                yield Static(
                    "Choose health.json, shutdown.json, complete-v1 or a saved bootstrap result.",
                    id="report-fields",
                    markup=False,
                )
            with Horizontal(classes="dialog-buttons"):
                yield Button("Back", id="report-back")
                yield Button("Refresh (Ctrl+R)", id="report-refresh", variant="primary")
                yield Button("Auto 2s (F5)", id="report-auto")

    def on_mount(self) -> None:
        self.query_one(Input).focus()
        self.set_interval(2, self.tick)

    def visible_here(self) -> bool:
        return self.is_mounted and cast(WorkspaceHost, self).app.screen is self

    def tick(self) -> None:
        if self.following and not self.reading and self.visible_here():
            if self.following == self.query_one(Input).value:
                self.action_read_report()

    def pause(self) -> None:
        self.request += 1
        self.pending = None
        self.following = ""
        self.query_one("#report-auto", Button).label = "Auto 2s (F5)"

    @on(Input.Changed)
    def change_file(self) -> None:
        self.pause()
        self.query_one("#report-fields", Static).update("Press Enter to read this file.")

    def action_back(self) -> None:
        self.pause()
        self.dismiss(None)

    def action_follow(self) -> None:
        if self.following:
            self.pause()
            return
        self.following = self.query_one(Input).value
        if self.following:
            self.query_one("#report-auto", Button).label = "Pause (F5)"
        self.action_read_report()

    def on_button_pressed(self, event: Button.Pressed) -> None:
        event.stop()
        if event.button.id == "report-back":
            self.action_back()
        elif event.button.id == "report-auto":
            self.action_follow()
        else:
            self.action_read_report()

    @on(Input.Submitted)
    def action_read_report(self) -> None:
        value = self.query_one(Input).value
        if not value:
            self.query_one("#report-fields", Static).update("Enter a local file path.")
            return
        self.request += 1
        self.pending = Path(value)
        if not self.reading:
            self.reading = True
            self.load_report()

    @work(group="observation")
    async def load_report(self) -> None:
        # Coalesce rapid manual requests while keeping a single disk read in flight.
        try:
            while self.pending is not None and self.visible_here():
                request, path = self.request, self.pending
                self.pending = None
                try:
                    content = fields(await disk(observation.read, path))
                except MarketForgeError as exc:
                    content = safe_text(str(exc))
                if self.visible_here() and request == self.request:
                    self.query_one("#report-fields", Static).update(content)
        finally:
            self.reading = False
