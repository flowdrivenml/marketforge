# E08 fixed comparison protocol

Run from the repository root in the Forge test environment on Linux LP64 with
CPUs 10 and 11 available. Keep the UUID directory outside the checkout.
Build and verify first. Stop other workloads before measurement.

```sh
out="$HOME/.cache/marketforge/$(cat /proc/sys/kernel/random/uuid)"
python -m workshop.benchmarking.composition.build "$out"
python -m workshop.benchmarking.composition.run "$out" check
python -m workshop.benchmarking.composition.run "$out" measure
python -m workshop.benchmarking.matched "$out"
```

The build projects the actual Builder plan and locked production sources
into an isolated directory for each arm. The generated arm retains emitted
bindings and storage constructors. The handwritten arm binds the same
types explicitly. Each uses the production Live implementation with one
receipt hook and the same measured sink. Neither is the normal diagnostic
artifact. Verify normal fresh and cached Builder artifacts separately.
The build records compiler, graph, source, plan and executable identities,
and checks an incremental rebuild against the fresh binary. Build times
include common dependency reuse and must not be ranked.

| Selection | Work per publication | Rates in frames/s |
| --- | --- | --- |
| Bitget BTCUSDT spot fixed 2/3 rev 2 JSON or SBE | Two rows, cumulative exact scale-five turnover | 10k, 50k, 500k stress |
| Bybit X spot fixed 2/2 rev 7 level 1 | Observe two levels without reconstruction | 1k, 10k |
| Bybit X spot fixed 2/2 rev 7 level 50 | Bounded BTree reconstruction, best bid and ask, separately with direct or prefix all-side liquidity | 1k, 10k |
| OKX X spot fixed 2/2 rev 7 books | Dense bitmap grid 900–1300, linked edits and direct all-side liquidity | 1k, 10k |

Bybit images replace the two-level book because cross-sequence edits revoke
authority. Only OKX measures incremental edits. Run its linked backward
sequence separately. Depth budgets of 1 ms and 100 µs per publication
exercise rebuilding and querying under relaxed and compressed updates.
Neither models a sustained recovery storm. The preflight compares every
output against the integer workload oracle, verifies the subscription and
terminal invalidation count, and isolates a 10 ms stall, malformed suffix,
remote Close and process cancellation before acknowledgment. The latter
checks OS teardown only. Recovery with a REST bridge belongs to the separate
D13 differential suite.

Use 16-frame absolute bursts from one epoch, including 1024 warmup and
32768 measured frames for trades or 256 and 4096 for depth. Retain all
three independent runs, reversing arm order on run two. Stop on the first
failed trial and retain the error. Never pool burst frames as independent
replicates. Compare within each configuration and direct versus prefix
only on identical Bybit traces. Require all three paired scheduled p99
differences beyond 10% in one direction for a directional signal. Apply
E07 separately through 50k with full commitments, p99 below 5 ms and at
least 95% of offered throughput. No automatic selection or worker change.

The peer on CPU 10 stamps each burst before sendall. The child on CPU 11
uses the same CLOCK_MONOTONIC at the production receipt site, on consumer
entry and after computing the financial result. Transfer rows only after
termination of the Live call. Cold time ends at TCP accept, upgrade at
the server handshake write and subscription at request validation.
Track requested allocator bytes on the current thread, including trace
capacity, from warmup end through shutdown. Retained bytes are sampled
before trace output. The observer control repeats three clocks and row
storage without business work after each trial. It excludes allocator
accounting overhead. Keep timing distributions unadjusted.

### Campaign integrity

Use one fresh UUID directory per campaign. Starting a new check invalidates
the previous controls before any trial. A failed or interrupted attempt
leaves a failure marker. Preserve that directory and start a fresh campaign.
Measurement, audit and publication reject retained failures. Once a manifest
exists the runner refuses to restart in that directory.

Audit follows the declared build order for runs one and three and its
reverse for run two. Rates stay in protocol order within each build.
For each launch that retains timing rows, the audit derives the warmup
epoch and subtracts cold, upgrade and subscription time plus the peer's
2 ms scheduling delay. That upper bound on the process start must follow
the preceding final commit. The preflight and measurement invocations
have separate monotonic timelines.

The archive repeats the audit before publication. A canonical digest
of the ordered, validated timing rows identifies the experiment even if
the directory, filenames or JSON formatting change. The original byte
hashes, run UUID and manifest digest remain separate integrity checks.
Historical rows without this digest can still be matched by original
identities or an unchanged trial hash. A fully reserialized historical
copy cannot be identified from old byte hashes alone.

Each new sample also carries the ordered SHA-256 identities of every
trial's canonical timing rows across the entire campaign. Recompute the
campaign digest from that list. Sharing even one trial disqualifies a
repeat, including comparisons between cells with no local overlap.
Archival checks the intersection inside the publication lock. Legacy
samples remain readable and verifiable against their files. Without the
trial list they cannot certify independent E08 repeats. A historical
aggregate alone cannot detect partial reuse with changed serialization.

### Builder selection

From the repository root, an explicit analytics request can select the
generated Bybit direct or prefix totals plan at one depth rate.

```python
from pathlib import Path

from workshop.builder.analytics_choice import Request, choose, construct

request = Request(options=("direct", "prefix"), baseline="direct", rate=1000,
                  campaign=Path("/data/e08") / run_uuid)
decision = await choose(request)
artifact = await construct(decision)
```

The caller supplies the campaign directory and its UUID component
(`run_uuid`, a string). Omit `campaign` to use the admitted baseline
when both options qualify. Invalid evidence raises an error. Builder
resolves all permissions and the Benchmarking adapter audits the entire
campaign, comparing the recorded host, clean revision and release
recipes against the checkout. Each pair of arms must identify the same
plan for its case. Builder also checks each permitted mode against its
ordinary fixture plan before applying the caller's separate proof and
resource filters to selection. Preflight and measured traces must carry
their original modes. All sixteen frames in a burst share the same peer
send stamp. The audit checks that warmup lasts at least through its
last scheduled burst and ends by the first measured receipt. A new
warmup cannot overlap the preceding run. Retained bytes cannot exceed
the measured peak. Bind the recipe file digest to the actual bytes
parsed during validation. After projecting release recipes, recheck all
campaign files, including handwritten controls, source trees, locks and
trials at rates outside the requested comparison. Refuse nonregular files
and paths outside the campaign. Builder runs this audit off the event loop and waits
for an active audit to retire before propagating cancellation.
The decision retains both plan assessments,
the ordered raw scheduled-completion p99 pairs at the requested rate
and their campaign, trial and build identities. Three prefix values
strictly below 90% of their paired direct values select prefix. Three
strictly above 110% select direct. Other valid comparisons use the
baseline when both qualify. Construction repeats discovery and auditing
before using the ordinary release artifact. The synthetic selector
tests exercise this policy. They provide no timing claim about a host.

Use `rate="both"` to require the same mode to win at 1,000 and 10,000
frames/s. The request audits the campaign once. Inspect `decision.evidence`
for the 1,000 frames/s contrast and `decision.second_rate_evidence` for
10,000. Each retains its own three raw pairs, trial identities and signal.
A split direction or an inconclusive rate retains the admitted baseline.
