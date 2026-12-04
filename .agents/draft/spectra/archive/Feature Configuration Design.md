## Purpose

This document defines the configuration contract for the Rust feature-generation system.

The design intentionally keeps `features.yaml` small. The YAML file describes only:

- Shared parameters used by feature implementations.
- Which hardcoded features should be generated.
- Feature-specific parameter overrides.
- Optional bulk generation through parameter sweeps or explicit cases.

The YAML file does **not** describe input locations, output locations, file discovery, data normalization, transports, output formats, or feature formulas.

The central design rule is:

> The configuration declares which features to generate and which parameters to test. Rust code defines what each feature means.

---

## Design Goals

The configuration system should provide:

- Minimal scrolling.
- No inactive feature sections.
- No repeated structural definitions.
- Hardcoded semantic feature names.
- Strict and deterministic validation.
- Full flexibility for feature-specific parameters.
- Compact Cartesian parameter generation.
- Only one input contract and one output format.
- No configuration options that are not currently needed.

The configuration should expose **research parameters**, not application infrastructure.

---

## System Boundary

The system is divided into three responsibilities:

```text
Python preparation
        ↓
Prepared CSV/JSON input bundle
        ↓
Rust feature generator
        ↓
Single Parquet output
```

### Python Responsibility

A separate Python process prepares the input bundle.

Python may perform operations such as:

- Finding source files.
- Selecting files for a run.
- Renaming fields.
- Converting external schemas into the canonical schema.
- Sorting records.
- Combining or splitting files.
- Validating exchange-specific formats.
- Creating the deterministic input bundle consumed by Rust.

This Python preparation layer is outside the Rust feature-generation configuration.

Rust does not contain configuration for Python preprocessing.

### Rust Responsibility

Rust receives:

- One prepared input location.
- One output location.
- One feature configuration file.

Rust then:

- Validates the prepared input structure.
- Loads the feature configuration.
- Expands feature sweeps and cases.
- Instantiates hardcoded feature implementations.
- Processes the input data.
- Writes the result as Parquet.

---

## Command-Line Interface

Input and output locations are provided through command-line arguments.

They must not appear in `features.yaml`.

Example:

```bash
regyra-features \
  --config config/features.yaml \
  --input /data/prepared/run-001 \
  --output /data/features/run-001.parquet
```

The three runtime arguments have separate responsibilities:

| Argument | Responsibility |
|---|---|
| `--config` | Location of the feature-generation YAML file |
| `--input` | Location of the prepared deterministic input bundle |
| `--output` | Location of the resulting Parquet file |

The YAML file must not contain:

```yaml
input: ...
output: ...
source: ...
destination: ...
transport: ...
backend: ...
format: ...
```

There is one input contract and one output contract. They are not selectable through YAML.

---

## Input Contract

Rust accepts only prepared:

- CSV files.
- JSON files.

The exact record structure is deterministic and documented separately as the input-bundle contract.

The feature configuration does not define:

- CSV column mappings.
- JSON field mappings.
- Field aliases.
- Timestamp field names.
- Numeric scaling rules.
- Product discovery.
- File-name patterns.
- Delimiters.
- JSON framing.
- Schema inference.
- Type inference.

The Python preparation layer must convert external data into the canonical structure before Rust receives it.

Rust should reject input when:

- A required file is missing.
- A required field is missing.
- An unexpected field is forbidden by the canonical schema.
- A value has the wrong type.
- The file format is neither CSV nor JSON.
- The bundle layout does not match the deterministic input contract.
- Records violate required ordering or consistency rules.

Rust must not silently guess, repair, rename, or reinterpret malformed input.

---

## Output Contract

Rust writes only Parquet.

The output format is not configurable.

The following are therefore not allowed in `features.yaml`:

```yaml
output_format: csv
compression: ...
writer: ...
row_group_size: ...
partitioning: ...
emit_json: ...
emit_arrow: ...
```

Output behavior such as Parquet compression and row-group handling is defined by the Rust implementation.

Each run produces one Parquet output at the location supplied through `--output`.

No separate YAML, JSON, CSV, Arrow, or manifest sidecar files are created.

For reproducibility, the Parquet metadata may contain:

- The original feature configuration.
- The fully resolved feature instances.
- A configuration hash.
- The Rust build or Git commit identifier.
- The feature-registry version.

This metadata remains inside the Parquet file and does not create additional output artifacts.

---

## Top-Level YAML Structure

