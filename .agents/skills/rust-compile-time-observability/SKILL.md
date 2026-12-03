---
name: marketforge-compile-time-observability
description: Enforce compile-time optional logging, tracing, and telemetry in MarketForge's Rust live components and generated executables. Use when implementing, modifying, reviewing, or optimizing observability in latency-sensitive Rust code.
---

# MarketForge — Compile-Time Observability

## Objective

Ensure optional observability introduces no execution overhead when disabled.

MarketForge live pipelines prioritize maximum runtime performance. Logging, tracing, latency measurements, and diagnostic instrumentation must support complete compile-time exclusion.

Use Rust conditional compilation rather than runtime checks wherever instrumentation is optional.

Preserve existing project conventions and avoid unnecessary architectural changes.

## 1. Core Rules

1. Optional instrumentation must be removable through Cargo features.
2. Disabled instrumentation must not execute runtime conditionals, timestamp reads, formatting, allocations, or telemetry calls.
3. No mandatory logging or telemetry dependencies in latency-critical components.
4. No synchronous logging or blocking telemetry operations in hot paths.
5. Observability must remain independent of computational correctness.
6. Disabling instrumentation must not change component outputs or execution semantics.
7. Essential error propagation, integrity checks, recovery, risk controls, and mandatory audit requirements must remain functional.
8. Keep feature definitions additive and compatible with Cargo feature unification.
9. Preserve historical and development observability unless explicitly requested otherwise.
10. Generated live executables must contain only the instrumentation selected at build time.

## 2. Instrumentation Classification

Before modifying instrumentation, classify its purpose.

| Category | Examples | Policy |
|---|---|---|
| Debug logging | Event dumps, diagnostic messages | Optional |
| Performance telemetry | Latency, throughput, histograms | Optional |
| Detailed tracing | Component spans, timing breakdowns | Optional |
| Operational monitoring | Health metrics, connection statistics | Configurable where safe |
| Correctness | Sequence checks, state validation | Independent of observability |
| Error handling | Error propagation, recovery decisions | Mandatory |
| Risk enforcement | Limits, execution safety | Mandatory |
| Audit requirements | Required trading records | Mandatory where applicable |

Never remove required behavior simply because it currently uses a logging or metrics API.

Separate the underlying correctness or operational event from its optional diagnostic representation.

## 3. Cargo Feature Architecture

Prefer explicit, additive feature flags.

Illustrative `Cargo.toml`:

```toml
[features]
default = []

obs-logs = ["dep:tracing"]
obs-latency = []
obs-detailed = ["obs-logs", "obs-latency"]

[dependencies]
tracing = { version = "0.1", optional = true }
```

These feature names are proposed conventions. Reuse existing project conventions when appropriate.

### Intended Build Modes

| Mode | Features | Purpose |
|---|---|---|
| Minimal | None | Maximum-performance live execution |
| Logging | `obs-logs` | Optional diagnostics |
| Latency | `obs-latency` | Performance measurements |
| Diagnostic | `obs-detailed` | Detailed investigation |

Do not introduce mutually exclusive Cargo features unnecessarily.

Do not enable optional observability in production by default without an explicit project requirement.

## 4. Compile-Time Instrumentation

### Incorrect: Runtime Toggle

```rust
fn process(&mut self, update: &BookUpdate) {
    if self.telemetry_enabled {
        self.telemetry.start();
    }

    self.book.apply(update);

    if self.telemetry_enabled {
        self.telemetry.finish();
    }
}
```

Problems:

- Runtime checks may remain.
- Instrumentation code remains compiled.
- The compiler cannot always eliminate disabled branches.
- Instrumentation dependencies may remain necessary.

### Preferred: Conditional Compilation

```rust
fn process(&mut self, update: &BookUpdate) {
    #[cfg(feature = "obs-latency")]
    let start = std::time::Instant::now();

    self.book.apply(update);

    #[cfg(feature = "obs-latency")]
    self.telemetry.try_record(start.elapsed());
}
```

