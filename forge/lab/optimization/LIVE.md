# Inspect controlled Live studies

Use these experimental Python APIs from the checkout root with the Lab
dependencies installed. The [Workshop adapter](../../../workshop/benchmarking/composition/optimization.py)
rechecks existing evidence. Reading a campaign can project Builder recipes
and inspect the installed toolchain. It never schedules another measurement.
Use a clean matching checkout on the designated Linux host. In a notebook
with an active event loop, call synchronous audit operations in a worker
thread and let the operation retire before accessing its files again.

## Choose a supported comparison

| Protocol | Generated baseline and candidate | Scheduled frames per second |
| --- | --- | --- |
| `e08-depth-v1` | Bybit depth direct and prefix totals in release mode | 1,000 or 10,000 |
| `compiler-pairs-v1` | Bybit depth prefix in release and Thin LTO | 1,000 |

Both protocols use independent processes, 16-frame loopback bursts, 256
warmup frames and 4,096 measured frames per depth run. Preserve the three
paired runs and their reversal on run two. Each arm's objective is the
median of its three scheduled completion p99 values in nanoseconds.
Eligibility requires the original correctness and accounting checks,
completion p99 strictly below 5 ms and at least 95% of the scheduled
throughput on every compared run. The candidate must beat the baseline
by more than 10% in all three pairs for a lower signal. A higher signal
requires exceeding the baseline by more than 10% in all three pairs.
Otherwise retain the inconclusive result.

Transport, scheduling, CPU placement and network settings are fixed by
the [benchmark protocol](../../../workshop/benchmarking/composition/README.md).
The paired study has its own fixture declaration because its inputs are
scheduled bursts. There is no research dataset or time partition to invent.

## Read and analyze

Supply a saved study UUID and revision, the exact recorded host identity
and checkout commit, and the independently retained attempt UUID,
manifest SHA-256 and completion receipt SHA-256. Supervised E08 studies
also require the approved machine name and sorted effective CPU tuple.
Keep these values from the declaration, separate from the evidence.
For historical E08 archives without supervision omit the receipt, node
and affinity. They are readable for analysis but cannot support promotion. Keep campaigns under `archive_root/<attempt-uuid>`.
Use a different directory for each attempt, including failed attempts.

```python
from pathlib import Path
from uuid import UUID

from forge.lab.optimization import live
from workshop.benchmarking.composition.optimization import Archive

study = live.Study(
    study_id=UUID(study_uuid), revision=1, protocol="e08-depth-v1",
    rate=1000, host=host, checkout=commit, node=node, affinity=allowed_cpus,
)
archive = Archive(Path(archive_root))
search = live.Campaign(attempt=UUID(search_uuid), manifest=search_sha256, receipt=search_receipt)
pair = archive.audit(study, search)
print(pair.objectives_ns, pair.service_passed, pair.signal, pair.candidate)
print(pair.digest)
view = live.analyze(study, search, audit=archive.audit)
```

The Optuna view imports the two arm scores into memory for analysis.
Optuna timestamps describe the import. Each imported trial identifies its
source campaign, workload, build and paired signal. Ranking individual
medians cannot override the paired decision. Failed service constraints
block import. No trial is added to a persistent study.

## Validate and explicitly register

Retain the selected comparison digest before validating. For E08, reserve
an independent campaign at the other rate. The adapter verifies the entire
campaign at each step, including handwritten controls and unselected rates.
The following example assumes the retained decision supports prefix.

```python
holdout = live.Campaign(attempt=UUID(validation_uuid), manifest=validation_sha256, receipt=validation_receipt)
profile = live.validate(
    study, option="prefix", search=search, selected_digest=selected_digest,
    validation=holdout, audit=archive.audit,
)
pin = live.register(Path(profile_root), profile, audit=archive.audit)
assert live.reopen(Path(profile_root), pin, audit=archive.audit) == profile
```

Keep the returned pin separately. Publication is exclusive under
`profile_root/<pin>/profile.json`. Both campaigns must agree, match all
build identities and have disjoint canonical observation sets across
the full 96 trials. The other schedule tests a different offered load
on the same financial fixture. Applicability ends at those two schedules
on this host and checkout. This profile never changes Builder defaults,
registers a production component or activates a service. Compiler pairs
lack a separate holdout workload and cannot be promoted. The audit
callback is a trust boundary. Use the Workshop adapter for real records.

## Execution and recovery boundaries

New performance campaigns and representative PGO training require
separate authorization. The local `execute_depth` entry runs the entire
E08 matrix, including all controls. Supply the preapproved study digest,
a fresh attempt UUID and a positive time budget. A matching digest
detects drift. It does not grant authorization. Reserve the host,
provide external memory and disk limits and serialize builds beforehand.
The supervisor requires CPUs 10 and 11 in the effective affinity mask.
It rechecks the exact allocation, designated node, clean checkout root
and imported sources. A canonical completion receipt binds the request,
attempt, source hashes and manifest. Retain the returned campaign pins
independently. The supervisor hashes the request in its failure record.
It serializes participating supervisors in the Linux network namespace,
runs offline one-job builds and isolated check and measurement processes,
then audits before accepting the attempt. Each disposable phase leader
keeps nested tools in its own process group. A nested deadline kills the
entire phase. Before cleanup the leader attempts an exclusive, fixed-size
`<phase>-<request-sha256>.timeout.failed` marker. The supervisor records
`timeout` for an outer deadline or a SIGKILL with the matching nested
marker. An unmarked signal is an `unexpected-termination`, even when the
marker could not be written. A nonzero normal exit is a `phase-exit`.
For a failed process `supervisor.failed` retains the signed `returncode`
and, for signal deaths, the positive `signal` number. Cancellation remains
distinct. Preserve these files alongside the phase logs. No failure
marker can authorize a measurement or retry.

Ordinary Conformance runs still create separate sessions.
The shared process helper contributes to the Conformance harness digest,
so prior evidence cannot stand in for verification of this helper. The deadline bounds subprocesses
and is checked before and after the synchronous audit. Keep the request,
phase logs, failures and original files. Treat missing completion as
interrupted. Inspect those records and use a fresh attempt for an
explicitly approved retry.

For offline target screening, pass a [target, artifact requirements and
facts](../../deployment/README.md) to `placement.screen` with the effective
allowed CPU tuple. Unknown affinity cannot qualify. Screening performs
no remote operations. The linked [Runner material](../../../.agents/design/deployment/runner.md)
describes the Python/Rust boundary and supplies no remote trial service
protocol. The existing notify fixture has a separate activation contract.
Remote trial submission, cancellation and reconnection, host tuning and
advanced NIC configuration remain outside these adapters.
