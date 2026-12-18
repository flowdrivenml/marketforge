# Roadmap execution record

Local implementation and independent rechecks are integrated on `main`.
See [milestone acceptance](ACCEPTANCE.md), [ownership and dependencies](README.md),
[review corrections](REVIEW.md) and [verification commands](VERIFICATION.md).
The project remains open at the documented external, measurement and
architectural gates. No completion scores were carried forward.

| Identity | Local Git revision |
|---|---|
| Original baseline | `421504ae5826185c6efbe9c25a480985ec8763eb` |
| Previously recorded implementation | `5f55f00079202c07e5ce098b3c1488b55b7cc4a9` |
| Integrated implementation and last tested revision | `508a518b846df6ef11529abb35a754b3ca6a727f` |

The commands record the revision for each selection. Subsequent commits
that touch only this journal and its supporting reports do not change
the implementation. All worker commits are reachable from local main.
Task-owned worktrees and branches were removed after checking status,
ancestry and verification. Existing task-skill, agent configuration and
draft research changes were left in place. No publication or push.

Skills in use are tasks (execution, architecture, review and artifacts), git (local), testing (standard lightweight), documentation (authoring and site validation) and rust-performance (compiler and generated code). See the matrix for design paths and section numbers.

## First integration checkpoints

| Owner and requirements | Implementation and evidence | Remaining boundary |
|---|---|---|
| Compiler H06–07 | `e8203183` adds optional instrumented build, synthetic replay, LLVM merge, profile-use recompilation and behavioral comparison, plus controlled compiler study machinery. 13 selected pytest controls at `3ecd5fa9` including an actual LLVM 21 flow. | Independent review identified overlapping synthetic runs and insufficient effective flag evidence. See the corrected controls below. No performance inference, representative training or promotion. |
| Execution G and RB | `d342d7a9`, `1252b525`, `62786521` introduce local spot decisions with reservation, fills and fees. OKX 51412 cannot confirm a placement or amendment. Named paper input and output failures are enforced. | Single-goal policies with a local simulator. No venue acceptance or production strategy. |
| E04–05, F01–07 | `aa9a4f22`, `b37ac3c6` add bounded trade overlap and depth reconciliation with a second process reading published data. Competing inventory locks fail startup without changing existing acquisition behavior. | Bounded local examples and proofs only. Wider generated lifecycle acceptance is deferred. |
| Historical and Spectra | `366838c9`, `422972a4` implement checked integer bars, geometry and causal feature functions. `0972e49f` fixes repeated merge recovery and missing published intent. `1741683e` adds bounded TAR.GZ selection and exact JSON evidence. Worker verified 118 Python cases. | Adaptive research proposals remain distinct from implemented analytics. |
| Lab W01, R01–05, O01 and T04 | Through `f52e8775` and shell `1222956e`. Project bundles, snapshots, explicit registry linkage, native optional local Optuna, walk-forward folds and inspection. The stale handle regression reproduced a trial written to a different study when a file descriptor was reused. The connection factory now fences retired sessions. | Registry migration 0028 tested inside rollback only. No schema deployment. |
| Deployment L and T07 | Through `0110e1b0` and `1222956e`. Linux preflight, local release rehearsal, activation failures and rollback, release and Runs views. Inert generated staging verified in the later review. | Injected adapter tests and a real local notify child. No real SSH connection, service activation on another machine or VM test. |
| T05 and optimization | `92e0182b` adds read-only Workshop evidence services and UI. Shell routing and O03–09 controls follow below. | Do not treat retained history as current Conformance, deployment authority or a new measurement. |

## Main verification journal

Python uses the locked Forge environment with the optional Lab dependencies and `python -m pytest -c forge/pyproject.toml -q`. Test counts below include repeats across selections. Database tests use the guarded testing fixture and forced rollback only. All Rust commands run sequentially under the shared lock with offline Cargo and one job. No network peers beyond loopback.

