# Compile-Time Observability

## 1. Objective

Eliminate optional logging, tracing, latency measurement, and telemetry
overhead from latency-sensitive Rust executables when disabled.

Prefer compile-time exclusion over runtime checks when instrumentation
is not required by the selected execution configuration.

Preserve computational correctness, operational guarantees, and
mandatory safety mechanisms across observability configurations.

## 2. Instrumentation Classification

Classify instrumentation before optimizing or removing it.

| Category | Examples | Policy |
|---|---|---|
| Debug logging | Event dumps, diagnostic messages | Optional |
| Performance telemetry | Latency, throughput, histograms | Optional |
| Detailed tracing | Component spans, execution breakdowns | Optional |
| Operational monitoring | Health metrics, connection statistics | Configurable where safe |
| Correctness | Sequence validation, state invariants | Independent of instrumentation |
| Error handling | Error propagation and recovery | Mandatory |
| Risk enforcement | Execution limits and safety controls | Mandatory |
| Audit records | Required operational or trading records | Mandatory where applicable |

Separate essential behavior from its optional diagnostic representation.

Never remove required validation, recovery, risk controls, or audit
records merely because they currently use a logging or metrics API.

## 3. Cargo Feature Architecture

Use additive Cargo features for independently selectable
observability capabilities.

Illustrative configuration:

~~~toml
[features]
default = []

obs-logs = ["dep:tracing"]
obs-latency = []
obs-metrics = []
obs-detailed = ["obs-logs", "obs-latency", "obs-metrics"]

[dependencies]
tracing = { version = "0.1", optional = true }
~~~

These feature names are illustrative. Preserve established project
conventions and unrelated default features.

| Build Configuration | Optional Capabilities |
|---|---|
| Minimal | None |
| Logging | Structured diagnostic logging |
| Latency | Selected execution timing |
| Metrics | Operational or computational measurements |
| Detailed | Combined diagnostic capabilities |

Do not impose mutually exclusive Cargo features unnecessarily.

Do not automatically enable expensive instrumentation in
performance-oriented builds.

Cargo features are additive and may be unified across dependency paths.
Inspect the actual resolved feature configuration.

## 4. Compile-Time Instrumentation

A runtime toggle may retain conditional checks, instrumentation code,
associated fields, and dependencies in the compiled executable.

Prefer explicit conditional compilation:

~~~rust
fn process(
    &mut self,
    update: &BookUpdate,
) -> Result<(), ProcessError> {
    #[cfg(feature = "obs-latency")]
    let started = std::time::Instant::now();

    let result = self.book.apply(update);

    #[cfg(feature = "obs-latency")]
    self.telemetry.try_record(started.elapsed());

    result
}
~~~

This illustrates timing instrumentation around a computation.
The actual telemetry implementation must preserve error propagation
and nonblocking execution requirements.

With `obs-latency` disabled, the optional timing operations are
excluded from compilation.

Gate applicable:

- Instrumentation call sites.
- Timestamp acquisition.
- Diagnostic expression evaluation.
- Instrumentation-only fields and imports.
- Optional dependencies.
- Telemetry initialization.
- Optional queues, buffers, and aggregation workers.

Do not evaluate expensive diagnostic arguments before entering
the conditional compilation boundary.

Avoid duplicating computational algorithms across instrumented
and minimal configurations.

## 5. Logging & Tracing

Reuse established structured logging infrastructure.

~~~rust
#[cfg(feature = "obs-logs")]
tracing::debug!(
    sequence = update.sequence,
    "Processing book update"
);
~~~

Avoid:

- Formatting complete market events unnecessarily.
- Synchronous terminal or file writes in hot paths.
- Per-event string allocation.
- Unnecessary event cloning.
- Blocking subscriber or exporter behavior.
- Repeated construction of diagnostic context.

When using `tracing`, inspect supported compile-time level filters.

Examples include:

- `release_max_level_error`
- `release_max_level_warn`
- `release_max_level_info`
- `release_max_level_off`

These features may affect instrumentation across the resolved
dependency graph.

Do not use global level filtering to remove mandatory operational
events.

Explicit conditional compilation remains preferable when precise
exclusion of MarketForge-owned instrumentation is required.

## 6. Telemetry Dataflow

Enabled telemetry should avoid unnecessary interference with
computational execution.

~~~text
Live processing
       |
       | Optional instrumentation
       v
Bounded telemetry storage
       |
       v
Aggregation and export
~~~

Prefer where appropriate:

- Component-owned or thread-local counters.
- Preallocated measurement storage.
- Bounded nonblocking publication.
- Deferred aggregation and formatting.
- Batched metric export.
- Minimal synchronization.
- Explicit accounting for dropped optional telemetry.

Do not introduce a dedicated worker or communication boundary unless
the telemetry workload justifies it.

Telemetry consumers must not block critical processing unless the
underlying operational contract explicitly requires that behavior.

Minimal builds should not initialize excluded telemetry resources.

Mandatory operational records require independent delivery,
durability, and failure-handling guarantees.

