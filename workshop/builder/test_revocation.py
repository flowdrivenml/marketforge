"""Generated answers are scoped to one successfully maintained publication."""

import pytest

from workshop.builder.artifact import build
from workshop.builder.depth_peers import run_peer
from workshop.builder.plan import resolve
from workshop.builder.test_depth import BASE, STORE


@pytest.mark.asyncio
async def test_prefix_replacement_and_failed_maintenance() -> None:
    spec = BASE.model_copy(update={"analytics": "prefix", "quote_scale": 2})
    artifact = await build(await resolve(spec), store=STORE)
    lines = run_peer(artifact.executable, "bybit-restart")
    assert [line.split()[0] for line in lines] == [
        "published",
        "invalidated",
        "unverified",
        "published",
        "invalidated",
    ]
    assert "ordinal: 1 " in lines[0] and "quote: 2000," in lines[0]
    assert "ordinal: 2 " in lines[3] and "quote: 5400," in lines[3]
    assert "last: Some(1)" in lines[3]
    assert all("generation: 1" in line for line in lines)
    failed = run_peer(artifact.executable, "bybit-inexact")
    assert [line.split()[0] for line in failed] == ["published", "invalidated"]
    assert "ordinal: 1 " in failed[0] and "quote: 2000," in failed[0]