- Deployment selection 110 passed. Combined service and CLI checks initially failed when Rich reused a prior 256-color rendering in a true-color console. Color-system-specific style metadata separated the render caches. Combined rerun 220 passed and reversed order 7 passed. No change to expected colors.
- T07 and build views 16 passed. T04 Lab history, snapshots, notebook kernel, study ownership, research registry and Releases 32 passed including both compact and wide layouts. Strict docs and links passed on 160 pages. Local JupyterLab separately returned its normal login redirect on loopback and exited cleanly.
- Rust integration exercised Spectra 10 financial and 3 process tests, execution contract 146, paper 11, auth 82 library and 7 orders, Conformance 2 and 5. Rustfmt, bin builds and scoped Clippy with warnings denied passed.
- At `cf646084` the independent collector and Live fixture processes replayed eight ordered IDs twice and depth sequence 4. Missing and damaged inputs failed. Cargo walkthrough 1, focused loopback 14, depth default 2 and Builder profile projection 1 passed. Default and ordinary live features built or checked independently. The Parquet-only dependency graph still reports an existing unused Engine method.

## Review corrections and integrated gates

See [review findings](REVIEW.md) for reproduction and remediation. The [Live optimization adapter](../../../forge/lab/optimization/LIVE.md) and [host rehearsal](../../../forge/deployment/HOST.md) document controlled protocols and unsupported dimensions. Relevant designs include [trial execution](../../design/optimization/TRIAL_EXECUTION.md) §§1–9, [search](../../design/optimization/SEARCH_SPACE.md) §§4–8, [host management](../../design/deployment/Host/linux-optimization.md) §§3–9, [observability](../../design/live/observability/instrumentation.md) §§2–9 and [templates](../../design/workspace/TEMPLATES.md) §§7–17.

- `56b82ad6` installed both release workloads in a clean detached checkout using one offline Cargo job. The documented CLI reports gave paper filled 10, spent 997, fees 9970 in ten-thousandths and zero reserved. Spectra volume 5, delta 1, notional 52 at availability 2 ns. The child shutdown test confirms a cancelled process is reaped before replay. A separate generated policy test uses different offers and expects 992 spent and 9920 fee units.
- `c1a22cef` reporter checks on main selected 1 sink failure, 32 observed trade, 29 ordinary trade, two disabled diagnostics executions and 4 policy cases. Nine generated-only tests per invocation were ignored by design. The separate Builder commands below supply their own artifacts. Rustfmt and scoped Clippy passed.
- `b1d2eb91` main Rust rerun selected Spectra 10+4, paper 11, execution 146, auth 82+7 and Conformance 2+5. Bootstrap loopback 17, default depth 3, independent walkthrough 1 and profile projection 1 passed. Both processes twice reproduced all eight IDs and the same two bars. The historical adapter and executable replay selection passed 62 cases without skips.
- `c1a22cef` serialized compiler rerun passed 25 profile and build controls, followed by 29 paper generation, mixed-feed, campaign admission, source and process controls. The portable release and Thin LTO controls each retained 93 compiler invocations. The two executable outputs had identical synthetic SHA-256 `81293ad204a94700de7479c39e081b8ad8c3c3d9dfb28b381dee7091d888e036`. No timing study ran. After the stricter shared JSON parser, all affected Rust cases and 14 selected projection, generated paper, replay and wire tests passed.
- Deployment and historical repeat after readiness fixes passed 271 cases. Combined Lab CLI, template, guarded registry, TUI and console selection passed 146. Workshop structured redaction and fail-closed truncation passed 8. At `0a15f322` host, deployment, Lab, TUI, CLI and rollback-only registry integration passed 317 and a separate plan export/compatibility selection passed 7.
- At `b1d0263f`, both tests in `forge/tests/integration/cli/test_handoff_kernel.py` passed. Two fresh kernels used a synthetic publication lookup, actual Parquet inputs, the reviewed setup cell, managed Spectra and persistent Optuna. The explicit registration and comparison used guarded PostgreSQL and transaction rollback. Selection at one trial, registration at two and retry at three are independently exercised. Local studies preserve trial history. Sampler restart equivalence requires the same restart boundaries and compatible backend.

