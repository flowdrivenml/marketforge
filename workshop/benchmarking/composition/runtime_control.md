# O04 runtime and transport controls

Use the [Workshop adapter](runtime_control.py) to check one configuration
against an independent financial trace. The [Live subject](../../../engine/src/live/examples/runtime_control.rs)
runs the statically composed C04 Bitget spot JSON session against its own
IPv4 loopback peer. Each invocation gets a fresh process, socket and Tokio
current-thread runtime. The peer runs as a scheduled task on the same
thread so the scheduler processes work between I/O checks. The subject
accepts no address or credentials.

The candidate list crosses three discrete settings. The first value in each
row defines the explicit reference. None of these choices change production
defaults or require a rebuild.

| Setting | Accepted values | Application |
| --- | --- | --- |
| `event_interval` | 61, 1 | Scheduler interval between event checks |
| `max_io_events_per_tick` | 1024, 1 | Runtime I/O event budget |
| `nodelay` | true, false | Client TCP_NODELAY on connect |

## Check a candidate

From the repository root in the Forge test environment with the locked
Rust dependencies available locally, build the trusted subject once.

```sh
cargo build --frozen -j1 -p marketforge-live --features live-trades --example runtime_control
```

Record the SHA-256 digest after this build. Keep the same pin for each
candidate. Assign a fresh UUID on every attempt.

```python
import os
from pathlib import Path
from uuid import uuid4

from workshop.benchmarking.composition import runtime_control as controls
from workshop.conformance.sources import file_digest

binary = Path(os.environ.get("CARGO_TARGET_DIR", "target")) / "debug/examples/runtime_control"
pin = file_digest(binary)
candidate = controls.candidates()[0]
receipt = controls.check(binary, candidate, executable_sha256=pin, attempt=uuid4())
controls.verify(receipt.report, candidate)
print(receipt.report)
```

The adapter rejects unsupported settings before launch and verifies the
binary digest before and after the run. The subject checks the subscription,
ping response and close handshake. Its session deadline is eight seconds.
The adapter bounds the process to twelve seconds. Failed runs produce no
accepted receipt. Inspect errors and retry with a new UUID.

The report records the runtime flavor and worker count, the values passed
to Tokio and the transport, and the delivered financial trace. Successful
connection requires the transport's TCP_NODELAY setter to succeed. The
report does not independently read back kernel socket options or scheduler
internals. The digest identifies the executable bytes. Only run a binary
from a trusted build.

The peer confirms ETHUSDT before BTCUSDT. Pending BTCUSDT data must be
discarded, including trade 99. The verifier expects two delivered frames,
each containing two trades in order. Each row captures generation, route
index, symbol, revision, sent nanoseconds, trade ID, side, event nanoseconds,
price units and base quantity units. ETHUSDT uses scales 4 and 5 at revision
4. BTCUSDT uses 2 and 3 at revision 2. A local receipt timestamp must exist.
Its value stays outside the deterministic trace.

Run the [executable controls](test_runtime_control.py) to exercise all eight
configurations, invalid inputs, executable drift and corrupted traces.

```sh
python -m pytest -c forge/pyproject.toml -q workshop/benchmarking/composition/test_runtime_control.py
```

These controls establish correctness for this fixture only. They collect
no performance samples, rank no candidates and cannot authorize a change
to Builder selection, an E08 campaign or a production configuration.
