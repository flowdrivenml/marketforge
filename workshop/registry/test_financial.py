"""Financial development candidates and scoped, offline evidence."""

import pytest

from workshop.registry.catalog import Inventory


def test_financial_declarations() -> None:
    with pytest.raises(ValueError, match="one declaration"):
        Inventory(trades="{}", financial=True)
    with pytest.raises(ValueError, match="one declaration"):
        Inventory(depth="{}", financial=True)
    inventory = Inventory(financial=True)
    rows = {
        row.declaration.implementation: row
        for row in inventory
        if row.declaration.family in {"paper", "spectra"}
    }
    bars = rows.pop("marketforge-spectra.bars")
    assert bars.configuration == {"sampling": "ticks", "threshold": 2}
    assert inventory.validate(bars) == bars
    assert set(rows) == {"marketforge-execution.direct", "marketforge-execution.reprice"}
    direct, reprice = rows["marketforge-execution.direct"], rows["marketforge-execution.reprice"]
    assert direct.configuration == reprice.configuration
    assert direct.declaration.requirements == reprice.declaration.requirements
    assert direct.declaration.constructor != reprice.declaration.constructor
    for binding, key, new in (
        (bars, "threshold", 3),
        (direct, "fee_bps", 0),
        (reprice, "latency_ms", 0),
    ):
        with pytest.raises(ValueError, match="trusted"):
            inventory.validate(
                binding.model_copy(update={"configuration": {**binding.configuration, key: new}})
            )
