# Instrumentation overhead check

Run at repository root on Linux x86-64 with jq and GNU binutils.

```sh
cargo test --locked -p marketforge-live --features observability --test live_trades --test trade_diagnostics
cargo test --locked -p marketforge-observability --features distribution
cargo test --locked --release -p marketforge-benchmarking --test observability -- --nocapture
bash workshop/benchmarking/observe/inspect.sh
```

[Inspection](inspect.sh) checks a release Binance loopback session with
SDK unit diagnostics. The emitted test IR must retain wall and Tokio
protocol clocks and exclude calls to diagnostic clocks and collectors.
Separately compare the synchronous Bitget call sites with all collector
fields disabled against handwritten direct calls. Normalize local symbol
names, addresses and RIP displacements while retaining referenced symbols.
The comparison covers instructions, branches, stack reservation, clock,
allocation, synchronization and reporting calls in these wrappers. Both
invoke the same decoder and typed consumer. The full asynchronous socket
state machine has independent I/O, allocation and timing costs.

Use an isolated window after builds finish. Preserve the directory, command,
revision, Cargo.lock hash, toolchain, hardware, process affinity and emitted
binary hashes with the run record.

```sh
export CRITERION_HOME=$(mktemp -d)
cargo bench --locked -p marketforge-benchmarking --bench observability | tee "$CRITERION_HOME/run.log"
```

The [workload](mod.rs) repeats the deterministic two-row Bitget JSON
message from the C04 peer with fixed price and quantity scales 2 and 3.
It classifies, decodes, normalizes and consumes a typed sum of products.
All cases require the same integer output. Include frame teardown. Exclude
fixture preparation, socket and protocol work, startup, reporting and
peer waits. Results describe synchronous closed-loop costs only.

Compare direct calls, all-disabled [metrics](../../components/observability/README.md),
frame counter, batch gauge, health, cumulative decode timing, decode
histograms sampled every 16 attempts and every attempt, and a combination
of counter, gauge, health and three full histograms. Each histogram has
a one-second bound. Criterion uses 250 ms warm-up, one second measurement,
50 samples, 10,000 resamples and 95% confidence intervals per case. Throughput
is frames per second. Separately report the range across five runs of
20,000 single-frame HDR samples in nanoseconds. These samples include
external clock overhead and exclude histogram recording by the harness.
Do not infer a production latency guarantee or significance from a single
tail estimate.

The separate [memory test](../tests/observability.rs) reports inline state,
initialization traffic and retained heap bytes. For 64 frames it records
allocation count, requested bytes, released bytes and peak extra live
bytes with the same thread-local meter as the book checks. Allocator
metadata, stacks and process RSS are outside its scope.
