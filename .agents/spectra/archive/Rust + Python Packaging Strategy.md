## Decision

Keep **one Git repository**, but package the Rust and Python parts as **separate internal components**.

The project should look like:

```text
mlfindgen
├── Rust engine
│   └── generates datasets
│
└── Python package
    ├── runs Rust experiments
    ├── performs optimization
    ├── investigates datasets
    └── visualizes results
```

The boundary between them should remain very small:

```text
Python
   ↓
configuration
   ↓
Rust executable
   ↓
Parquet + manifest
   ↓
Python
```

---

# Recommended Repository Structure

```text
mlfindgen/
├── Cargo.toml
│
├── crates/
│   ├── mlfindgen-core/
│   │   ├── src/
│   │   │   ├── events/
│   │   │   ├── book/
│   │   │   ├── bars/
│   │   │   ├── products/
│   │   │   ├── spatial/
│   │   │   ├── operators/
│   │   │   ├── output/
│   │   │   └── lib.rs
│   │   └── Cargo.toml
│   │
│   └── mlfindgen-engine/
│       ├── src/
│       │   └── main.rs
│       └── Cargo.toml
│
├── python/
│   └── mlfindgen/
│       ├── __init__.py
│       │
│       ├── engine/
│       │   ├── runner.py
│       │   ├── config.py
│       │   ├── manifest.py
│       │   └── errors.py
│       │
│       ├── optimization/
│       ├── analysis/
│       ├── visualization/
│       └── metrics/
│
├── pyproject.toml
│
├── configs/
├── research/
├── tests/
└── README.md
```

Keep the Rust workspace small.

Two Rust crates are enough:

```text
mlfindgen-core
mlfindgen-engine
```

---

# Rust Responsibilities

## `mlfindgen-core`

Contains the actual data-generation logic.

Examples:

```text
CSV / JSONL reading
canonical market events
event ordering
order-book reconstruction
bars
features
operators
labels
Parquet generation
configuration validation
```

It should know nothing about Python.

---

## `mlfindgen-engine`

Very thin executable around `mlfindgen-core`.

Responsibilities:

```text
parse CLI arguments
load configuration
call mlfindgen-core
report errors/progress
return exit code
```

Example:

```bash
mlfindgen-engine generate \
  --trades data/trades/ \
  --depth data/depth/ \
  --config runs/trial-0042/config.toml \
  --output runs/trial-0042/
```

The executable should remain independently usable.

---

# Python Responsibilities

Python handles:

```text
experiment configuration
parameter generation
Optuna optimization
running Rust repeatedly
reading Parquet
statistics
feature evaluation
exploratory analysis
visualization
research notes
```

Python should expose a simple wrapper around the Rust engine.

Example:

```python
from mlfindgen.engine import EngineRunner

engine = EngineRunner()

result = engine.generate(
    trades="data/trades",
    depth="data/depth",
    config="runs/trial-0042/config.toml",
    output="runs/trial-0042",
)
```

---

# Initial Python ↔ Rust Interface

Use:

```text
Python subprocess
```

Do **not** start with PyO3.

Python runs the already compiled Rust executable:

```python
import subprocess

subprocess.run(
    [
        "mlfindgen-engine",
        "generate",
        "--trades",
        trades,
        "--depth",
        depth,
        "--config",
        config,
        "--output",
        output,
    ],
    check=True,
)
```

---

# Important Rule

Do not run:

```bash
cargo run ...
```

for every optimization trial.

Instead build once:

```bash
cargo build --release
```

Then Python repeatedly executes:

```text
target/release/mlfindgen-engine
```

Process startup overhead should normally be tiny compared with processing millions of market events.

---

# Why Start With `subprocess`

## Simple

The Rust engine remains completely independent.

No:

```text
Python lifetimes
GIL handling
native object conversion
PyO3 wrappers
wheel complications
cross-language memory ownership
```

---

## Reproducible

An interesting Optuna trial can always be rerun manually:

```bash
mlfindgen-engine generate \
  --config experiments/trial-0187.toml \
  ...
```

---

## Failure Isolation

If one Rust run fails:

```text
Rust trial crashes
        ↓
Python sees non-zero exit code
        ↓
trial fails
        ↓
study continues
```

A native in-process crash is more dangerous.

---

## Easy Parallelism

Python can run several Rust processes:

```text
Optuna
├── trial 1 → Rust
├── trial 2 → Rust
├── trial 3 → Rust
└── trial 4 → Rust
```

The number of parallel processes should be configurable to avoid saturating:

```text
CPU
RAM
disk bandwidth
```

---

# Communication Contract

Do not make Python parse human-readable Rust logs.

The contract should be:

```text
exit code
+
manifest.json
+
Parquet files
```

Example run:

```text
runs/trial-0042/
├── bars.parquet
├── features.parquet
├── spatial.parquet
├── events.parquet
└── manifest.json
```

---

# `manifest.json`

Example:

```json
{
  "status": "completed",
  "engine_version": "0.1.0",
  "schema_version": 1,
  "config_hash": "abc123...",
  "input_hash": "def456...",
  "bars": 182734,
  "outputs": {
    "bars": "bars.parquet",
    "features": "features.parquet",
    "spatial": "spatial.parquet",
    "events": "events.parquet"
  }
}
```

Python should use this as the authoritative description of a completed run.

---

# Engine Compatibility

Useful CLI commands:

```bash
mlfindgen-engine --version
```

```bash
mlfindgen-engine schema-version
```

```bash
mlfindgen-engine validate \
  --config experiment.toml
```

