"""Construct consistently configured CLI consoles."""

from __future__ import annotations

import sys
from typing import Literal, TextIO

from rich.console import Console
from rich.style import Style

from forge.shared.config.models import PresentationSettings
from forge.shared.terminal.theme import build_theme


def create_console(
    settings: PresentationSettings | None = None,
    *,
    stderr: bool = False,
    stream: TextIO | None = None,
) -> Console:
    """Create a console for human-readable application output.

    Automatic mode respects NO_COLOR and disables terminal styling
    for redirected streams. Explicit color choices override detection.
    """
    selected = settings if settings is not None else PresentationSettings()
    output = stream if stream is not None else (sys.stderr if stderr else sys.stdout)

    color_system: Literal["auto", "truecolor"] | None = "auto"
    force_terminal = output.isatty()
    no_color: bool | None = None

    if selected.color == "always":
        color_system = "truecolor"
        force_terminal = True
        no_color = False
    elif selected.color == "never":
        color_system = None
        no_color = True

    console = Console(
        file=output,
        theme=build_theme(),
        color_system=color_system,
        force_terminal=force_terminal,
        force_jupyter=False,
        no_color=no_color,
        markup=False,
        highlight=False,
        emoji=False,
    )
    # Rich caches ANSI codes on shared style objects. Include the resolved
    # palette in the base style identity when consoles share one interpreter.
    console.style = console.get_style("mf.body") + Style(meta={"palette": console.color_system})
    return console
