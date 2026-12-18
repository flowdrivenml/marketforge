# Verification on integrated main

Commands below are selected reproduction controls. Use the Forge test
environment with the locked Lab extras, a matching LLVM 21 tool, the
guarded testing database and the existing offline fixture cache. Run from
the repository root with no simultaneous builds or generated tests. The
coordinator used a single local file lock around the entire Cargo, linking
and generated-test lane. Do not initialize a production registry. Database
selections below use existing testing fixtures and transaction rollback.
A missing tool, fixture or selected test leaves its criterion unverified.

```bash
export CARGO_BUILD_JOBS=1 CARGO_NET_OFFLINE=true PYTHONPATH="$PWD"
export TERM=xterm-256color
```

## Source, execution and lifecycle

At `608f6760f1831440f8d33f05c5a4b149808f7f79` the executed source
selection passed 82 Rust and seven Python checks. Nine generated-only
Live tests were ignored. The source fixture directory was present locally.
The separate Rust selection passed Spectra 10+4, paper 11, order contract
146, authentication 82+7, execution Conformance 2+5, loopback bootstrap
17, default depth 3, independent walkthrough 1 and profile projection 1.
Rustfmt and the selected Clippy checks passed. Empty unit targets are
excluded from the counts. The Parquet-only graph still warns about unused
Engine functions. All commands exited zero.

```bash
cargo fmt -p marketforge-spectra -p marketforge-execution --check
cargo test --frozen -p marketforge-spectra --tests
cargo test --frozen -p marketforge-execution --test contract
cargo test --frozen -p marketforge-execution --features paper --test paper
cargo build --frozen -p marketforge-spectra -p marketforge-execution --features marketforge-execution/paper --bins
cargo test --frozen -p marketforge-auth --features orders,http,websocket --lib --test orders
cargo test --frozen -p marketforge-conformance --features http --test execution --test g08_admission
cargo clippy --frozen -p marketforge-execution -p marketforge-spectra --features marketforge-execution/paper --all-targets --no-deps -- -D warnings
export MARKETFORGE_B04_FIXTURES="$HOME/.local/share/marketforge/fixtures"
export MARKETFORGE_B04_DEPTH_RUN="$MARKETFORGE_B04_FIXTURES/b04-19d8a39d"
test -d "$MARKETFORGE_B04_DEPTH_RUN/0051"
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
cargo test --frozen -p marketforge-live --features trade-recovery,live-depth,admission,ordering,causal,observability --test connectivity --test numerical --test causal --test live_depth --test recovery --test ordering --test observations --test admission --test trade_recovery --test live_trades --test books --test integrity --test normalize -- --test-threads=1
cargo test --frozen -p marketforge-conformance --features books --test books
python -m pytest -c forge/pyproject.toml -q -rs workshop/conformance/test_evidence.py workshop/registry/test_registry.py::test_discovery_and_typed_validation
cargo fmt -p marketforge-collector --check
cargo test --frozen -p marketforge-collector --features loopback --lib -- bootstrap:: depth:: evidence::tests:: loopback::variable::tests::epochs:: loopback::variable::tests::sources:: --test-threads=1
cargo clippy --frozen -p marketforge-collector --features loopback --lib --tests --no-deps -- -D warnings
cargo test --frozen -p marketforge-collector --lib depth:: -- --test-threads=1
cargo check --frozen -p marketforge-collector --no-default-features
cargo fmt -p marketforge-collector -p marketforge-live --check
cargo test --frozen -p marketforge-collector --features loopback --test walkthrough
cargo clippy --frozen -p marketforge-live -p marketforge-collector --features marketforge-live/bootstrap-fixture --bins --lib --test walkthrough --no-deps -- -D warnings
cargo build --frozen -p marketforge-live -p marketforge-collector --features marketforge-live/bootstrap-fixture --bins
```

Run the [handover example](../../../docs/content/workflows/offline-live.md)
in a fresh directory. Both process invocations produced the same IDs,
bars and book fingerprint after excluding the timing object. Missing
input, repeated publication and damaged depth data all failed as required.

