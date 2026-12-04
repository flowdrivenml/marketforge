## Purpose

Testing answers three questions:

1. **Is the algorithm implemented correctly?**
2. **Do the parts work correctly together?**
3. **Does the result make sense on real data?**
---
## 1. Exact Tests

Use tiny inputs where the expected result can be calculated manually.

For bars, test:

- Exact closing event.
- Threshold calculation.
- Initialization.
- Reset behavior.
- Warmup behavior.

For features, test:

- Exact state updates.
- Exact formulas.
- Mathematical bounds.
- Derived parameters.

These are the main tests used while coding.

Example:

```bash
cargo test -p bars tick_imbalance
```

---

## 2. Fixture Tests

Use larger deterministic datasets:

```text
tests/fixtures/
├── trades/
├── depth/
├── bars/
└── expected/
```

Examples:

```text
trades_10k.csv
trades_100k.csv
trades_1m.csv
flat_prices.csv
trending.csv
alternating.csv
```

Fixtures are used to test realistic long-running behavior.

They should be reusable by Rust tests, Python validation, and notebooks.

---

## 3. Parameter Validation

Test parameter boundaries and invalid values.

Example:

```text
h = -1       -> invalid
h = 0        -> invalid
h = 1        -> valid

T_min = 0    -> invalid
T_min = 1    -> valid
```

Also test:

- Missing required parameters.
- Wrong types.
- Unknown parameters.
- Invalid parameter combinations.

---

## 4. Parameter-Grid Tests

Store parameter grids separately:

```text
tests/grids/
├── tick_imbalance_bar.yaml
├── trade_entropy.yaml
└── ...
```

Example:

```yaml
h_T: [1, 5, 20, 100, 1000]
h_b: [1, 10, 100, 1000, 10000]
T_init: [10, 100, 1000, 10000]
mu_b_init: [-1.0, -0.5, 0.0, 0.5, 1.0]
T_min: [1, 10, 100]
```

One compiled test can run thousands of combinations.

Grid tests check invariants rather than exact expected output.

For example:

```text
threshold >= 1
expected bar size > 0
mu remains between -1 and 1
tick_count >= T_min
same input + same parameters = same output
```

---

## 5. Feature Timing Tests

Features are tested according to when they update.

### Continuous Features

```text
events
  ↓
feature state
```

Test the feature directly on event fixtures.

Bars are only needed when testing snapshot timing.

### Bar-Local Features

```text
events inside bar
       ↓
accumulator
       ↓
final value
```

Test the accumulator independently where possible.

### Post-Bar Features

```text
completed bars
      ↓
feature
```

Use prepared bar fixtures rather than raw trades.

---

## 6. Input Tests

`io-input` is tested separately:

```text
CSV / JSON
     ↓
canonical records
```

Verify:

- Parsed values.
- Required fields.
- Invalid input.
- Large files.
- Multiple files.

No bar or feature calculation is needed.

---

## 7. Output Tests

`io-output` is tested separately:

```text
known records
     ↓
Parquet
     ↓
read back
     ↓
compare
```

Check:

- Schema.
- Column names.
- Types.
- Values.
- Row count.

Compare logical values, not raw Parquet bytes.

---

## 8. Python Cross-Validation

Keep simple Python reference implementations:

```text
python/reference/
├── tick_imbalance_bar.py
├── trade_entropy.py
└── ...
```

Run the same:

```text
fixture + parameters
```

through Rust and Python.

Compare:

- Bar boundaries.
- States.
- Thresholds.
- Feature values.

Use numerical tolerances for floating-point values.

---

## 9. Integration Tests

Only after individual parts work.

Examples:

```text
io-input + bars
```

```text
bars + continuous features
```

```text
bars/features + io-output
```

Full pipeline:

```text
CSV / JSON
     ↓
bars
     ↓
features
     ↓
Parquet
```

Integration tests should be much fewer than algorithm tests.

---

## 10. Development Order

For every new bar or feature:

```text
1. Write mathematical documentation
2. Implement algorithm
3. Add exact tests
4. Add fixture test
5. Test parameter validation
6. Run parameter grid
7. Compare with Python
8. Add required integration test
9. Validate on historical data
```

---

## Test Frequency

| Test | While Coding | Before Commit | Full Validation |
|---|---:|---:|---:|
| Exact tests | Yes | Yes | Yes |
| Parameter validation | Yes | Yes | Yes |
| Small fixtures | Yes | Yes | Yes |
| Large fixtures | Optional | Yes | Yes |
| Small parameter grid | Optional | Yes | Yes |
| Full parameter grid | No | Optional | Yes |
| Python comparison | Optional | Yes | Yes |
| Integration tests | Optional | Yes | Yes |
| Historical analysis | No | No | When evaluating method |

---

## Compile Strategy

Test the smallest relevant crate.

```bash
cargo test -p bars
```

```bash
cargo test -p features-event trade_entropy
```

```bash
cargo test -p io-input
```

```bash
cargo test -p io-output
```

Only integration tests should intentionally combine several crates.

---

## Definition of Done

A bar or feature is complete when:

- Documentation exists.
- Exact tests pass.
- Parameter validation passes.
- Fixture tests pass.
- Parameter-grid tests pass.
- Python output agrees.
- Required integration tests pass.
- Real-data behavior has been inspected.

---

## Core Rule

```text
Exact tests       -> formula correctness
Fixtures          -> long-run behavior
Parameter grids   -> robustness
Python            -> independent verification
Integration tests -> parts work together
Historical data   -> practical usefulness
```