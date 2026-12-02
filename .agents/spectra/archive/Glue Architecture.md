
`mlfindgen` is one application made from Python, Rust, and Jupyter.

```text
Python
  ↓
prepares data, chooses configs, runs experiments, controls Optuna
  ↓
Rust
  ↓
does heavy deterministic work: bars, features, large data processing
  ↓
Parquet
  ↓
Python / Jupyter
  ↓
validation, plots, research, optimization
```

Main rule:

> Python decides what to run. Rust does the expensive computation. Parquet connects the two. Jupyter is used for research and analysis.

The parts should stay loosely coupled.

Python should usually call compiled Rust executables rather than tightly binding Python and Rust together.

Typical commands may later look like:

```bash
mlfindgen prepare
mlfindgen bars
mlfindgen features
mlfindgen run
mlfindgen validate
mlfindgen optimize
```

Reusable Python logic should live in the Python package, not only inside notebooks.

Notebooks should mainly:

- load results;
- call reusable Python functions;
- visualize;
- compare parameters;
- run research and Optuna experiments.