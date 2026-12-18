# Python and Rust Integration

The [isolated Linux trial target](../../../forge/deployment/RUNNER.md) implements
the executable invocation boundary in §3 for managed research replays.
It exercises separate client and target ownership, staged artifact pins,
status, cancellation and recovery under the
[trial lifecycle](../optimization/TRIAL_EXECUTION.md#5-remote-execution).
The broader Python and Rust integration below remains an architectural
reference. Remote trial transport, system services and measurement campaigns
remain outside this local implementation.

## 1. Objective

Provide efficient interoperability between Python research and Rust computational implementations while preserving independent static Live execution.

## 2. Integration Modes

| Mode | Application |
|---|---|
| Executable invocation | Isolated computational workloads |
| Native Python extension | Repeated in-memory Rust computation |
| Static Rust composition | Continuous latency-sensitive execution |
| Python execution adapter | Explicitly selected Python-dependent workloads |

Select interfaces according to computational requirements and measured overhead.

## 3. Executable Invocation

Use previously compiled Rust executables for:

- Historical processing.
- Independent simulations.
- Static Live benchmarking.
- Remote execution.
- Failure-isolated experiments.

Exchange information through:

- Structured workload configuration.
- Machine-readable execution reports.
- Process exit status.
- Committed artifact manifests.
- Parquet datasets where appropriate.

Prefer existing Engine execution contracts.

Avoid parsing human-readable logs for authoritative execution results.

Avoid invoking Cargo repeatedly for compatible optimization trials.

## 4. Native Python Extensions

Support direct Python access to reusable Rust implementations where process boundaries or repeated dataset loading introduce significant overhead.

Candidate technologies:

- PyO3.
- maturin.
- NumPy-compatible buffers.
- Arrow C Data Interface.

Keep bindings thin and computational implementations independent of Python-specific types.

See [Native Bindings](../integration/native-bindings.md).

## 5. Python-Defined Components

Support future Python interfaces for:

- Component configuration.
- Computational graph construction.
- Parameter selection.
- Builder invocation.
- Model training.
- Experimental implementation.

Where supported, resolve Python-defined configurations into concrete Rust implementations before compilation.

Illustrative workflow:

```python
instance = LiveInstance(
    source=BybitTrades(...),
    features=[
        RollingMean(window=100),
        Volatility(window=500),
    ],
    strategy=ThresholdStrategy(...),
)

artifact = builder.compile(instance)
```

The example represents a declarative composition interface.

Static compilation requires corresponding supported native implementations or explicitly supported code generation.

Arbitrary Python source does not constitute a statically compilable Rust component.

## 6. Python-Executed Components

Support future Python-dependent components only through explicitly selected execution boundaries.

Potential implementations:

- Embedded CPython.
- Persistent Python worker.
- Shared-memory batch exchange.
- Native inference runtime for compatible exported models.

Evaluate:

- Interpreter transition overhead.
- Data conversion.
- Scheduling latency.
- Memory ownership.
- Failure isolation.
- Backpressure.
- Runtime dependency size.
- Packaging complexity.
- Deadline behavior.

Define execution failure and stale-result policies.

Preserve Rust ownership of latency-sensitive market-data processing where applicable.

## 7. Data Exchange

Prefer:

- Typed numerical arrays.
- Contiguous buffers.
- Columnar memory.
- Explicit schemas.
- Batch-oriented interfaces.
- Compact configuration objects.
- Compact measurement summaries.

Avoid:

- Per-event Python callbacks in latency-sensitive static compositions.
- Repeated serialization of unchanged datasets.
- Unnecessary Python object materialization.
- Repeated conversion through intermediate representations.

Preserve financial units, precision, nullability, timestamps and identity semantics across boundaries.

## 8. Dependency Isolation

Keep Python bindings optional.

Ordinary Rust components must compile independently of Python bindings.

Ordinary static Live instances must remain executable without:

- Python interpreter.
- Jupyter.
- Optuna.
- Forge.
- Python extension modules.
- Research environment dependencies.

Python-dependent instances must explicitly declare their runtime requirements.

## 9. Verification

Compare equivalent workloads through supported interfaces.

Measure:

- Invocation overhead.
- Initialization cost.
- Data transfer cost.
- Allocation behavior.
- Computational throughput.
- Memory retention.
- Numerical equivalence.
- End-to-end latency.
- Failure behavior.

Select integration mechanisms using representative measurements.