## 7. Sampling

Use sampling when continuous instrumentation is unnecessary.

Define:

- Sampling policy and frequency.
- Selection mechanism.
- Measured observation population.
- Retained sample counts.
- Overflow and dropped-sample behavior.
- Aggregation procedure.

Minimize per-event sampling decisions and allocations.

Sampling reduces instrumentation overhead but does not eliminate it.

Avoid deterministic sampling patterns that systematically miss
periodic or workload-specific behavior.

Do not report reliable extreme-tail estimates from insufficient
sample populations.

## 8. Latency Measurement

Define the measurement boundary before introducing timestamps.

Possible boundaries include:

- Transport reception.
- Message framing.
- Parsing.
- Semantic normalization.
- Order-book application.
- Feature computation.
- Model inference.
- Strategy evaluation.
- End-to-end local processing.

Distinguish local processing latency, queue waiting time, exchange
timestamps, and network delay.

Use appropriate monotonic clocks for elapsed-time measurements.

Do not derive elapsed processing time from unrelated wall-clock
timestamps.

Account for:

- Timestamp acquisition cost.
- Measurement precision and clock resolution.
- Thread or core migration.
- Sampling effects.
- Aggregation overhead.
- Instrumentation-induced changes to execution behavior.

Do not assume that instrumentation is negligible relative to a
nanosecond-scale computational operation.

Measure complete execution paths as well as individual stages
where required.

## 9. Component & Builder Integration

Where supported by existing Workshop architecture, components should
remain usable without optional observability infrastructure.

Optional instrumentation must not require every component to expose:

- A logging subscriber.
- A metrics registry.
- A tracing context.
- A telemetry worker.
- An external observability service.

The Builder may select observability capabilities for generated
executables through existing compilation mechanisms.

For specialized builds, establish:

- Requested observability capabilities.
- Selected component implementations.
- Resolved Cargo features.
- Activated optional dependencies.
- Build profile and target configuration.
- Relevant build provenance.

Verify that unrelated dependency paths do not reactivate excluded
instrumentation.

`--no-default-features` alone does not establish that all optional
instrumentation has been disabled.

Do not independently introduce new SDK traits, Builder mechanisms,
or telemetry infrastructure solely to apply this reference.

## 10. Verification

Verify relevant minimal and instrumented configurations.

Illustrative commands, replacing the package and feature names
with their actual project identifiers:

~~~bash
cargo check -p mf-live-instance --no-default-features

cargo check -p mf-live-instance \
    --no-default-features \
    --features obs-logs

cargo check -p mf-live-instance \
    --no-default-features \
    --features obs-latency

cargo check -p mf-live-instance \
    --no-default-features \
    --features obs-detailed
~~~

Inspect the resolved feature graph using the same feature selection
as the intended executable:

~~~bash
cargo tree -p mf-live-instance \
    --no-default-features \
    --features obs-latency \
    -e features
~~~

### Behavioral Equivalence

Compare equivalent inputs across supported configurations.

Verify unchanged:

- Event interpretation and ordering.
- Order-book reconstruction.
- Feature calculations.
- Model outputs.
- Strategy semantics under equivalent timing inputs.
- Error propagation.
- Integrity validation and recovery.
- Mandatory operational records.

Instrumentation may affect actual execution timing.

For timing-dependent behavior, distinguish computational equivalence
under controlled inputs from behavior observed during live execution.

### Compile-Time Exclusion

Verify applicable:

- Excluded instrumentation call sites are conditionally compiled.
- Instrumentation-only fields and initialization are absent.
- Optional dependencies are not unintentionally activated.
- Minimal builds do not create excluded telemetry resources.
- Supported feature combinations compile and pass relevant tests.

Inspect optimized compiler output or executable symbols where stronger
evidence of exclusion is necessary.

Successful compilation alone does not establish absence of
instrumentation overhead.

### Performance

Compare relevant minimal, sampled, and detailed configurations.

Measure:

- Processing latency distributions.
- Throughput.
- CPU cycles and instructions.
- Allocation behavior.
- Memory consumption.
- Telemetry loss under burst workloads.
- Instrumentation and aggregation costs.

Use representative release builds and comparable workloads.

Measure the effect of instrumentation rather than assuming it.

Do not claim zero total observability overhead when mandatory
operational mechanisms remain active.

Follow mandatory testing requirements.

## 11. References

- Cargo features: https://doc.rust-lang.org/cargo/reference/features.html
- Cargo feature resolution: https://doc.rust-lang.org/cargo/reference/resolver.html
- Rust conditional compilation: https://doc.rust-lang.org/reference/conditional-compilation.html
- Rust monotonic timing: https://doc.rust-lang.org/std/time/struct.Instant.html
- Tracing level filters: https://docs.rs/tracing/latest/tracing/level_filters/index.html

## Core Principle

Make optional observability a selectable compilation capability,
not a mandatory dependency of latency-sensitive computation.

Exclude unnecessary instrumentation at compilation, minimize its
cost when enabled, and preserve essential operational behavior
in every supported configuration.