The feature configuration has exactly three top-level sections:

```yaml
grid:
  width: 40.0
  origin: 0.0

depth_grouping:
  bps_span: 500.0
  num_buckets: 8
  method: exponential
  rho: 1.8

features:
  - trade_entropy
  - depth_entropy
```

The allowed top-level keys are:

```text
grid
depth_grouping
features
```

Unknown top-level keys must cause a configuration error.

This prevents the file from gradually becoming a general application configuration.

---

## Shared Configuration

The `grid` and `depth_grouping` sections are shared by all relevant features.

They are declared once and must not be repeated inside individual feature declarations.

### `grid`

```yaml
grid:
  width: 40.0
  origin: 0.0
```

| Parameter | Meaning |
|---|---|
| `width` | Shared bucket width in absolute price units |
| `origin` | Shared reference or origin price |

Validation rules:

- `width` must be finite and greater than zero.
- `origin` must be finite.

Per-feature grid overrides are not supported.

All features that consume the absolute-price grid receive the same resolved `grid` values.

### `depth_grouping`

```yaml
depth_grouping:
  bps_span: 500.0
  num_buckets: 8
  method: exponential
  rho: 1.8
```

| Parameter | Meaning |
|---|---|
| `bps_span` | Symmetric depth span around the mid-price, measured in basis points |
| `num_buckets` | Number of depth buckets per side |
| `method` | Depth grouping method |
| `rho` | Exponential growth factor used by the exponential method |

Supported methods:

```text
linear
log
exponential
```

Validation rules:

- `bps_span` must be finite and greater than zero.
- `num_buckets` must be an integer greater than zero.
- `method` must be one of the supported hardcoded values.
- `rho` must be greater than `1` when `method: exponential`.
- `rho` should be omitted when it is not used by the selected method.

Per-feature depth-grouping overrides are not supported.

All features that consume grouped depth receive the same resolved `depth_grouping` values.

---

## Feature Identity

Every feature is represented by a hardcoded semantic name.

Examples:

```text
trade_entropy
depth_entropy
depthwith_entropy
trade_asymmetry
depth_asymmetry
trade_burstiness
```

The feature name identifies the complete feature contract.

For example, `trade_entropy` determines internally:

- Which input data it consumes.
- Which entropy formula it uses.
- How trade events are transformed into symbols.
- Which parameters are available.
- Which defaults apply.
- Which numerical guards apply.
- Which state is maintained.
- Which values are emitted.

Similarly, `depth_entropy` may use a different formula, different symbolization, different state, and a different parameter set.

The configuration must therefore not contain a generic product selector such as:

```yaml
- entropy:
    product: trades
```

It must use the complete feature identity:

```yaml
- trade_entropy
```

The following generic structural fields are not part of the feature configuration:

```yaml
product: ...
operator: ...
formula: ...
geometry: ...
category: ...
mode: ...
symbolizer: ...
```

Anything that defines the mathematical identity of a feature belongs in the hardcoded implementation and its dedicated documentation.

---

## Feature Documentation

Each hardcoded feature has its own documentation page.

For example:

```text
docs/features/trade_entropy.md
docs/features/depth_entropy.md
docs/features/depthwith_entropy.md
```

Each feature document defines:

- The feature meaning.
- Required input data.
- Mathematical specification.
- Accepted parameters.
- Parameter types.
- Default values.
- Parameter ranges and constraints.
- Warmup behavior.
- Output values.
- Memory and computational requirements.

`features.yaml` should not repeat this information.

---

## Feature List

Features are declared as a YAML sequence:

```yaml
features:
  - trade_entropy
  - depth_entropy
  - depthwith_entropy
```

Presence means enabled.

There is no `enabled` field.

This:

```yaml
features:
  - trade_entropy
```

means that `trade_entropy` is enabled using its hardcoded defaults.

The configuration must not use:

```yaml
trade_entropy:
  enabled: true
```

It must also not contain inactive feature catalogues such as:

```yaml
trade_entropy:
  enabled: false

depth_entropy:
  enabled: false

depthwith_entropy:
  enabled: true
```

Only requested features appear in the file.

---

## Supported Feature Declaration Forms

A feature entry has two primary forms.

### Default Form

A bare feature name uses all hardcoded defaults:

```yaml
features:
  - trade_entropy
```

Compact YAML is also valid:

```yaml
features: [trade_entropy, depth_entropy, depthwith_entropy]
```