The example assumes the telemetry field and implementation are also conditionally available.

When `obs-latency` is disabled, the compiled function is effectively:

```rust
fn process(&mut self, update: &BookUpdate) {
    self.book.apply(update);
}
```

No instrumentation calls or runtime feature checks remain.

### Required Practice

- Gate instrumentation at its call sites.
- Gate instrumentation-only fields, imports, and dependencies where appropriate.
- Avoid evaluating expensive diagnostic expressions before the conditional boundary.
- Keep conditional compilation readable.
- Avoid duplicating computational logic between instrumented and minimal builds.

## 5. Logging

Prefer `tracing` for optional structured diagnostics when consistent with existing project dependencies.

Example:

```rust
#[cfg(feature = "obs-logs")]
tracing::debug!(
    sequence = update.sequence,
    "Processing book update"
);
```

Avoid formatting complete market events unless explicitly required for diagnostics.

Do not perform synchronous terminal or file writes from latency-sensitive event handlers.

When using `tracing`, inspect supported compile-time level filters:

- `release_max_level_error`
- `release_max_level_warn`
- `release_max_level_info`
- `release_max_level_debug`
- `release_max_level_off`

Use these cautiously: tracing's level-filter features can affect instrumentation throughout the resolved dependency graph.

Do not globally disable tracing events that serve mandatory operational requirements.

Explicit conditional compilation remains the preferred mechanism for guaranteeing that MarketForge-owned optional instrumentation is excluded.

## 6. Telemetry Architecture

When telemetry is enabled:

- Prefer thread-local or component-owned counters.
- Minimize per-event synchronization.
- Prefer bounded nonblocking telemetry paths.
- Perform expensive aggregation outside critical processing.
- Avoid synchronous serialization and formatting.
- Record dropped optional telemetry when buffers overflow.
- Ensure telemetry consumers cannot block market-data processing.

Conceptual architecture:

    Static Live Pipeline
            |
            | Optional Instrumentation
            v
    Bounded Telemetry Buffer
            |
            v
    Independent Aggregation Worker
            |
            v
    Management API / TUI

The aggregation worker must not be required for computational correctness.

The minimal build should not construct optional telemetry queues or workers.

Mandatory operational records require separate durability and failure-handling guarantees.

## 7. Sampling

When continuous instrumentation is unnecessary, support lightweight sampling.

Requirements:

- Sampling must be explicitly enabled.
- Minimize sampling decisions in the hot path.
- Avoid per-event allocations.
- Never block processing while recording samples.
- Record sampling configuration and sample counts.
- Do not interpret undersampled measurements as reliable extreme-tail estimates.

Sampling reduces instrumentation overhead but does not eliminate it.

Only complete compile-time exclusion removes execution overhead from the excluded instrumentation.

## 8. Component SDK Requirements

Every latency-sensitive component must remain usable without optional observability.

Components must not require:

- A logging subscriber.
- A telemetry worker.
- A metrics registry.
- A tracing context.
- An external observability service.

Optional instrumentation may be compiled into components through feature propagation.

Component computation and state must not depend on whether instrumentation is enabled.

A component's essential error and recovery behavior must be identical across observability configurations.

## 9. Generated Pipeline Requirements

MarketForge Builder controls the instrumentation configuration of each generated live executable.

During pipeline generation:

1. Resolve selected component implementations.
2. Determine requested observability capabilities.
3. Propagate compatible Cargo features.
4. Verify the resolved dependency feature graph.
5. Compile the selected executable.
6. Record observability features in build provenance.

Important: Cargo features are additive and may be unified across dependency paths.

Disabling a feature at the executable level does not guarantee its absence if another dependency activates it.

Inspect the actual resolved feature graph.

When necessary, isolate specialized builds so unrelated workspace members cannot unintentionally activate optional instrumentation.

