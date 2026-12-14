# Optimization Search Space

Status: Planned architecture.

## 1. Objective

Construct valid optimization candidates from explicitly supported parameters, implementations and deployment capabilities.

Avoid spending experimental resources on configurations already known to be incompatible.

## 2. Parameter Classification

| Classification | Examples | Required operation |
|---|---|---|
| Scientific | Indicator window, prediction horizon | Re-evaluate workload |
| Model | Learning rate, regularization | Retrain model |
| Runtime | Socket buffers, polling intervals | Reconfigure or restart |
| Composition | Parser, order book, representation | Resolve composition and potentially rebuild |
| Compiler | LTO, codegen units, target CPU | Recompile |
| Deployment | CPU affinity, scheduling | Reconfigure execution environment |
| Provisioning | Kernel boot parameters, firmware | Prepare separate environment |

Classify parameters according to actual implementation requirements.

A parameter may require compilation in one implementation and remain runtime-configurable in another.

## 3. Parameter Types

Support applicable:

- Integer ranges.
- Continuous ranges.
- Logarithmic ranges.
- Discrete numerical choices.
- Boolean choices.
- Categorical choices.
- Conditional parameters.
- Implementation selection.
- Compatible composition selection.

Reuse native Optuna distributions.

## 4. Conditional Search Spaces

Activate parameters only when applicable.

Examples:

- Worker count applies to compatible multithreaded runtimes.
- Model-specific parameters apply only to selected model families.
- Parser-specific settings apply only to the selected parser.
- NUMA placement applies where compatible topology exists.
- NIC parameters apply where supported by the selected interface.

Avoid inactive parameters influencing cache identities or configuration comparisons.

## 5. Compatibility Resolution

Use applicable:

- SDK contracts.
- Workshop Registry declarations.
- Builder compatibility resolution.
- Numerical representation requirements.
- Financial integrity contracts.
- Runtime affinity constraints.
- Host capability discovery.
- Available permissions.
- Resource budgets.

Reject unsupported combinations before expensive compilation or execution.

Distinguish unsupported configurations from empirically unsuccessful candidates.

## 6. Live Optimization Dimensions

### Runtime

- Runtime implementation.
- Current-thread or multithreaded execution.
- Worker count.
- Event polling intervals.
- Scheduling intervals.
- I/O processing budgets.

### Connectivity

- TCP settings.
- Socket buffer capacities.
- WebSocket buffering.
- Write and flush behavior.
- TLS implementations.
- Compatible protocol processing strategies.

### Composition

- Component implementation.
- Numerical representation.
- Native, separated and fused processing.
- Dispatch specialization.
- State ownership.
- Execution topology.
- Buffering strategy.

### Compilation

- Optimization level.
- Link-time optimization.
- Codegen units.
- Compatible CPU specialization.
- Profile-guided optimization.

### Deployment

- CPU placement.
- Scheduling.
- SMT-aware placement.
- NUMA locality.
- Memory policy.
- Network configuration.

Expose only implemented and verified dimensions.

## 7. Scientific Equivalence

Define the properties that must remain invariant during each study.

Performance studies must preserve applicable:

- Financial meaning.
- Input coverage.
- Numerical accuracy.
- Event ordering.
- Integrity guarantees.
- Required output semantics.
- Recovery behavior.

Do not obtain performance improvements by silently weakening required correctness guarantees.

## 8. Search Strategy

Support staged investigation:

1. Establish baseline.
2. Investigate individual parameter families.
3. Retain multiple promising candidates.
4. Investigate interactions between parameter families.
5. Refine selected configurations.
6. Validate independently.

Avoid assuming independent parameter optima compose into a global optimum.

Allow exhaustive search for small discrete spaces and adaptive optimization for larger spaces.