### Parameterized Form

A feature name may map directly to its parameter overrides:

```yaml
features:
  - trade_entropy:
      h: 200
      w: 3
      log_base: 2
```

The equivalent one-line YAML is:

```yaml
features:
  - trade_entropy: {h: 200, w: 3, log_base: 2}
```

Both forms have exactly the same meaning.

One-line versus multiline formatting is a user preference. It does not create separate configuration semantics.

There is no unnecessary `params` wrapper:

```yaml
# Not used
features:
  - name: trade_entropy
    params:
      h: 200
      w: 3
```

The direct form is used instead:

```yaml
features:
  - trade_entropy: {h: 200, w: 3}
```

---

## Feature Parameter Contracts

Each hardcoded feature owns its own parameter schema.

Conceptually:

```text
trade_entropy
    accepts: h, w, log_base, ...

depth_entropy
    accepts: its own parameter set

depthwith_entropy
    accepts: its own parameter set
```

Features are not required to share a universal parameter structure.

This is valid when `h` and `w` belong to the `trade_entropy` schema:

```yaml
features:
  - trade_entropy: {h: 200, w: 3}
```

This must fail when `depth_levels` is not accepted by `trade_entropy`:

```yaml
features:
  - trade_entropy: {depth_levels: 20}
```

Unknown parameters must cause an error.

Invalid parameter types must cause an error.

Invalid mathematical combinations must cause an error.

No parameter may be silently ignored.

Derived values should normally remain internal.

For example, when an update coefficient is derived from a half-life, the configuration should expose the half-life rather than both values:

```yaml
features:
  - trade_entropy: {h: 200}
```

The derived coefficient is calculated by the feature implementation.

---

## Repeated Feature Types

Because `features` is a sequence, the same hardcoded feature may appear more than once:

```yaml
features:
  - trade_entropy: {h: 200, w: 3}
  - trade_entropy: {h: 800, w: 5}
```

This is valid because the two entries represent different resolved feature instances.

A mapping with duplicate keys is not used:

```yaml
# Invalid design
features:
  trade_entropy: {h: 200, w: 3}
  trade_entropy: {h: 800, w: 5}
```

Each sequence entry must contain exactly one hardcoded feature name.

---

## Bulk Feature Generation

Feature parameters may be generated in bulk with either:

- `sweep`
- `cases`

These are the only bulk-generation mechanisms in the YAML contract.

The configuration does not support embedded loops, conditions, expressions, scripts, or templates.

---

## Fixed Parameters and `sweep`

Parameters outside `sweep` remain fixed.

Parameters inside `sweep` vary.

Example:

```yaml
features:
  - trade_entropy:
      log_base: 2
      w: 3
      sweep:
        h: [100, 200, 500, 1000]
```

This generates four instances:

```text
trade_entropy(h=100,  w=3, log_base=2)
trade_entropy(h=200,  w=3, log_base=2)
trade_entropy(h=500,  w=3, log_base=2)
trade_entropy(h=1000, w=3, log_base=2)
```

In this example:

- `log_base` remains fixed at `2`.
- `w` remains fixed at `3`.
- Only `h` changes.

The same configuration may be written on one line:

```yaml
features:
  - trade_entropy: {log_base: 2, w: 3, sweep: {h: [100, 200, 500, 1000]}}
```

---

## Cartesian Sweeps

When several parameters appear inside `sweep`, Rust generates their Cartesian product.

Example:

```yaml
features:
  - trade_entropy:
      log_base: 2
      sweep:
        h: [100, 500, 1000]
        w: [2, 3]
        epsilon: [1e-10, 1e-12]
```

This generates:

```text
3 h values
× 2 w values
× 2 epsilon values
= 12 feature instances
```

`log_base` remains fixed at `2` for all twelve instances.

The merge rule is:

```text
hardcoded feature defaults
        ↓
fixed parameters outside sweep
        ↓
one selected value from each sweep dimension
```

A parameter must not appear both as a fixed parameter and inside `sweep`.

This is invalid:

```yaml
features:
  - trade_entropy:
      h: 200
      sweep:
        h: [100, 500]
```

The loader must reject it because `h` cannot be both fixed and variable.

---

## Lists Are Not Automatically Sweeps

A YAML list outside `sweep` is a literal feature parameter.

For example:

```yaml
features:
  - depth_entropy:
      bins: [-1.0, -0.25, 0.0, 0.25, 1.0]
```

