"""Half-open temporal evaluation for exact MarketData selections."""

from collections.abc import Iterator
from dataclasses import replace

from forge.lab import ResearchRows, StreamRequest
from forge.lab.optimization import Partition


def restrict(rows: ResearchRows, partition: Partition) -> ResearchRows:
    """Narrow a selection without changing its source, membership or chosen clock."""
    span = Partition.model_validate(partition)
    request = StreamRequest.model_validate(rows.request)
    if (request.start is not None and span.start_ns < request.start) or (
        request.end is not None and span.end_ns > request.end
    ):
        raise ValueError("Evaluation interval exceeds the selected data scope.")
    return replace(
        rows, request=request.model_copy(update={"start": span.start_ns, "end": span.end_ns})
    )


def walk_forward(
    development: Partition,
    holdout: Partition,
    *,
    train_ns: int,
    validation_ns: int,
    horizon_ns: int,
    embargo_ns: int = 0,
    expanding: bool = False,
) -> Iterator[tuple[Partition, Partition]]:
    """Yield full train/validation folds, purging labels and protecting the final holdout.

    Each sample at t may depend on a label through t + horizon_ns inclusive.
    The embargo adds a gap after that latest admissible label. The final holdout
    remains separate from the yielded optimization intervals.
    """
    for value in (train_ns, validation_ns, horizon_ns, embargo_ns):
        if type(value) is not int or value < 0:
            raise ValueError("Expected nonnegative integer durations in nanoseconds.")
    if not train_ns or not validation_ns or type(expanding) is not bool:
        raise ValueError("Expected positive windows and a Boolean expansion policy.")
    development = Partition.model_validate(development)
    holdout = Partition.model_validate(holdout)
    if development.end_ns > holdout.start_ns:
        raise ValueError("Development overlaps the final holdout.")
    gap = horizon_ns + embargo_ns
    end = min(development.end_ns, holdout.start_ns - gap)
    start = development.start_ns
    boundary = start + train_ns + gap
    if boundary + validation_ns > end:
        raise ValueError("Insufficient interval for a complete purged fold.")
    index = 0
    while boundary + validation_ns <= end:
        train_end = boundary - gap
        yield (
            Partition(
                name=f"train-{index}",
                start_ns=start if expanding else train_end - train_ns,
                end_ns=train_end,
            ),
            Partition(
                name=f"validation-{index}", start_ns=boundary, end_ns=boundary + validation_ns
            ),
        )
        index += 1
        boundary += validation_ns
