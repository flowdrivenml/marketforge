"""Generated depth sessions use native transport defaults and JSON controls."""

from unittest.mock import patch

import pytest

from workshop.builder import depth
from workshop.builder.plan import resolve
from workshop.builder.test_depth import BASE
from workshop.conformance.bybit_reset import fixture


@pytest.mark.asyncio
async def test_transport_contracts() -> None:
    streamed = await resolve(BASE)
    assert "snapshot" not in streamed.nodes
    spec = fixture("prefix", 2)
    original = await resolve(spec)
    rows = {k.removeprefix("0."): v.candidate.binding for k, v in original.nodes.items()}
    for role, section, field, value, reason in (
        (
            "feed",
            "capabilities",
            "control",
            {"format": "sbe"},
            "0.feed -> session: mismatched control",
        ),
        (
            "socket",
            "configuration",
            "max_frame_bytes",
            1,
            "socket -> session: mismatched default max_frame_bytes",
        ),
        (
            "socket",
            "capabilities",
            "single_frame_payload_limit",
            0,
            "socket -> session: mismatched single_frame_payload_limit",
        ),
        (
            "snapshot",
            "configuration",
            "max_response_bytes",
            1,
            "snapshot -> session: mismatched default max_response_bytes",
        ),
    ):
        altered = rows[role].model_copy(deep=True)
        getattr(altered, section)[field] = value
        with patch.object(depth, "_select", return_value={**rows, role: altered}):
            with pytest.raises(ValueError, match=reason):
                await resolve(spec)