This allows Python to check compatibility before starting large studies.

---

# Optuna Workflow

The optimization loop should approximately look like:

```python
def objective(trial):
    config = build_trial_config(trial)

    result = engine.generate(
        trades=TRADES,
        depth=DEPTH,
        config=config,
        output=f"runs/trial-{trial.number:06d}",
    )

    data = load_features(result.features_path)

    score = evaluate(data)

    return score
```

Responsibilities:

```text
Optuna
   ↓
select parameters

Python
   ↓
create configuration

Rust
   ↓
generate data

Parquet
   ↓
Python

Python
   ↓
evaluate objective

Optuna
   ↓
next trial
```

---

# Add Result Caching

Because experiments may accidentally repeat configurations, derive a deterministic cache key from:

```text
engine version
+
input hash
+
configuration hash
+
schema version
```

Example:

```text
cache/runs/f3c78112d57e.../
```

Before running Rust:

```text
Does completed run already exist?
        │
        ├── yes → reuse
        │
        └── no  → execute Rust
```

This can save substantial time during exploratory work.

---

# Optional Raw-Data Preparation Stage

Repeated optimization may otherwise repeatedly parse the same CSV and JSONL data.

Later, add:

```bash
mlfindgen-engine prepare \
  --trades data/trades/ \
  --depth data/depth/ \
  --output cache/btcusdt/
```

It can convert raw input into a canonical efficient representation:

```text
CSV / JSONL
      ↓
normalize once
      ↓
canonical Parquet / binary representation
```

Then experiments operate on:

```text
cache/btcusdt/
```

instead of reparsing raw text every time.

Workflow:

```text
RAW DATA
   │
   │ once
   ▼
PREPARED DATA
   │
   ├── trial 1
   ├── trial 2
   ├── trial 3
   ├── trial 4
   └── ...
```

Do not implement this until profiling shows raw parsing is expensive enough to matter.

---

# Future PyO3 Integration

Do not implement PyO3 immediately.

Add direct Python bindings only if profiling shows that subprocess execution becomes a real limitation.

Possible reasons:

```text
individual Rust runs become extremely short
tens of thousands of runs are required
loading the same dataset dominates runtime
datasets should remain resident in Rust memory
Python needs small results directly in memory
```

Then expose something like:

```python
from mlfindgen import _native

session = _native.DatasetSession(
    trades="cache/trades.parquet",
    depth="cache/depth.parquet",
)

result = session.generate(config)
```

Architecture:

```text
Python
   ↓
PyO3
   ↓
persistent Rust DatasetSession
   ├── trial 1
   ├── trial 2
   ├── trial 3
   └── trial 4
```

The important point is that PyO3 should reuse the same:

```text
mlfindgen-core
```

used by the CLI.

Do not create separate generation implementations.

---

# Future Internal Architecture

```text
                        mlfindgen-core
                             ▲
                             │
                ┌────────────┴─────────────┐
                │                          │
                │                          │
       mlfindgen-engine             mlfindgen-python
            CLI                     PyO3 bindings
                │                          │
                │                          │
             shell                      Python
```

Both interfaces call the same core engine.

---

# Why Keep One Repository

Rust and Python evolve together.

Changes to:

```text
feature definitions
configuration schemas
Parquet schemas
manifest schemas
optimization logic
```

are often related.

With one repository:

```text
mlfindgen v0.4.0
├── Rust engine v0.4.0
├── Python package v0.4.0
├── schema v0.4.0
├── research code
└── documentation
```

This avoids maintaining compatibility across two independent repositories.

---

# What Should Be Separate

Separate:

```text
Rust package structure
Python package structure
dependency management
tests
implementation code
```

Keep together:

```text
Git history
versioning
research
documentation
configs
schemas
release tags
```

---

# Final Architecture

```text
                    ONE GIT REPOSITORY

┌────────────────────────────────────────────────────┐
│                                                    │
│                  Python Package                    │
│                                                    │
│   optimization                                     │
│   analysis                                         │
│   visualization                                    │
│   research                                         │
│        │                                           │
│        │ config                                    │
│        ▼                                           │
│   EngineRunner                                     │
│        │                                           │
│        │ subprocess                                │
│        ▼                                           │
│   mlfindgen-engine                                 │
│        │                                           │
│        ▼                                           │
│   mlfindgen-core                                   │
│                                                    │
│   trades + depth                                   │
│        ↓                                           │
│   bars + features                                  │
│        ↓                                           │
│   Parquet + manifest                               │
│        │                                           │
│        └──────────────► Python                     │
│                                                    │
└────────────────────────────────────────────────────┘
```

---

# Recommended Decisions

| Question | Decision |
|---|---|
| Git repositories | **One** |
| Rust and Python packages | **Separate internally** |
| Rust core | Library crate |
| Rust entrypoint | Thin CLI |
| Initial Python → Rust interface | `subprocess` |
| Run `cargo` during optimization | **No** |
| Data exchange | Parquet |
| Run metadata | JSON manifest |
| Optimization | Python / Optuna |
| Result caching | Yes |
| Prepared-input cache | Later if profiling justifies it |
| PyO3 | Later if profiling justifies it |
| Shared versioning | Yes |

---

# Main Principle

```text
Keep the project together.
Keep the languages separated.
Keep the interface tiny.
```

Start with:

```text
Python
   ↓ subprocess
Rust
   ↓
Parquet
   ↓
Python
```

Only replace the subprocess boundary with PyO3 if actual profiling proves that keeping Rust state in-process would provide a meaningful advantage.