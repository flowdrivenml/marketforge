# Roadmap execution record

Baseline `421504ae` on local main. Read the [coverage, dependency and owner matrix](README.md) together with this journal. These are checkpoints in an ongoing implementation. They do not award scores or certify production readiness. Skills in use are tasks (execution, architecture, review and artifacts), git (local), testing (standard lightweight), documentation (authoring and site validation) and rust-performance (compiler and generated code). See the matrix for design paths and section numbers.

## Integrated checkpoints

| Owner and requirements | Implementation and evidence | Remaining boundary |
|---|---|---|
| Compiler H06–07 | `e8203183` adds optional instrumented build, synthetic replay, LLVM merge, profile-use recompilation and behavioral comparison, plus controlled compiler study machinery. 13 selected pytest controls at `3ecd5fa9` including an actual LLVM 21 flow. | Independent review identified overlapping synthetic runs and insufficient effective flag evidence. Recheck after correction. No performance inference, representative training or promotion. |
| Execution G and RB | `d342d7a9`, `1252b525`, `62786521` introduce local spot decisions with reservation, fills and fees. OKX 51412 cannot confirm a placement or amendment. Named paper input and output failures are enforced. | Single-goal policies with a local simulator. No venue acceptance or production strategy. |
| E04–05, F01–07 | `aa9a4f22`, `b37ac3c6` add bounded trade overlap and depth reconciliation with a second process reading published data. Competing inventory locks fail startup without changing existing acquisition behavior. | Bounded local examples and proofs only. Wider lifecycle coverage remains under review. |
| Historical and Spectra | `366838c9`, `422972a4` implement checked integer bars, geometry and causal feature functions. `0972e49f` fixes repeated merge recovery and missing published intent. `1741683e` adds bounded TAR.GZ selection and exact JSON evidence. Worker verified 118 Python cases. | Adaptive research proposals remain distinct from implemented analytics. |
| Lab W01, R01–05, O01 and T04 | Through `f52e8775` and shell `1222956e`. Project bundles, snapshots, explicit registry linkage, native optional local Optuna, walk-forward folds and inspection. The stale handle regression reproduced a trial written to a different study when a file descriptor was reused. The connection factory now fences retired sessions. | Registry migration 0028 tested inside rollback only. No schema deployment. |
| Deployment L and T07 | Through `0110e1b0` and `1222956e`. Linux preflight, local release rehearsal, activation failures and rollback, release and Runs views. Generated-service staging under review. | Injected adapter tests and a real local notify child. No real SSH connection, service activation on another machine or VM test. |
| T05 and optimization | `92e0182b` adds read-only Workshop evidence services and UI. Shell routing and O03–09 controls in progress. | Do not treat retained history as current Conformance, deployment authority or a new measurement. |

## Main verification journal

Python uses the locked Forge environment with the optional Lab dependencies and `python -m pytest -c forge/pyproject.toml -q`. Test counts below include repeats across selections. Database tests use the guarded testing fixture and forced rollback only. All Rust commands run sequentially under the shared lock with offline Cargo and one job. No network peers beyond loopback.

- Deployment selection 110 passed. Combined service and CLI checks initially failed when Rich reused a prior 256-color rendering in a true-color console. Color-system-specific style metadata separated the render caches. Combined rerun 220 passed and reversed order 7 passed. No change to expected colors.
- T07 and build views 16 passed. T04 Lab history, snapshots, notebook kernel, study ownership, research registry and Releases 32 passed including both compact and wide layouts. Strict docs and links passed on 160 pages. Local JupyterLab separately returned its normal login redirect on loopback and exited cleanly.
- Rust integration exercised Spectra 10 financial and 3 process tests, execution contract 146, paper 11, auth 82 library and 7 orders, Conformance 2 and 5. Rustfmt, bin builds and scoped Clippy with warnings denied passed.
- At `cf646084` the independent collector and Live fixture processes replayed eight ordered IDs twice and depth sequence 4. Missing and damaged inputs failed. Cargo walkthrough 1, focused loopback 14, depth default 2 and Builder profile projection 1 passed. Default and ordinary live features built or checked independently. The Parquet-only dependency graph still reports an existing unused Engine method.

## Resume

1. Inspect `git status -sb`, `git worktree list`, `git branch -vv --list 'roadmap37/*'` and `git log --oneline 421504ae..main`. Do not stage the pre-existing agent configuration, task skill edits or draft research files.
2. Finish T05 shell routing, rehearsal packaging, study CLI and the managed Rust workload bridge. Recheck guarded database consumers, exact financial units, cancellation and ownership in the combined workspace. Review all independent findings and integrate dependency-ready corrections.
3. Re-run affected Rust features, compiler/profile controls on the final source projection, selected offline operations, static checks and strict site validation. Apply the matrix gates and record unresolved scope honestly. Preserve the explicit market, infrastructure, measurement and Builder review deferrals. Do not push.