The [trade reporter](../../../engine/src/live/README.md#selecting-diagnostics)
selection at `6bfa8828` passed one sink failure check, 33 observed and
29 ordinary trade cases, two disabled diagnostics checks and four policy
cases. Each trade run excluded nine generated-only tests. The declarations
selection at `17a21135` passed six financial cases and five consumers.
Normal dependency inspection excluded both dev-only components. Exit 0.

```bash
unset CARGO_PROFILE_DEV_DEBUG CARGO_PROFILE_TEST_DEBUG
cargo fmt -p marketforge-live --check
cargo test --frozen -p marketforge-live --features observability --bin marketforge-live --test live_trades --test trade_diagnostics -- --test-threads=1
cargo clippy --frozen -p marketforge-live --features observability --bin marketforge-live --test live_trades --no-deps -- -D warnings
cargo test --frozen -p marketforge-live --features live-trades --test live_trades --test trade_diagnostics -- --test-threads=1
cargo test --frozen -p marketforge-observability --features distribution --test policies
cargo fmt -p marketforge-declarations --check
cargo test --frozen -p marketforge-declarations --all-features --example registry -- --test-threads=1
cargo test --frozen -p marketforge-declarations --all-features --test consumer
cargo check --frozen -p marketforge-declarations --no-default-features
cargo clippy --frozen -p marketforge-declarations --all-features --example registry --no-deps -- -D warnings
if cargo tree --frozen -p marketforge-declarations --all-features --edges normal,build | grep -E 'marketforge-(spectra|execution) '; then exit 1; fi
```

## Compiler and evidence controls

At `5afa7d596775462345e92ca74acb66e1de69fc80` both selections
exited zero with 26 and 34 passes. They exercised actual synthetic LLVM
profile generation, merging and consumption, cache invalidation,
holdouts, interrupted builds, paper generation, mixed OKX allocation and
inert packaging. Use the [Builder instructions](../../../workshop/builder/README.md#check-llvm-profile-generation-and-use-locally).
No timed experiment ran.

```bash
python -m pytest -c forge/pyproject.toml -q \
 workshop/benchmarking/composition/test_compiler_study.py \
 workshop/builder/test_pgo.py \
 workshop/builder/test_profiles.py::test_profile_inputs \
 workshop/builder/test_artifact.py::test_compilation_and_commit_interruptions \
 workshop/builder/test_artifact.py::test_cancel_and_interrupted_assessment \
 workshop/builder/test_build_boundary.py \
 workshop/builder/test_cpu.py::test_compiler_requirements \
 workshop/builder/test_cpu.py::test_processor_evidence \
 workshop/builder/test_cpu.py::test_reject_conflicting_recipes \
 workshop/builder/test_cpu.py::test_unavailable_tool
python -m pytest -c forge/pyproject.toml -q workshop/builder/test_paper.py \
  workshop/builder/test_artifact.py::test_staging_owns_lock_until_worker_exit \
  workshop/builder/test_mixed_okx.py forge/tests/unit/lab/test_live_studies.py \
  workshop/benchmarking/composition/test_optimization.py workshop/conformance/test_processes.py \
  workshop/conformance/test_sources.py
```

Separate fresh-build controls used `invocations.build` and
`invocations.verify` with a temporary source and empty target for
each profile. The Bybit prefix used `compiler_study.projection` (99
commands per arm at `775be28f`). The fixed shared trio used
`compile.prepare` on `trio("sbe", True)` (93 per arm at
`5afa7d59`). Both portable trio executions on `replay(51, 51000)`
returned the exact output digest
`81293ad204a94700de7479c39e081b8ad8c3c3d9dfb28b381dee7091d888e036`.
Both controls exited zero. No elapsed time or speed comparison is inferred.

### Plan exports and refusals

`6bfa8828fbe890becff98d96dbb40615aa96f125` · Exit 0. Seven passed.

```bash
python -m pytest -c forge/pyproject.toml -q workshop/builder/test_snapshot_inspection.py \
  workshop/builder/test_compatibility.py::test_proof_refusal_roundtrip \
  workshop/builder/test_plan.py::test_reordered_discovery_and_fresh_import \
  workshop/builder/test_plan.py::test_nested_edits_cannot_reuse_plan_identity_or_evidence
```

### Supervision and selection

`0e753027cb3e1869d6235c253b4a94e4e76b5e6a` · Exit 0. 94 passed. Timing rows are synthetic. The runtime control and Runner guides also executed separately on loopback and local files.

```bash
python -m pytest -c forge/pyproject.toml -q workshop/conformance/test_processes.py \
  workshop/benchmarking/composition/test_optimization.py workshop/conformance/test_sources.py \
  workshop/benchmarking/composition/test_runtime_control.py workshop/benchmarking/test_matched.py \
  workshop/builder/test_analytics_choice.py
```

### Financial Registry and Conformance

`508a518b846df6ef11529abb35a754b3ca6a727f` · Exit 0. 13 passed, including rollback-only history and shared source invalidation.

```bash
python -m pytest -c forge/pyproject.toml -q -rs workshop/registry/test_financial.py \
  workshop/registry/test_registry.py::test_discovery_and_typed_validation \
  workshop/builder/test_plan.py::test_trade_inventory_for_registry_fixture \
  workshop/benchmarking/test_books.py workshop/conformance/test_catalog.py
```

## Forge workflows

### Historical recovery, admission and CLI preflight

`5afa7d596775462345e92ca74acb66e1de69fc80` · Exit 0. 230 passed.

```bash
python -m pytest -c forge/pyproject.toml -q -rs forge/tests/integration/cli/test_database.py \
  forge/tests/integration/cli/test_doctor.py forge/tests/unit/historical/test_pipeline.py \
  forge/tests/unit/historical/imports forge/tests/integration/cli/test_source_sample.py \
  forge/tests/integration/cli/test_profiles.py forge/tests/unit/historical/engine \
  forge/tests/unit/historical/archives/test_files.py \
  forge/tests/unit/historical/conversion/test_conversion.py::test_managed_convert_target_is_explicit
```

### Workspace navigation and inspection

`01b71d2a9e64ce7809173846e23dc3b83295d88a` · Exit 0. 370 passed after resolving rendering races. Subsequent observer coverage is listed separately.

```bash
python -m pytest -c forge/pyproject.toml -q -rs forge/tests/unit/tui \
  forge/tests/unit/test_workshop_history.py forge/tests/integration/test_workshop_history.py \
  forge/tests/integration/cli/test_help.py
```

### Research, deployment, services and failure recovery

`5afa7d596775462345e92ca74acb66e1de69fc80` · Exit 0. 451 passed. The two-kernel test uses a substituted publication lookup.

```bash
python -m pytest -c forge/pyproject.toml -q -rs forge/tests/unit/tui/test_emergency_stop.py \
  forge/tests/unit/tui/test_lab.py forge/tests/unit/tui/test_lab_history.py \
  forge/tests/unit/tui/test_lab_integration.py forge/tests/unit/tui/test_lab_snapshots.py \
  forge/tests/unit/tui/test_releases.py forge/tests/unit/tui/test_research.py \
  forge/tests/unit/tui/test_research_workflow.py forge/tests/unit/tui/test_run_diagnostics.py \
  forge/tests/unit/tui/test_run_errors_navigation.py forge/tests/unit/tui/test_run_sources.py \
  forge/tests/unit/tui/test_workspace.py forge/tests/integration/cli/test_research.py \
  forge/tests/integration/cli/test_research_history.py \
  forge/tests/integration/cli/test_research_kernel.py forge/tests/integration/cli/test_template.py \
  forge/tests/integration/cli/test_project_templates.py forge/tests/integration/cli/test_replay.py \
  forge/tests/integration/cli/test_help.py forge/tests/integration/cli/test_spectra_wire.py \
  forge/tests/integration/cli/test_handoff_kernel.py forge/tests/integration/cli/test_rehearsal.py \
  forge/tests/integration/test_local_runner.py forge/tests/integration/test_workshop_history.py \
  forge/tests/integration/test_research_registry.py forge/tests/unit/lab \
  forge/tests/unit/shared/test_console.py forge/tests/unit/test_host.py \
  forge/tests/unit/test_linux_deployment.py forge/tests/unit/test_generated_release.py \
  forge/tests/unit/test_activation.py forge/tests/unit/test_deployment.py \
  forge/tests/unit/test_workshop_history.py forge/tests/unit/historical/engine/test_process.py \
  forge/tests/unit/historical/archives/test_files.py \
  forge/tests/unit/historical/engine/test_managed.py
```

### Pinned study and crash recovery

`1d5b7189d3d28aef98ca89f8f0027564016e6311` · Exit 0. 37 passed, including a real unclean SQLite exit.

```bash
python -m pytest -c forge/pyproject.toml -q -rs forge/tests/unit/lab/test_studies.py \
  forge/tests/integration/cli/test_research_history.py forge/tests/unit/tui/test_lab_history.py \
  forge/tests/unit/tui/test_run_sources.py forge/tests/integration/cli/test_handoff_kernel.py \
  forge/tests/integration/test_research_registry.py
```

### Managed builds and Rust reports

A clean detached checkout of `0e8e69baa5794685266ef9e69d64ac0fe47dbe3e`
built both optional managed targets with an explicit compiler and host
target. The [documented examples](../../../docs/content/research/replay.md)
returned volume 5, delta 1, notional 52, and a paper fill of 10 with
spent 997, fee units 9970 and zero reserved. Exit 0. Use a disposable
checkout to avoid replacing any existing installation.

```bash
python -m forge.cli.main --json engine build spectra --offline --jobs 1
python -m forge.cli.main --json engine build paper --offline --jobs 1
```

For the report consumer, build the local producers before running pytest.
The offline producer build at `e78150a1` exited zero. Only files in an
explicitly selected local directory are used.

```bash
CARGO_PROFILE_DEV_DEBUG=0 cargo build --frozen -p marketforge-live -p marketforge-collector --features marketforge-live/bootstrap-fixture,marketforge-live/observability --bins
export MF_OBSERVATION_BIN="$PWD/target/debug"
```

### Report inspection and SQL handoff

`508a518b846df6ef11529abb35a754b3ca6a727f` · Exit 0. 112 passed. Live ready and shutdown states came from an actual child against a loopback peer. Registered interval selection used actual SQL on a borrowed rollback connection.

```bash
python -m pytest -c forge/pyproject.toml -q -rs forge/tests/unit/test_observation.py \
  forge/tests/unit/orchestration/test_run_diagnostics.py forge/tests/integration/cli/test_observe.py \
  forge/tests/integration/cli/test_help.py forge/tests/integration/datasets/test_research_handoff.py \
  forge/tests/unit/tui/test_observation.py forge/tests/unit/tui/test_run_sources.py \
  forge/tests/unit/tui/test_overview.py forge/tests/unit/tui/test_run_errors_navigation.py \
  forge/tests/unit/tui/test_execution_monitor.py forge/tests/unit/tui/test_emergency_stop.py
```

## Static checks and documentation

Ruff lint and format check and Pyright using the locked environment
passed on all 123 changed Python files. The strict documentation build
and local link validation passed on 164 HTML pages. Exit 0. Recheck
with the Forge and docs environments selected for this checkout.
Set `FORGE_VENV_PARENT` to the parent of the locked Forge `.venv`.

```bash
mapfile -t files < <(git diff --name-only --diff-filter=AM 421504ae..508a518b -- '*.py')
ruff check --config forge/pyproject.toml "${files[@]}"
ruff format --check --config forge/pyproject.toml "${files[@]}"
pyright -p forge/pyproject.toml --venvpath "$FORGE_VENV_PARENT" "${files[@]}"
(cd docs && .venv/bin/zensical build --clean --strict)
python3 docs/check_links.py
git diff --check 421504ae..HEAD
```

Selections overlap. Do not sum counts. No production connections, VM
operations, benchmark campaigns, representative training or publication
are part of these controls.
