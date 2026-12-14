# Optimization Evaluation

Status: Planned architecture.

## 1. Objective

Establish scientifically meaningful and reproducible optimization objectives.

Optimization quality depends on measurement methodology, correctness and experimental comparability.

## 2. Evaluation Contract

Each study defines applicable:

- Objective metrics.
- Optimization directions.
- Measurement boundaries.
- Units.
- Constraints.
- Workload identity.
- Warm-up procedure.
- Measurement duration.
- Sample requirements.
- Repetition policy.
- Aggregation methodology.
- Independent validation procedure.

Support single-objective and multi-objective optimization.

## 3. Live Benchmark Modes

| Mode | Purpose |
|---|---|
| Deterministic replay | Computational performance and correctness |
| Closed-loop socket replay | Controlled message and burst processing |
| Scheduled socket replay | Queueing, overload and scheduling behavior |
| Controlled network replay | Networking, TLS and host interaction |
| Exchange observation | Operational validation |

Preserve existing benchmarks and their declared measurement boundaries.

Introduce scheduled-arrival workloads where queueing and sustained load matter.

## 4. Scheduled Replay

Generate financial observations using an independent arrival schedule.

Record applicable:

- Scheduled arrival.
- Actual injection time.
- Transport reception.
- Decode completion.
- Processing completion.
- Decision completion.

Use compatible clocks for measured intervals.

Measure generator delay independently.

Detect:

- Backlog accumulation.
- Coordinated omission.
- Dropped observations.
- Bounded-buffer exhaustion.
- Throughput saturation.

Do not allow slower consumers to silently reduce the intended offered load.

## 5. Live Performance Metrics

### Latency

- p50.
- p95.
- p99.
- p99.9.
- Maximum.
- Distribution characteristics.

### Throughput

- Messages per second.
- Financial observations per second.
- Bytes per second.
- Sustainable offered load.
- Backlog progression.

### Resource Consumption

- CPU utilization.
- CPU cycles where accessible.
- Allocations.
- Peak resident memory.
- Context switches.
- CPU migrations.
- Cache behavior where accessible.
- Idle CPU consumption.

### Reliability

- Missing observations.
- Duplicate observations.
- Ordering violations.
- Protocol failures.
- Connection stability.
- Recovery outcomes.
- Measurement overflow and rejected samples.

## 6. Example Objective

For latency-sensitive execution, a candidate objective is:

\[
\min_{\theta}
\operatorname{median}_{r}
Q_{0.99}(L_{\theta,r})
\]

Subject to:

\[
\begin{aligned}
E_{\theta} &= 0 \\
D_{\theta} &= 0 \\
T_{\theta} &\geq T_{\min} \\
B_{\theta} &\leq B_{\max} \\
C_{\theta} &\leq C_{\max}
\end{aligned}
\]

Where:

| Symbol | Meaning |
|---|---|
| θ | Candidate configuration |
| r | Independent repetition |
| L | Latency distribution |
| E | Correctness violations |
| D | Unexpected observation loss |
| T | Throughput |
| B | Backlog |
| C | CPU consumption |

The objective and constraints remain study-specific.

## 7. Statistical Methodology

- Establish an explicit baseline.
- Use representative input workloads.
- Randomize or interleave candidate evaluation order where appropriate.
- Repeat measurements.
- Preserve raw measurement evidence.
- Establish sufficient sample counts for tail estimates.
- Quantify uncertainty.
- Account for environmental variation.
- Identify practically insignificant improvements.
- Validate selected candidates against independent workloads.

Do not select production configurations solely from isolated best-case measurements.

## 8. Financial Research Evaluation

Support applicable:

- Predictive accuracy.
- Forecast error.
- Information coefficient.
- Risk-adjusted returns.
- Drawdown.
- Turnover.
- Transaction costs.
- Statistical robustness.
- Parameter stability.

Preserve temporal validation and scientific evaluation contracts established by Lab.

Keep optimization and independent final evaluation partitions distinct.

## 9. Existing Infrastructure

Inspect and reuse applicable implementations under:

- `engine/src/shared/measurement/`
- `workshop/benchmarking/`
- `workshop/conformance/`
- `workshop/components/observability/`

Preserve existing evidence compatibility checks.

Introduce explicit comparison contracts identifying permitted optimization dimensions and invariant experimental conditions.

Do not weaken existing equivalent-experiment validation.

## 10. Acceptance

A selected configuration must have:

- Applicable correctness evidence.
- Identifiable executable or implementation artifacts.
- Reproducible workload definitions.
- Sufficient measurement evidence.
- Explicit resource requirements.
- Independent validation results.
- Declared applicability limitations.
