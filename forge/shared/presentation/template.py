"""Review the resolved inputs and declared prerequisites before publishing."""

import json
from collections.abc import Mapping

from forge.shared.presentation.redaction import redact_fields


def requirements(parameters: Mapping[str, object], dependencies: dict[str, object]) -> str:
    return (
        f"Parameters: {json.dumps(redact_fields(parameters), sort_keys=True)}\n"
        f"Dependencies (declarations only): {json.dumps(dependencies, sort_keys=True)}"
    )
