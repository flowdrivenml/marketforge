# Builder audit and implementation result

## Identity and method

* Original baseline `7ab430c313d24237e3ac368b61b9dda01b7bf87a`.
* First review checkpoint `6c4a56ce46a35d3900c1a62e4a883e2e5bd82d67`.
* Integrated implementation and documentation `7ddc3d529ce5e958eb65800141f7dde3c3e3e661` on local `main`. See the tested revisions below. Evidence-only commits follow the implementation.
* Six parallel implementation lanes, a follow-up source identity correction, separate read-only reviews and a final independent subsystem audit. All seven temporary worktrees and branches were removed after confirming clean state and integration. [Assignment and decisions](README.md) · [Findings and resolutions](REVIEW.md) · [Roadmap](../ROADMAP.md#stage-h--advanced-builder-and-optimization). No push or documentation deployment.

The [original C05 plan](../08-builder-market-state-and-observability/01-builder-plan.md), [C06 executable](../09-generation-analytics-and-execution/01-static-generation.md) and [D13 market state](../10-market-state-topologies-and-orders/01-market-state.md) require a fixed, typed composition with direct Rust execution. The [Builder design](../../design/workshop/builder/DESIGN.md) separates construction from component contracts, evidence, optional optimization and Runner deployment. The audit followed those requirements through native exports, Python plans, emitted sources, manifests, executables and retained assessments. Later assignments supply cases for reproduction. Their scores were not used as proof.

## What changed

| Boundary | Observed gap and correction |
|---|---|
| Discovery and constraints | A changed capability could admit 4,194,305 bytes on a 4,194,304-byte transport. Reconcile transport defaults, capacities and probe declarations. Recheck source inputs after suspended evidence reads. Reject crossed provenance and inconsistent repeated findings. Preserve declaration order in refusal diagnostics across canonical JSON. The compatibility table and execution summary are derived views. |
| Selection and topology | Evaluate only permitted alternatives with existing evidence. Report every request and aggregate writer budget violation even for an unsupported placement. Bind E08 modes, paired plans, burst stamps, timing, memory accounting and complete retained campaign contents. Exercise evidence drift and cancellation without timing a new workload. |
| Allocation and dispatch | The approved explicit OKX pair assigns public grouped trades and business individual trades in either order. The prepared endpoints exclude sharing before preferences. A request excluding dedicated owners gets a refusal. Retain logical positions, per-owner scales and meanings, separate limits, acknowledgment clocks and sibling retirement. Omitted fields preserve the common-feed shape. |
| Static composition and execution | Check literal nonzero loopback overrides before startup. Preserve the existing single-connection catalog mode without using it. Recheck Live trade generation immediately before dispatch. Drain the native comparison child concurrently. A failed inline terminal write now fails the process, including when a native drop callback cannot return failure. Verify ordered bid/ask amounts, exact refusal causes, generation fences and terminal invalidation. |
| Build and cache | Reconcile the complete generated workspace, lock, graph, compiler and effective inputs. Reject aliases, nonregular files, altered recipes and damaged committed contents. Normalize root paths. Drain ownership through cancellation and terminate tool groups on deadlines. Explicit cleanup removes only validated reproducible Cargo intermediates. Recheck both profile verdicts after the final awaited operation. |
| Conformance and history | Serialize overlapping fills within a session. Pin loaded Python verification code, native driver and effective invocations. Isolate catalog scope metadata and fixed obligations across sessions. Bind new delivery IDs to batch and position while reading legacy random IDs. The OKX comparison adds four exact layouts with 17 distinct scripts. A supplied receipt can explain a matching observation, never fill a fresh session. |
| Inspection | Forge now displays native v2 allowances and the ordered mixed channel assignments. It rejects contradictory session or channel records and continues to display older summaries. |

### Original requirements and remaining limits

The [supported-family map](../35-builder-family-and-instance/01-family-coverage.md#supported-constructors-and-evidence) still identifies the applicable §4.10 boundaries. The mixed OKX pair adds one endpoint constraint to the dedicated trade path. Provider and unit intersections, ownership, activity feedback, ordering, initialization, bounded communication, aggregate resource use and combined build inputs are exercised by the controls below. Deployment host placement remains Runner's responsibility. The newly reproduced capacity discrepancy is closed. No general-purpose runtime graph, inferred venue eligibility or undocumented feed substitution was introduced.

| Milestone | Credit | Evidence and limit |
|---|---:|---|
| C05, C06, D13 | 1 each | Typed resolution, standalone compiled trade instances and concrete market-state generation exercised through local executables. |
| H01 | 1 | Supported families and applicable global constraints checked on cold, imported and warm paths, including missing proof, contradictions and adverse evidence. |
| H02 | 0.75 | Existing finite choices and the two-rate E08 policy are available. A second applicable measured ordinary implementation or parameter choice is absent. |
| H03 | 1 | The approved native OKX distinction changes the allowed generated layout. Existing Bitget shared, dedicated and hybrid partitions exercise separate binary, JSON and owner mappings. |
| H04 | 0.75 | Structural placement and budgets work. A demonstrated computational bottleneck and matched alternative placement are still required. |
| H05 | 1 | [P1](../34-builder-milestone-closure/APPROVALS.md) governs inspection and local reuse across exact suites. No cross-session suppression. |
| H06, H07 | 0.75, 0 | Profile correctness and CPU controls do not establish speed. P3 and PGO are deferred. Training and independent holdout evidence are absent. |
| H08 | 0.75 | Generated trades, one-generation REST recovery and P2 ordinary/RPI WebSocket reconnect have bounded offline evidence. The user left wider complete-instance acceptance open. |

The [quarter-point rubric](../32-builder-constraints-and-lifecycle/README.md#builder-estimate-and-remaining-milestones) gives **9/11 (81.8%)** for Builder and **6/8 (75%)** for Stage H. M04 is met and M10 remains open. These are milestone credits. They measure neither test coverage nor readiness for market traffic.

The local E08 campaign `eed02631-8be6-4115-ab23-5dad92ab3ebd` has revision `d376f1c4bf3f3559bf93cf124bd320534150c9c7` and manifest SHA-256 `ce2cf18e09d0dda693bc43850c60b27f591d6da5667f323e722ae527239a474a`. Its 14 preflight records and 96 raw trials passed read-only digest, format, control and timing-structure checks. Its revision predates this implementation. Handwritten controls, different wire encodings and isolated component results cannot supply the missing choice. No campaign, training, real venue, external test, deployment or retention purge was run.

Broader lifecycle coverage requires a defined instance and success criteria. Any reconnect across REST acquisitions needs explicit budget lifetime, stale-response fencing, retirement and versioned readback. Removing published artifacts requires authoritative references for active deployments and retained experiments. The current store preserves these artifacts. Compilation trusts local installed tools, libraries and dependency caches. Host-independent byte reproduction is unproven.

## Verification

The commands below ran on Linux, from the repository root, with the Forge environment, the workspace on `PYTHONPATH`, Cargo offline, one Cargo job and a single serialized generation, build and link lane. Guarded PostgreSQL checks used the existing test schema and rollback. Every passing command below returned zero. The 21 pytest invocations recorded 669 passes including repeats. Direct Rust runs recorded 33 passes. Counts overlap. The initial failed admission invocation is described in the [review](REVIEW.md).

| Control | Main at launch | Observed selection |
|---|---|---|
| stable-admission | 714bcf84 | 161 passed, 2 deselected |
| selection | a81725d4 | 89 passed, 4 deselected |
| mixed | 278e5147 | 48 passed, 6 deselected |
| okx-final | d141e7c0 | 9 passed |
| dedicated-final | 7ddc3d52 | 2 passed |
| depth | b4266532 | 47 passed |
| placement | 7ddc3d52 | 17 passed |
| reconnect | 7ddc3d52 | 9 passed |
| choice | 7ddc3d52 | 17 passed, 3 deselected |
| boundary | 7ddc3d52 | 12 passed, 2 deselected |
| cache | 7ddc3d52 | 11 passed, 18 deselected |
| construction | 7ddc3d52 | 11 passed |
| releases | 7ddc3d52 | 5 passed |
| portable | 7ddc3d52 | 7 passed |
| cpu-local | 7ddc3d52 | 1 passed |
| conformance | 98fd786f | 40 passed, 2 deselected |
| recovery-final | 7ddc3d52 | 39 passed, 1 deselected |
| pair-final | 7ddc3d52 | 12 passed |
| db-final | 7ddc3d52 | 3 passed |
| db-history | 7ddc3d52 | 1 passed |
| rust-live | 7ddc3d52 | 31 passed, 9 ignored |
| rust-depth | 7ddc3d52 | 1 passed, 0 ignored |
| rust-protocol | 7ddc3d52 | 1 passed, 0 ignored |
| rust-check | 7ddc3d52 | passed |
| rust-clippy | 7ddc3d52 | passed |
| Lightweight repeat | 7ddc3d52 | 128 passed |

The stable Rust admission rerun started at `714bcf84`. The E08 file-reading change landed during that run. The later construction and final database controls repeated affected paths. The original mixed decision tests included then-uncommitted changes recorded in `87a0a3fd`. The final OKX and lightweight controls repeated those tests after commitment. Full tested revision IDs and executable selectors follow.

<details>
<summary>Reproduction commands and tested revisions</summary>

```bash
# stable-admission 714bcf84f4229467dc7465eececa76eddd1214d7
python -m pytest -c forge/pyproject.toml -q -m 'not database' workshop/builder/test_admission_provenance.py workshop/builder/test_proof.py workshop/builder/test_compatibility.py workshop/builder/test_trade_bindings.py workshop/builder/test_plan.py workshop/builder/test_depth_transport.py workshop/builder/test_linked_consumers.py workshop/builder/test_family_admission.py workshop/builder/test_allocation.py workshop/builder/test_depth_resolution.py workshop/builder/test_mixed_admission.py workshop/conformance/test_catalog.py workshop/conformance/test_processes.py
# selection a81725d49e1fa10e295acbe039c99175d73ccb9b
python -m pytest -c forge/pyproject.toml -q -m 'not database' workshop/benchmarking/test_matched.py workshop/builder/test_analytics_choice.py workshop/builder/test_joint.py
# mixed 278e5147080152afc9c8cf4ca7e813d1845e5449
python -m pytest -c forge/pyproject.toml -q -m 'not database' workshop/builder/test_mixed_okx.py workshop/builder/test_trade_relations.py workshop/builder/test_trade_choice.py workshop/builder/test_request_bytes.py workshop/builder/test_okx_pair.py -k 'not test_trio_release and not test_selected_release'
# okx-final d141e7c0e847e18a8cdb428f7570e371b14ba5d6
python -m pytest -c forge/pyproject.toml -q -m 'not database' workshop/builder/test_okx_pair_verification.py workshop/builder/test_mixed_okx.py workshop/builder/test_okx_pair.py::test_releases workshop/builder/test_shared_trio_verification.py::test_shared_driver_protocol
# dedicated-final 7ddc3d529ce5e958eb65800141f7dde3c3e3e661
python -m pytest -c forge/pyproject.toml -q -m 'not database' 'workshop/builder/test_trade_choice.py::test_trio_release[False-json]' 'workshop/builder/test_trio_verification.py::test_exact_trio[False-json]'
# depth b42665326450331a45a2ada24fa7646bd15aa4d6
python -m pytest -c forge/pyproject.toml -q -m 'not database' workshop/builder/test_revocation.py workshop/builder/test_depth.py workshop/builder/test_depth_terminal.py workshop/builder/test_depth_pair.py
# placement 7ddc3d529ce5e958eb65800141f7dde3c3e3e661
python -m pytest -c forge/pyproject.toml -q -m 'not database' workshop/builder/test_placement.py
# reconnect 7ddc3d529ce5e958eb65800141f7dde3c3e3e661
python -m pytest -c forge/pyproject.toml -q -m 'not database' workshop/builder/test_queued_recovery.py workshop/builder/test_native_reconnect.py workshop/builder/test_reconnect_verification.py workshop/builder/test_bybit_reset.py::test_recovery_handoff workshop/builder/test_bybit_reset.py::test_bybit_selection 'workshop/builder/test_recovery_writer.py::test_recovery_writer[1]'
# choice 7ddc3d529ce5e958eb65800141f7dde3c3e3e661
python -m pytest -c forge/pyproject.toml -q -m 'not database' workshop/builder/test_choice.py workshop/builder/test_pair_choice.py -k 'not test_construct and not test_ordered_choice'
# boundary 7ddc3d529ce5e958eb65800141f7dde3c3e3e661
python -m pytest -c forge/pyproject.toml -q -m 'not database' workshop/builder/test_build_boundary.py workshop/builder/test_cpu.py -k 'not test_local_release'
# cache 7ddc3d529ce5e958eb65800141f7dde3c3e3e661
python -m pytest -c forge/pyproject.toml -q -m 'not database' workshop/builder/test_artifact.py -k 'not test_release and not test_dedicated_release and not test_hybrid_release'
# construction 7ddc3d529ce5e958eb65800141f7dde3c3e3e661
python -m pytest -c forge/pyproject.toml -q -m 'not database' workshop/builder/test_depth_construction.py workshop/builder/test_shared_trio_verification.py::test_shared_boundaries workshop/builder/test_recovery_verification.py::test_optimized_python workshop/builder/test_recovery_verification.py::test_recovery_selection workshop/builder/test_mixed_admission.py workshop/builder/test_trade_bindings.py::test_exact_singleton
# releases 7ddc3d529ce5e958eb65800141f7dde3c3e3e661
python -m pytest -c forge/pyproject.toml -q -m 'not database' 'workshop/builder/test_artifact.py::test_release[False-1-json]' 'workshop/builder/test_artifact.py::test_release[True-2-sbe]' 'workshop/builder/test_artifact.py::test_dedicated_release[json-True-True]' 'workshop/builder/test_artifact.py::test_hybrid_release[sbe-True-1]' workshop/builder/test_session_timing.py
# portable 7ddc3d529ce5e958eb65800141f7dde3c3e3e661
python -m pytest -c forge/pyproject.toml -q -m 'not database' workshop/builder/test_profile_comparison.py workshop/builder/test_profiles.py::test_profile_inputs workshop/builder/test_profiles.py::test_profile_publication workshop/builder/test_profiles.py::test_e08_construction
# cpu-local 7ddc3d529ce5e958eb65800141f7dde3c3e3e661
python -m pytest -c forge/pyproject.toml -q -m 'not database' 'workshop/builder/test_cpu.py::test_local_release[False]'
# conformance 98fd786f55e9227cbb886df1f6fec37fa3fc71c8
python -m pytest -c forge/pyproject.toml -q -m 'not database' workshop/conformance/test_history.py workshop/conformance/test_retirement.py workshop/builder/test_completion.py workshop/builder/test_composition_history.py workshop/builder/test_hybrid_verification.py workshop/builder/test_shared_trio_history.py
# recovery-final 7ddc3d529ce5e958eb65800141f7dde3c3e3e661
python -m pytest -c forge/pyproject.toml -q -m 'not database' workshop/builder/test_bybit_reset.py::test_reset_evidence workshop/builder/test_recovery_verification.py::test_recovery_evidence workshop/builder/test_completion.py workshop/conformance/test_sources.py workshop/conformance/test_history.py workshop/conformance/test_retirement.py workshop/builder/test_hybrid_verification.py::test_exact_hybrid workshop/builder/test_shared_trio_history.py::test_exact_history
# pair-final 7ddc3d529ce5e958eb65800141f7dde3c3e3e661
python -m pytest -c forge/pyproject.toml -q -m 'not database' workshop/builder/test_depth_pair.py::test_depth_failure workshop/builder/test_depth_pair.py::test_ordered_publication workshop/builder/test_verification.py::test_exact_profiles workshop/builder/test_verification.py::test_optimized_python_refuses workshop/builder/test_verification.py::test_unsupported_and_stale
# db-final 7ddc3d529ce5e958eb65800141f7dde3c3e3e661
python -m pytest -c forge/pyproject.toml -q -m database workshop/builder/test_plan.py::test_registry_required_cases_and_vetoes workshop/conformance/test_history.py::test_guarded_archive_rollback
# db-history 7ddc3d529ce5e958eb65800141f7dde3c3e3e661
python -m pytest -c forge/pyproject.toml -q -m database workshop/builder/test_shared_trio_history.py::test_guarded_history_inspection
# rust-live 7ddc3d529ce5e958eb65800141f7dde3c3e3e661
cargo test --frozen -p marketforge-live --features live-trades --test live_trades --test trade_diagnostics --test trade_consumers
# rust-depth 7ddc3d529ce5e958eb65800141f7dde3c3e3e661
cargo test --frozen -p marketforge-live --features live-depth --test live_depth independent_rpi_authority_and_ordinary_resubscription -- --exact
# rust-protocol 7ddc3d529ce5e958eb65800141f7dde3c3e3e661
cargo test --frozen -p marketforge-subscription --test protocol local_and_native_limits_and_incompatible_selections -- --exact
# rust-check 7ddc3d529ce5e958eb65800141f7dde3c3e3e661
cargo check --frozen -p marketforge-live --features live-trades,live-depth --test live_trades --test live_depth
# rust-clippy 7ddc3d529ce5e958eb65800141f7dde3c3e3e661
cargo clippy --frozen -p marketforge-live --features live-trades,live-depth --test live_trades --test live_depth --no-deps -- -D warnings
# Lightweight repeat 7ddc3d529ce5e958eb65800141f7dde3c3e3e661
python -m pytest -c forge/pyproject.toml -q forge/tests/unit/tui/test_build_{inventory,views}.py workshop/conformance/test_{sources,catalog,processes}.py workshop/benchmarking/test_matched.py
mapfile -t pyfiles < <(git diff --name-only 7ab430c3 7ddc3d529ce5e958eb65800141f7dde3c3e3e661 -- '*.py')
mapfile -t rsfiles < <(git diff --name-only 7ab430c3 7ddc3d529ce5e958eb65800141f7dde3c3e3e661 -- '*.rs')
ruff check --config forge/pyproject.toml "${pyfiles[@]}"
ruff format --check --config forge/pyproject.toml "${pyfiles[@]}"
pyright -p forge/pyproject.toml --pythonpath /tmp/mf31-env/bin/python "${pyfiles[@]}"
rustfmt --edition 2024 --check "${rsfiles[@]}"
git diff --check 7ab430c3 7ddc3d529ce5e958eb65800141f7dde3c3e3e661
(cd docs && .venv/bin/zensical build --clean --strict)
python3 docs/check_links.py
```

</details>

The Rust harness leaves externally supplied generated comparisons ignored on ordinary invocation. The generated release controls explicitly invoked all nine named comparisons with their fixture arguments and checked completion. A missing comparison cannot satisfy a case. No full workspace or external-market suite was run. Synthetic campaign data exercised parsing, policy, cancellation and transactional refusal only. The profile comparisons are correctness controls without performance measurements.

Ruff lint and format, strict Pyright, Rustfmt, scoped Cargo check and Clippy with warnings denied, and Git whitespace checks passed. The strict Zensical build and local link checker passed across 159 HTML pages. The task and design links were checked separately.

### Retained evidence

At inventory inspection, 214 trade and 299 depth receipts passed Forge detail, plan identity, rejection and compatibility checks. All 123 distinct referenced artifact directories passed manifest, source tree, executable and folder identity checks. Earlier receipts retain the generator bytes of their revision. Regenerating with the current emitter matched 14 trade and 136 depth receipts, including both mixed orders and both v2 receipts. Different historical source is never substituted for a fresh build.

| Representative subject | Assessment digest | Recipe | Executable SHA-256 |
|---|---|---|
| okx-all then okx | `9c47a33acc47407fa0dbb6992c3402e80b1a2f2a7369d74d46839007d51c8eb5` | `d46ded4b77d766c39da2a2dd94bf7f828ba4bd7a35465919b96f93a963296154` | `9c7b8b9938e0265bc8ffcdddf64c9886ef383f4d85f515db10be93b2fa0d3844` |
| okx then okx-all | `f0d44b063010ba8419ddc4d80448a8ac9f73a3d02c73079085d231cbf3318dd1` | `ff5b01c564e7e10514619f213fc6d7b4b6101f0cedd65166a8cad33ed677e1da` | `114ba8bb00bf8941ca00093d8f6ce0e4633b12b6ec0069a647e578af35518686` |
| P2 native-v2 | `3367ded4a5d64ef5f6f072ca5e7989d851382dddf38585ff94034b4007f15dfb` | `c9a7dfa74b8b2c72fa23a292effad5f75b684c0d549ff3402573f74b204f1fb3` | `976c279ede5243ae43c898fe7d90ab5da9a4c5480601c5f68550629544b7bb6c` |
| P2 native-v2 | `c9b538737229b83f5c071560fa2c88ae32bf893c7cd64fea34c16da2666f79b7` | `c9a7dfa74b8b2c72fa23a292effad5f75b684c0d549ff3402573f74b204f1fb3` | `976c279ede5243ae43c898fe7d90ab5da9a4c5480601c5f68550629544b7bb6c` |

### Local attachments

The [cumulative implementation](CHANGES.diff) covers the original baseline through the integrated implementation. The [revision](REVISION.diff) covers the first review checkpoint through that implementation. Both were produced with full Git object IDs and five context lines and passed reverse application checks. They exclude user edits, generated binaries and later evidence-only changes. Raw local logs are under `/tmp/mf36`.

* `CHANGES.diff` · 363220 bytes · SHA-256 `d440e105f7f51a5482bfa1113653593bc4d4ec49f0d9ba346d3d43d3eb7cb860`
* `REVISION.diff` · 163076 bytes · SHA-256 `066fbe49bc9cf68c640136f3a10760b0b2bf007688dbdd9dc447b6590a6c7cb1`
