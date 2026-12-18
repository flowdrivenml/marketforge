"""Spectra replay uses the same named JSON documents through Forge and Rust."""

import json
from pathlib import Path

import pytest

from forge.features import workloads
from forge.shared.errors import MarketForgeError
from forge.shared.paths import ProjectPaths
from forge.tests.integration.cli.test_replay import install


@pytest.mark.engine
@pytest.mark.asyncio
async def test_named_spectra_replay(workspace: Path) -> None:
    paths = ProjectPaths.resolve(root=workspace)
    install(paths, "spectra")
    path = workspace / "trades.json"
    trade = r'{"time_ns":1,"price":5,"quantity":3,"side":"b\u0075y"}'
    valid = (
        '{"version":1,"stream":"test","price_scale":0,"quantity_scale":0,"sampling":"ticks","threshold":1,"trades":['
        + trade
        + "]}"
    )
    path.write_text(valid)
    result = await workloads.run(paths, "spectra", workloads.read("spectra", path))
    assert result["report"]["bars"][0]["buy_volume"] == 3
    for bad in (
        json.dumps(list(json.loads(valid).values())),
        valid.replace(trade, '[1,5,3,"buy"]'),
        valid.replace('"price":5', r'"price":5,"pr\u0069ce":5'),
        valid.replace('"ticks"', '{"ticks":null}'),
    ):
        path.write_text(bad)
        with pytest.raises(MarketForgeError):
            await workloads.run(paths, "spectra", workloads.read("spectra", path))
