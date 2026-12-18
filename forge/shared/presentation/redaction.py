"""Redact named credential fields when presenting structured history."""

import re
from typing import cast

_SENSITIVE_FIELD = re.compile(
    r"(?i)password|credential|authorization|secret|token|(?:^|_)dsn$|database_url|api[_-]?key"
)


def sensitive_field(name: str) -> bool:
    return _SENSITIVE_FIELD.search(name) is not None


def redact_fields(item: object) -> object:
    if isinstance(item, dict):
        return {
            k: "[redacted]" if sensitive_field(k) else redact_fields(v)
            for k, v in cast(dict[str, object], item).items()
        }
    if isinstance(item, list):
        return [redact_fields(v) for v in cast(list[object], item)]
    return item