This represents one feature instance with one `bins` list.

It does not generate five feature instances.

Only values placed explicitly under `sweep` are expanded.

This rule prevents ambiguity because some feature parameters naturally contain:

- Bin edges.
- Threshold arrays.
- Matrix rows.
- State labels.
- Lag collections.
- Nested parameter objects.

---

## Sweeping List-Valued Parameters

A complete list may itself be one sweep candidate.

Example:

```yaml
features:
  - depth_entropy:
      sweep:
        bins:
          - [-1.0, 0.0, 1.0]
          - [-2.0, -0.5, 0.5, 2.0]
        h: [100, 500]
```

This creates the Cartesian product of:

- Two complete `bins` configurations.
- Two `h` values.

The result is four feature instances.

The loader treats each nested list under `bins` as one complete candidate value.

---

## Explicit `cases`

`cases` is used when parameter combinations should be selected explicitly instead of combined as a Cartesian product.

Example:

```yaml
features:
  - trade_entropy:
      log_base: 2
      cases:
        - {h: 200, w: 3}
        - {h: 800, w: 5}
```

This creates exactly two instances:

```text
trade_entropy(h=200, w=3, log_base=2)
trade_entropy(h=800, w=5, log_base=2)
```

It does not create:

```text
h=200, w=5
h=800, w=3
```

Parameters outside `cases` remain fixed for every case.

A parameter declared outside `cases` must not also appear inside a case.

This is invalid:

```yaml
features:
  - trade_entropy:
      w: 3
      cases:
        - {h: 200, w: 5}
```

The loader must reject the duplicate declaration of `w`.

---

## `sweep` and `cases` Are Mutually Exclusive

A single feature entry may use:

- Neither mechanism.
- `sweep`.
- `cases`.

It may not use both.

Invalid:

```yaml
features:
  - trade_entropy:
      sweep:
        h: [100, 200]
      cases:
        - {w: 3}
        - {w: 5}
```

Combining the two would make expansion semantics unnecessarily complex.

When a research design cannot be expressed clearly as a Cartesian product, explicit `cases` should be used.

---

## Bulk-Generation Validation

The loader must validate bulk generation before processing data.

Validation includes:

- `sweep` must be a mapping.
- Every sweep dimension must contain a non-empty list.
- `cases` must contain a non-empty list.
- Every case must be a parameter mapping.
- A feature entry cannot contain both `sweep` and `cases`.
- Fixed and variable parameter names cannot overlap.
- Every generated instance must pass the feature-specific validator.
- Duplicate resolved instances must be rejected.
- Expansion beyond a fixed implementation safety limit must be rejected.

The loader should report the expansion summary before execution:

```text
trade_entropy: 12 instances
depth_entropy: 4 instances
depthwith_entropy: 1 instance
total: 17 instances
```

The safety limit is a Rust implementation constant. It is not another YAML parameter.

---

## Deterministic Expansion Order

Expansion order must be deterministic.

The order is based on:

- Feature entries in their YAML sequence order.
- Sweep dimensions in their declared order.
- Values within each sweep list in their declared order.
- Cases in their declared sequence order.

Running the same input and the same configuration must always produce the same resolved feature ordering.

The feature list order should also define the logical output order where the Parquet schema permits it.

---

## Internal Feature Instance Identity

Users do not need to manually name every generated feature instance.

Rust assigns each resolved instance a deterministic internal identifier.

Conceptually:

```text
trade_entropy__h-200__w-3
trade_entropy__h-800__w-5
```

For deeply nested or long configurations, Rust may use a stable parameter hash:

```text
depth_entropy__8f31a7c2
```

The complete resolved parameters remain stored in Parquet metadata, so the identifier does not need to contain every value.

Two instances that resolve to exactly the same feature name and parameter set are duplicates and should cause a validation error.

---

## Configuration Resolution

The configuration loader follows one deterministic resolution process:

```text
Parse strict YAML
        ↓
Validate top-level structure
        ↓
Load shared grid and depth-grouping settings
        ↓
Resolve each hardcoded feature name
        ↓
Load that feature's parameter schema and defaults
        ↓
Apply fixed parameter overrides
        ↓
Expand sweep or cases
        ↓
Validate every resolved feature instance
        ↓
Assign deterministic internal identifiers
        ↓
Build the execution plan
        ↓
Process prepared input
        ↓
Write Parquet
```

There is one fully resolved internal representation regardless of whether the user wrote:

```yaml
- trade_entropy
```

or:

```yaml
- trade_entropy: {h: 200, w: 3}
```

or:

```yaml
- trade_entropy:
    w: 3
    sweep:
      h: [100, 200, 500]
```

---

## Strict YAML Rules

The configuration loader should use strict behavior.

It must reject:

- Duplicate YAML keys.
- Unknown top-level keys.
- Unknown feature names.
- Unknown feature parameters.
- Invalid parameter types.
- Invalid parameter ranges.
- Empty `features`.
- Empty `sweep` dimensions.
- Empty `cases`.
- Duplicate resolved instances.
- Fields that are present but ignored.
- Multiple feature names inside one sequence item.

Invalid:

```yaml
features:
  - trade_entropy:
      h: 200
    depth_entropy:
      h: 500
```

Valid:

```yaml
features:
  - trade_entropy: {h: 200}
  - depth_entropy: {h: 500}
```

The system should fail before reading and processing the complete input bundle whenever the configuration itself is invalid.

---

## Complete Canonical Example

```yaml
grid:
  width: 40.0
  origin: 0.0

depth_grouping:
  bps_span: 500.0
  num_buckets: 8
  method: exponential
  rho: 1.8

features:
  # Hardcoded defaults
  - depth_entropy
  - depthwith_entropy

  # One configured instance
  - trade_entropy: {h: 200, w: 3, log_base: 2}

  # Keep w and log_base fixed; sweep h
  - trade_entropy:
      w: 4
      log_base: 2
      sweep:
        h: [100, 250, 500, 1000]

  # Explicitly related parameter combinations
  - trade_entropy:
      log_base: 2
      cases:
        - {h: 200, w: 3}
        - {h: 800, w: 5}
```

The same file may be written more compactly:

```yaml
grid: {width: 40.0, origin: 0.0}
depth_grouping: {bps_span: 500.0, num_buckets: 8, method: exponential, rho: 1.8}

features:
  - depth_entropy
  - depthwith_entropy
  - trade_entropy: {h: 200, w: 3, log_base: 2}
  - trade_entropy: {w: 4, log_base: 2, sweep: {h: [100, 250, 500, 1000]}}
  - trade_entropy: {log_base: 2, cases: [{h: 200, w: 3}, {h: 800, w: 5}]}
```

Both versions have identical semantics.

---

## Minimal Configuration

The smallest useful configuration is:

```yaml
grid: {width: 40.0, origin: 0.0}
depth_grouping: {bps_span: 500.0, num_buckets: 8, method: exponential, rho: 1.8}
features: [trade_entropy]
```

This means:

- Use the declared shared grid.
- Use the declared shared depth grouping.
- Generate `trade_entropy` using its hardcoded defaults.
- Read input from the CLI-provided location.
- Write one Parquet result to the CLI-provided location.

---

## Explicit Non-Goals

The feature configuration does not support:

- Input paths.
- Output paths.
- Input file discovery.
- Output format selection.
- Transport configuration.
- S3, Redis, Postgres, or TCP configuration.
- CSV or JSON field mappings.
- External schema aliases.
- Python preprocessing instructions.
- Generic product selection.
- Generic operator-product composition.
- Feature formulas.
- Feature implementation logic.
- Runtime scripting.
- Starlark.
- Embedded Python.
- Conditional expressions.
- Arbitrary loops.
- YAML-defined dependencies.
- User-defined feature names.
- Per-feature grid overrides.
- Per-feature depth-grouping overrides.
- `enabled` switches.
- `include` filters.
- `instances` wrappers.
- Manual instance names.
- Alternative output writers.
- Sidecar output files.

New complexity should be added only when a real feature cannot be represented by:

```text
hardcoded feature name
+ fixed parameters
+ sweep
+ cases
```

---

## Final Configuration Contract

The complete configuration language is intentionally small:

```yaml
grid: <shared grid parameters>

depth_grouping: <shared depth-grouping parameters>

features:
  - <feature_name>

  - <feature_name>:
      <fixed feature parameters>

  - <feature_name>:
      <fixed feature parameters>
      sweep:
        <parameter>: [<candidate values>]

  - <feature_name>:
      <fixed feature parameters>
      cases:
        - <explicit parameter combination>
        - <explicit parameter combination>
```

The final architectural rule is:

> Shared structure is declared once. Feature meaning is hardcoded. The YAML contains only active features and research parameters.