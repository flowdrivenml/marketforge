# Stage A execution result
**Status — VERIFIED.**

## Identity

- Original baseline — `b110cab664d79a717c70a7824ea8aac6561e32c8`
- Implementation, tested and locally integrated revision — `f9fc798e40e8d6cdff202727e6e398821265a957`
- Integration branch — local `main`. Isolated branches for core, architecture documentation and exchange research. No push, publication or remote workflow.
- Independent [review](REVIEW.md) — **ACCEPTABLE** after two corrections.

## Implementation and acceptance

| Assignment | Result | Evidence |
|---|---|---|
| A01 | PASS | `fbaa681b`, `fe0f8c18`, integrated at `49d11cae`. Root workspace and lockfile, Lab under `engine/src/lab/` retaining historical imports and features, archived prototype, corrected Forge paths, installer, platform §§1–5, 7 and 10, roadmap and design navigation. Follow-ups `3fa82db0`, `0ee1cc13`, `f9fc798e`. |
| A02 | PASS | `761887a7`. Dependency-free `marketforge-sdk` library. External path consumer compiled and ran with defaults disabled. No API behavior introduced. |
| A03 | PASS | `7b571448`. Separate `marketforge-live` package prevents implicit Engine library builds. Its only source input was `engine/src/live/main.rs`. A bounded process test verified isolated offline startup. |
| A04 | PASS | `a27c1a2f`, integrated at `93492542`. [Exchange research](04-exchange-research-results.md) covers five exchanges, spot, linear and inverse markets, plus Bybit Demo/Testnet and OKX Demo. |
| Combined | PASS | M01 verified by separate package, consumer and executable checks. Lab, Shared, Forge and documentation checks passed on the same implementation revision. |

## Dependency and data audit