Do not rely solely on `--no-default-features` as proof that all observability code has been excluded.

## 10. Verification

When modifying observability code, verify all supported configurations.

Illustrative commands, replacing `mf-live-instance` with the actual package:

```bash
set -o pipefail

cargo check -p mf-live-instance --no-default-features 2>&1 | cpout

cargo check -p mf-live-instance \
    --no-default-features \
    --features obs-logs 2>&1 | cpout

cargo check -p mf-live-instance \
    --no-default-features \
    --features obs-latency 2>&1 | cpout

cargo check -p mf-live-instance \
    --no-default-features \
    --features obs-detailed 2>&1 | cpout
```

Inspect enabled features:

```bash
cargo tree -p mf-live-instance -e features | cpout
```

### Correctness

Verify that disabling instrumentation does not change:

- Event processing.
- Order-book reconstruction.
- Feature computation.
- Model predictions.
- Strategy decisions.
- Error propagation.
- Required integrity and recovery behavior.

Use equivalent test inputs across configurations.

### Compilation

Confirm:

- Minimal builds compile successfully.
- Instrumented builds compile successfully.
- Optional dependencies are not accidentally activated.
- Instrumentation-only code is absent from minimal builds.

### Performance

Where relevant, compare:

- Minimal build.
- Sampled build.
- Diagnostic build.

Measure throughput, p50/p99/p99.9 latency, allocations, and CPU utilization.

Use controlled benchmark conditions.

Do not claim zero total observability overhead without distinguishing excluded instrumentation from mandatory operational mechanisms.

## 11. Implementation Workflow

When applying this skill:

1. Inspect existing logging and telemetry architecture.
2. Identify performance-critical execution paths.
3. Classify mandatory versus optional behavior.
4. Identify existing feature conventions.
5. Introduce or reuse appropriate Cargo features.
6. Apply conditional compilation to optional instrumentation.
7. Remove unnecessary instrumentation dependencies from minimal builds.
8. Preserve existing computational and recovery semantics.
9. Verify Cargo feature propagation.
10. Test all supported configurations.
11. Benchmark when the change affects hot-path performance.
12. Report changes, verification results, and remaining limitations.

Avoid broad refactoring unless necessary to achieve the requested behavior.

## 12. Prohibited Patterns

Do not introduce:

- Mandatory logging in hot-path component interfaces.
- Mandatory telemetry initialization in minimal builds.
- Runtime observability checks when compile-time exclusion is required.
- Synchronous formatting or file writes during event processing.
- Unbounded diagnostic queues.
- Blocking telemetry publication.
- Shared mutex-protected metrics updated for every market event without justification.
- Unnecessary event cloning for diagnostics.
- Feature flags that silently disable required correctness checks.
- Observability-specific branches in computational algorithms.

Do not replace an existing working telemetry system solely for architectural aesthetics.

Prefer minimal, measurable improvements.

## 13. Completion Criteria

A change is complete when:

- Optional instrumentation is compile-time selectable.
- Minimal builds do not execute excluded instrumentation.
- Optional instrumentation dependencies are excluded where feasible.
- No mandatory hot-path blocking is introduced.
- All supported build configurations compile.
- Existing correctness and recovery tests pass.
- Observability settings are reflected in build provenance where applicable.
- Performance effects are measured when relevant.

## Guiding Principle

**Observability should be a compile-time capability of MarketForge live executables, not a mandatory runtime dependency of their computational components.**

Preserve maximum execution performance while retaining optional diagnostic builds.

## References

- Cargo Features:
  https://doc.rust-lang.org/cargo/reference/features.html

- Cargo Feature Resolution:
  https://doc.rust-lang.org/cargo/reference/resolver.html

- Rust Conditional Compilation:
  https://doc.rust-lang.org/reference/conditional-compilation.html

- Tracing Compile-Time Filters:
  https://docs.rs/tracing/latest/tracing/level_filters/index.html
