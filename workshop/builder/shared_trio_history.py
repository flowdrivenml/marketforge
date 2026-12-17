"""Read-only inspection of shared-trio attempts."""

from workshop.builder.composition_history import (
    MAX_RECEIPTS as MAX_RECEIPTS,
)
from workshop.builder.composition_history import (
    Attempt as Attempt,
)
from workshop.builder.composition_history import (
    Inspection as Inspection,
)
from workshop.builder.composition_history import (
    Obligation as Obligation,
)
from workshop.builder.composition_history import inspect_shared_trio

inspect = inspect_shared_trio
