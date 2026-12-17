"""Read-only inspection of shared-trio attempts."""

from workshop.builder.composition_history import (
    MAX_RECEIPTS,
    Attempt,
    Inspection,
    Obligation,
    inspect_shared_trio,
)

inspect = inspect_shared_trio
__all__ = ["MAX_RECEIPTS", "Attempt", "Inspection", "Obligation", "inspect"]