- Removed prototype module exports, management and streaming clients, server features, three launchers including the TUI alias, Cargo tests and the stream example target. The new package owns the former Live binary name. Historical TUI and Shared PostgreSQL support remain. The installer leaves existing prototype configuration untouched.
- Compared original Git blobs with the integrated checkout. All 313 prototype source files and 166 test and fixture files are unchanged under `engine/src/live_legacy/` and its `tests/` directory. No archived target appears in Cargo metadata. Ignored example files remain untouched in the original checkout. A tracked historical admission example now builds from a fresh checkout.
- All seven tracked research files moved unchanged to `workspace/research/`. Original checkout inventories before and after found zero ignored or untracked research files. No local data migration performed. [Separate migration procedure](../../../docs/content/development/setup.md#local-research-data).
- The lockfile dropped 69 external package/version pairs with no new external versions. Package metadata from root and Engine manifests agreed. No mandatory development tooling in the Live or SDK dependency trees.

## Verification

Run from the root on Linux x86-64, Cargo 1.94.1. Combined Rust checks used the isolated integration worktree without operator runtime files. The process, Forge and handbook checks ran from local main. Test counts are per configuration and overlap.

| Command or inspection | Exit | Evidence |
|---|---:|---|
| `cargo build --locked --workspace --no-default-features` and `cargo build --locked --manifest-path engine/Cargo.toml --features historical --bins` | 0 | Minimal and historical builds passed. |
| `cargo test --locked --workspace --no-default-features --tests --no-fail-fast` | 0 | 231 passed, 0 failed, 0 ignored. |
| `cargo test --locked --workspace --features historical --tests --no-fail-fast` | 0 | 1,433 passed, 0 failed, 10 ignored. Includes 165 normalization, 322 merge, 244 conversion and 36 benchmark infrastructure cases. |
| `cargo check --locked --workspace --all-targets --all-features` | 0 | Compiled all targets, including optional and recorded-workload configurations. |
| `cargo fmt --all -- --check` and `cargo clippy --locked --workspace --all-targets --features historical,postgres,monitor-tui` | 0 | Formatting passed. Engine has lint warnings including unused code and style suggestions. |
| `cargo metadata --format-version 1 --locked --offline --filter-platform x86_64-unknown-linux-gnu --all-features` from both manifests | 0 | 45 Engine targets, one SDK library and one new Live binary. Git object and lockfile comparisons passed. |
| `cargo build --locked -p marketforge-sdk --no-default-features`, temporary external crate with `extern crate marketforge_sdk`, `cargo run --offline --locked` | 0 | Consumer succeeded. |
| `cargo build --offline --locked --no-default-features -p marketforge-live --target-dir "$d" -v`, inspect depfile | 0 | Fresh directory. Only Live compiled. |
| `cargo tree --locked -p PACKAGE --edges normal,build,features`, `cargo clippy --locked -p PACKAGE --all-targets -- -D warnings` | 0 | Ran separately for SDK and Live. No dependency edges or lint warnings. |
| `python -m pytest -q scripts/engine/testing/test_live_startup.py` | 0 | One passed. Copied binary, empty working directory and environment, five-second bound, stdout, stderr and exit checked. |
| `python -m pytest -q forge/tests/unit/historical/engine/test_managed.py forge/tests/integration/cli/test_{merge,profiles,normalization_runtime}.py -m 'not database and not network'` | 0 | 122 passed with fresh root-target binaries. |
| `python -m pytest -q scripts/install/tests/test_installer.py -k 'not real_postgres'` | 0 | 34 passed, one deselected. |
| `cargo build --locked --manifest-path engine/Cargo.toml --features historical,monitor-tui --bin marketforge-convert` then `MARKETFORGE_TEST_CONVERT_BINARY="$PWD/target/debug/marketforge-convert" python -m pytest -q -c forge/pyproject.toml forge/tests/unit/historical/conversion/test_conversion.py -k forge_prepared_job_runs_in_real_engine` | 0 | Three passed, 27 deselected. |
| `python3 -m unittest discover -s engine/src/live_legacy/scripts -p 'test_*.py'` | 0 | Eight offline helper tests passed. |
| `ruff check` on changed Forge tests, installer, generator and smoke test, `ruff format --check` and `pyright --project forge` on changed Forge tests and smoke test | 0 | Passed. Pyright reported zero errors and warnings. |
| `python scripts/engine/generation/generate_profile_schema.py --check`, `(cd docs && .venv/bin/zensical build --strict)`, `python3 docs/check_links.py` | 0 | Current generated references and valid links, assets and fragments across 158 pages. |
| Research inventory and source inspection | 0 | All named JSON families found by exchange, binary variants and restrictions reviewed separately. 69 distinct references. Of 51 base URLs, direct HTTP returned 41 successes, seven 202s and three 403s. All ten exceptions were readable through the web documentation reader. |
| `git diff --check b110cab6 HEAD` on implementation, reverse patch check and forward application in a temporary Git index | 0 | Exact implementation tree reproduced. |

## Failures investigated and limits

- Pre-migration default and historical binary builds passed. The first historical test run exited 101 with two diagnostics cases missing ignored settings. Supplying the tracked runtime exposed three stale merge tests using normalization settings. Switched diagnostics to a tracked fixture and merge tests to their own schema and default path. All assertions retained.
- First Forge run preceded binary availability and skipped 42 cases. The read-only editor expectation also lacked the existing modeline guard. Updated the expected command, resolved lint and formatting findings, rebuilt and reran without skips. The converter PTY case needed `monitor-tui`, now in the documented command.
- A configured run hid 36 synthetic normalization and 34 benchmark failures in a clean checkout. Both now use tracked inputs. The minimal library test initially exited 101 because Shared tests imported optional TOML. Added the existing version as a development dependency. It remains absent from minimal normal and build dependencies.
- Unfiltered offline metadata exited 101 for an uncached non-host dependency. Host metadata and all local build checks passed. No cross-platform build, real database provisioning, exchange probing, authenticated activity, recorded workloads or performance measurement was performed.
- Official sources describe candidates only. Native acceptance, regional eligibility and schema discrepancies remain explicitly open in A04. Offline startup establishes executable independence only. No subsequent roadmap implementation began.
- The four referenced standards `documentation.md`, `documentation-style.md`, `documentation-structure.md` and `documentation-publishing.md` are absent from `.agents/standards/`. Documentation corrections were explicitly authorized. Used the existing handbook and validation tooling. Repository policy files were unchanged.

## Attachment

[CHANGES.diff](CHANGES.diff) is a local, untracked Git diff from the original baseline through the tested implementation, with full object IDs, rename detection and five context lines. SHA-256 `2442f9276aee1188400502987f50bdc738a10f10809de4e10c4dcf9a9e7080cd`. The report and review are separate from implementation history.
