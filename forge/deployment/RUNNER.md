# Local trial target

The [runner](runner.py) exercises independent trial ownership in a private
Linux directory. A submitting client may exit. Another process can execute a
single reviewed attempt, and a new client can read its status or request
cancellation. The target uses [managed research engines](../features/workloads.py)
for paper and Spectra JSON workloads. It has no SSH transport, persistent
daemon, host tuning, trading route or performance measurement path.

## Stage a workload

Use an existing, trusted `mf engine build paper` installation and the checked-in
[synthetic offers](../../workshop/components/execution/examples/paper.json).
The executable SHA-256 must come from the approved installation and the
workload SHA-256 from the reviewed file. Retain these independently of target
storage. Only use a fresh, private target under a trusted path, separate from
active deployment releases and application data.

```python
from pathlib import Path
from uuid import uuid4

from forge.deployment import canonical_json, runner
from forge.shared.paths import ProjectPaths

source = ProjectPaths.resolve()
root = Path(target_directory)
runner.initialize(root)
pins = runner.Inputs(target="paper", executable=executable_sha256, workload=workload_sha256)
offers = source.root / "workshop/components/execution/examples/paper.json"
runner.stage(root, source, offers, inputs=pins)
trial = runner.Trial(id=uuid4(), inputs=pins, host=runner.Host.local(), fee_bps=20)
attempt = runner.Attempt(id=uuid4(), trial=trial)
reviewed = canonical_json(attempt)
queued = runner.submit(root, attempt)
```

Staging checks both identities before reuse and transfers missing objects
only. A partial upload cannot satisfy the next request. The runner accepts
managed engine names. It does not interpret shell instructions. Each trial
keeps one immutable configuration, the original workload file digest and
effective target identity including the Linux CPU affinity. Paper supports
overrides for `fee_bps` and `latency_ms`. Spectra supports `threshold`.
Other changes require different workload bytes. The attempt also pins the
canonical JSON actually passed to Rust after overrides. Keep `reviewed` and
the returned status on the client to identify an attempt across restarts.

Use the same directory for all operations. A relative target is interpreted
from each caller's working directory. Retain its absolute path for clients
started elsewhere.

## Execute and reconnect

Pass the independently reviewed bytes to the target owner. Run this
in a separate Python process with Forge installed, on the same host and
CPU set. The example uses a synchronous entry point. In a notebook,
await `runner.execute` directly if the notebook owns the target.

```python
import asyncio
from forge.deployment import runner

attempt = runner.Attempt.model_validate_json(reviewed)
state = asyncio.run(runner.execute(root, attempt))
```

A client can reconstruct the same attempt from the saved bytes and use
`runner.status(root, attempt)` at any time. After completion, keep the
reported `result_sha256` independently. Read it again with
`runner.result(root, attempt, expected=result_sha256)`. The example fills
10 units for 997 before fees, with a fee numerator of 19,940 in ten-thousandths.
The validated receipt contains the input and executable digests and the typed
Rust report. It is local correctness evidence only.

Calling `runner.cancel(root, attempt)` requests cancellation. A queued
attempt can be retired immediately. An active owner polls every 50 ms
during execution, then cancels and joins its engine before acknowledging
cancellation. A finished execution can win a race with a late request.
Check the returned state and poll for a terminal outcome. The engine
deadline defaults to 30 seconds and accepts 1 through 300 seconds.
Staging, target verification, child cleanup and durable writes are separate
from that deadline.

One owner lock serializes target mutations except for the cancellation
marker. The Rust child inherits the reservation, so an abrupt owner loss
cannot authorize a replacement while that child is active. When the lock
becomes available, `runner.reconcile(root, attempt)` seals a stale running
claim as interrupted. A surviving engine must exit first. No stored PID is
signalled. Only the completed state authorizes reading a result, even if an
interruption left a complete output file. Resubmitting or executing a
terminal attempt retains its outcome. Retry with a new attempt UUID.
Incompatible configuration, engine rejection, timeout, unconfirmed shutdown
and infrastructure failure produce no objective value.

## Diagnose a failed attempt

Read `runner.status(root, attempt)` after reconnecting. Use `failure` for
the failure category and `cause` for the more specific diagnostic when
available. Older records can lack both the cause and the return code.

| Failure | Cause | Next check |
| --- | --- | --- |
| `configuration` | `invalid-input` | Verify the workload bytes and canonical input pin. |
| `configuration` | `executable` | Verify the staged managed executable against its approved digest. |
| `engine` | `process-exit` | Inspect the observed exit code or signal. |
| `correctness` | `invalid-report` | Check report structure, input identity and financial consistency. |
| `resource` | `report-limit` | Narrow the workload to stay below the capture limit. |
| `timeout` | `deadline` | Check the attempt deadline and termination status. |

The optional `returncode` records a process exit, including a negative
signal number on Linux. Zero can accompany a rejected report. An owner
that joins a child on cancellation or interruption also retains its
observed code. A missing code does not establish a successful exit.
The runner discards temporary stdout and stderr. It never writes raw
process messages or exception text into the status. Direct CLI replay
retains its interactive error diagnostic.

## Storage

The default `Limits` allows 16 cached objects and 32 attempts per target.
Pass lower limits to `initialize` where needed. Each executable is capped
at 64 MiB. Paper input is bounded to 1 MiB and Spectra input to 8 MiB.
The engine supervisor retains at most 16 MiB per output stream and the
runner reads at most 17 MiB for a stored receipt with its envelope.
The immutable attempt declaration and result digest remain outside the
disposable cache.

Use `runner.cached(root, pins)` to check availability. Explicitly reclaim
a verified object with `runner.evict(root, pins, "workload")` or
`runner.evict(root, pins, "executable")`. A queued or running reference
prevents retirement. Corrupt artifacts are refused. Preserve the affected
target for diagnosis and initialize a fresh one. There is no automatic
eviction of results or retry of interrupted work.

The [integration checks](../tests/integration/test_local_runner.py) use
small local workloads, real Rust processes, interrupted publication and
test-owned substitute processes. They exercise lifecycle behavior without
establishing remote benchmark readiness.
