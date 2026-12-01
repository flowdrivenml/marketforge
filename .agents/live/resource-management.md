# Live Resource Management

Status: Planned — deferred implementation.

## Objective

Introduce centralized, dynamic and automatic resource management within MarketForge Live.

The Resource Manager must coordinate resource allocation across continuous financial processing, recording, recovery, Bootstrap and supervised Historical Pipeline workloads.

## Existing Foundation

MarketForge already implements:

- Dynamic processing worker growth and retirement.
- Shared processor scheduling.
- Aggregate processing buffer accounting.
- Bounded Router queues.
- Runtime metrics.
- Management API and TUI controls.

Preserve and extend these capabilities rather than replacing them.

## Planned Capabilities

- Dynamic processing memory budgets.
- Dynamic Router buffer capacities.
- Global CPU allocation.
- Global memory allocation.
- Disk and I/O resource management.
- Automatic resource scaling.
- Workload admission and prioritization.
- Resource reservations and allocation limits.
- Historical Pipeline resource allocation by Live.
- Bootstrap process and descendant resource management.
- Management API and TUI integration.
- Resource utilization and allocation metrics.

## Automatic Scaling

Resource allocation should respond to actual workload requirements, including:

- CPU and memory utilization.
- Processing worker saturation.
- Incoming and processed event rates.
- Processing backlog.
- Queue and buffer occupancy.
- Financial processing latency.
- Recording and database pressure.
- Available system resources.

Scaling must support both resource growth and safe resource reduction.

Use hysteresis, cooldown periods and bounded adjustment steps to prevent allocation oscillation.

## Resource Authority

MarketForge Live remains the central resource allocation authority.

Individual subsystems manage their granted resources but must not independently compete for unrestricted server capacity.

Bootstrap receives resource grants from Live.

Forge Pipeline resolves its operation-specific execution settings within those grants.

Distinguish persistent configuration, granted allocations and actual resource consumption.

## Correctness Requirements

Resource adjustments must not silently:

- Discard accepted financial observations.
- Reset computational state.
- Violate financial ordering.
- Interrupt healthy independent streams.
- Introduce financial discontinuities.
- Exceed established resource limits.

Resource reductions must respect existing workload ownership and safe execution boundaries.

Distinguish accounted resource budgets from actual operating-system resource enforcement.

## Development Constraints

- Reuse existing infrastructure.
- Support Linux and macOS.
- Protect continuous Live execution from expensive Historical workloads.
- Keep exchange rate-limit authority separate from computational resource management.
- Establish allocation policies using actual workload measurements.
- Complete resource management before Bootstrap integration.

## Deferred Decisions

The exact architecture, allocation algorithms, scaling policies, configuration schemas, operating-system enforcement mechanisms and resource interfaces will be established during the dedicated Resource Management development milestone.

Do not introduce Resource Manager configuration or placeholder implementations during the current configuration milestone.