## Latest integration and acceptance

- **Live and financial data.** `7c35309a` reports the splice and drops
  replay rows at handover. `e291ae64` bounds depth hints and requires
  named manifests. The last Rust selections covered 82 Live and book
  checks, the Spectra, execution, authentication, Conformance and
  bootstrap suites and disabled/observed builds. The independent
  loopback reader reproduced both bars, eight ordered trades and depth
  sequence 4. Nine generated-only cases per ordinary Live selection
  stayed excluded. The Parquet-only warning is recorded separately.
- **Compiler and optimization.** `777ab527`, `a277f4fb` and `6678dcdd`
  close the graph, study admission and nested timeout findings.
  26 compiler checks including actual LLVM generation and consumption
  and 34 generated and service controls passed. Separate 94-case
  supervision and selection run passed. Portable outputs matched.
  Neither synthetic training nor a retained score permits promotion.
- **Provenance.** `ef389f09`, `28280422`, `cf3fa2c2` and `4e420b81`
  connect Spectra and paper to explicit development discovery, scoped
  Rust verification and Workshop history. The first history run reported
  nine passes and one environment mismatch. Setting testing purpose in
  the test retained all database guards. The final 13 cases on the
  integrated revision passed, including three checks for included
  sources outside package directories.
- **Research and operations.** 230 historical, preflight and CLI checks
  and 451 combined workflow cases passed. The corrected study resume
  selection passed 37 cases. The actual SQL handoff and two real kernels
  cover complementary boundaries. The detached managed release builds
  at `0e8e69ba` used the explicit host target. Managed source provenance
  remains a Git revision and dirty indication, distinct from a Builder
  recipe. The build assumes a trusted local toolchain and wrappers.
- **Forge and deployment.** 370 workspace checks passed after two
  navigation failures were reproduced and fixed. `99eb5162` exercises
  a real inert ELF package. A fixture service separately proves local
  rollback. `3ec765f3`, `0e8e69ba`, `ac899f78` and `508a518b` add bounded
  local operational inspection. The integrated repeat passed 112 cases.
  These reports are snapshots. They provide no ownership, remote poller
  or indexed time series of individual metrics and events.
- **Static and documentation checks.** All 123 changed Python files passed
  Ruff, formatting and Pyright. Scoped Rustfmt, Clippy and Cargo configurations
  passed. The strict documentation build and link validation covered 164
  pages. Check counts overlap. A pass in one scope does not imply a
  repository-wide test run.

## Attachments

Both ignored local attachments were generated by Git at the revisions
above and reverse-checked against the implementation index. There are no
binary omissions. The attachments exclude later report-only changes and
unrelated local state.

| File | From | Bytes | SHA-256 |
|---|---|---:|---|
| `CHANGES.diff` | Original baseline | 1376674 | `e314bdd447a4d2f985e6ebf987fa81658011a1a62f8ff63898d0ffe4c1b76bf2` |
| `REVISION.diff` | Previously recorded implementation | 473480 | `dcd92003f918412bd41a15c8c75a74f56a941d9d4c8b7fd401bb285c6d68a32c` |

## Resume

1. Inspect `git status -sb`, `git worktree list` and `git log --oneline 508a518b..main`. Check the [acceptance matrix](ACCEPTANCE.md) against any subsequent source or authorization changes. Do not stage unrelated local configuration, skills or drafts.
2. Repeat the affected [offline controls](VERIFICATION.md) on any changed implementation. Confirm selected counts, use the testing identity and roll back all registry fixtures. Preserve a single offline Cargo, generation and linking lane. Do not rerun past assignments just to reconstruct their status.
3. Reopen only an authorized gate. For Builder review start with H02/H04 evidence applicability and H08 generation ownership. For H07 review the trace identities and independent holdout before any explicitly authorized training. For remote acceptance verify the enrolled VM fixture and rollback before any generated service. For native execution start with the per-venue admission records. Without new authorization keep market, provisioning, campaign and publication boundaries in place.
