# Batch 04 execution result

**Implementation accepted. Native coverage partial.** See [independent review](REVIEW.md).

- Original baseline `06d069ca4c6ca99de81dd65e3e9860bfc6a8d77f`
- Implementation, tested and integrated revision `03730baadd26444a8f977362b0b2f7b2162a60df`
- Isolated worktrees integrated on `batch04/integration` and fast-forwarded to local `main`. No push or publication. Reports follow in a separate commit.
- Local `CHANGES.diff` covers 54 files. SHA-256 `7991aac4ec5f7d2046b9ed8f3fb4714f22b176ccc62e0ea54a0c38e2856ab4d8`. Reverse check and reconstruction of the implementation tree from the baseline passed. External fixtures and generated reports are outside the patch.

| Assignment | Result | Implementation |
|---|---|---|
| B06 | Capture and offline verification passed. Missing native payloads detailed below. | [Fixtures](../../../workshop/fixtures/README.md), HTTP timing, catalog and protocol reuse, through `03730baa` |
| B08 | Passed. Immutable implementation revisions, separate configuration snapshots, conditional discovery and historical evidence associations. | [Registry](../../../workshop/registry/README.md), Forge 0027 and declaration bridge, `1d5f2843`, `5a0ebb3e`, `516253cf` |
| D01 | Passed. Borrowed snapshots, absolute and relative batches, independent numerical settings, static mutation and traversal contracts. | [Depth](../../../workshop/components/depth/README.md), SDK and optional Live consumer, `2386f4ea`, `d47681cc` |

Depth probes cover atomic rejection, sequence and cross-side order, overflow, coverage, traversal and invalid borrows. Missing levels outside authoritative coverage remain unknown. Context includes scale, denomination and instrument identity. Shared remains unchanged. No new storage algorithm, financial decoder or exchange recovery logic was added.

## Native evidence

Under `~/.local/share/marketforge/fixtures/`, use `b04-trades.json` (49,423 bytes, SHA-256 `6078157b665e3ca2671b417c865fb76016ec43f551bde3531b1482553af7ed6c`). It indexes 58 attempts for 51 variants by run, connection and manifest digest. Each run has an adjacent `.audit.json`. See [format](../../../workshop/fixtures/FORMAT.md) and [routes](../../../workshop/fixtures/ROUTES.md). Schema copies are in `b04-schemas/`.

| Run and source revision prefix | Attempts | Run bytes | matrix.json SHA-256 |
|---|---:|---:|---|
| b04-19d8a39d | 343 | 6765002 | `a1524d197511cb48c1cd59c4dbcd01447f19ef588bc557d07afac81d16bdd935` |
| b04-b1e1960d-inverse | 2 | 189361 | `cce07c4442a316e7ca9a569e7107d23bf9e044a89674a68c280c14b1b15f7f9f` |
| b04-a46269e1-bitget | 18 | 359226 | `156557219357611c6df10ece709ec43b29e46a8208c4a835a9a854676fe1aa76` |
| b04-bdecc196-gate | 1 | 160331 | `df440403c7dfa9aba5b8b994116cbaa85599117f4f238f8ac2c70d1e0f588770` |
| b04-1e2cb133-gate | 1 | 161329 | `25960d144b5fa5d52e7883701c48302421b60695d55a90a18b8e0e05aa189066` |

Ran `cargo run --locked -p marketforge-fixtures -- all "$run"` then four bounded `select` runs in fresh directories. The original source is retained on `batch04/public-run`. Public routes only, one active attempt per venue, minimum observed start spacing 1.343 seconds, no automatic retries. Initial inventory had 41 exclusions. Public instrument metadata justified correcting Bitget inverse to `BTCUSD_CM`. Earlier errors remain available.

- All 23 selected WebSocket trade variants yielded classified data across Binance, Bitget, Bybit, Gate and OKX. Across attempts, 19 JSON variants contributed 146 text messages and four SBE variants contributed 29 binary messages. Gate inverse yielded two complete trades before a protocol or I/O error. The final timeout change was verified offline only.
- Recent and historical trade GETs yielded records on 27 of 28 variants. Bitget inverse history returned HTTP 400, code 40034. Including snapshots and instrument metadata, 71 of 72 distinct GETs had recognized envelopes.
- Across 288 WebSocket attempts, 262 had accepted states. Using the latest attempt per variant, 228 of 272 had classified data. Of the 44 without data, eight Bitget spot and linear RPI variants had native errors. Five variants delivered data without confirmed acknowledgment. No blanket verification or complete M02 claim follows from these samples.
- Replay distinguishes unavailable, truncated and transport-generated observations. Independent checks covered manifest and inbound byte hashes, timing and SBE root bounds, schema versions and templates (Bitget 1/5, 1001–1003 and Gate 1/1, 1–5 and 9). Evidence covers observed envelopes and messages only.

## Registry evidence

Only `marketforge_test` with purpose `testing` was used. Guarded `migrate_database(testing=True)` applied 0027 from 26, then no changes. Final status showed 27 applied, zero pending and zero missing schemas. Tests covered fresh migration, concurrency, immutable associations, rollback, invalid revisions and settings, partial, contradictory and stale evidence.

`python -m workshop.registry.verify_cents` checked Batch 03 verification `f070cad8-e298-4859-a09a-b8f40a147c0d` and sample `e3b01e1e-aa3f-4fc3-b012-af6625a009cf` against `~/.local/share/marketforge/benchmarks/f59b21f5-5d94-4ddb-9e6d-ef2765b24be3/manifest.json`. Only signed scale-two C01.1 passed. C01.2–4 remain uncovered and promotion was denied. The example binding rolled back. A separate guarded `python -m workshop.benchmarking.verify_cents --persist-test` run at `bdecc19658eca1270999289604d96a29fbbbb09d` recorded verification `24eea060-b2d9-4264-a738-c3eb921c27ba`, sample `ac47be4a-96ab-4546-abed-fc538cbcdb56` and benchmark directory `e47bd21a-7062-45d0-86b1-b1db306177e2`.

## Verification

All final commands below exited 0. No selected tests failed or were skipped. Focused repeats overlap the combined counts.

| Command or selection | Observed result |
|---|---|
| `cargo test --locked --workspace --exclude marketforge-engine --all-features --no-fail-fast` | 105 passed, zero ignored, including compiler probes, interrupted operations and local peers |
| `cargo test --locked -p marketforge-engine --features historical` with individual `--test` selectors | 68 passed across book_batch, book_emit, book_segment, book_sequence, book_store, depth_relative, depth_json, depth_spec, depth_processor, depth_outcome, depth_snapshot_assembler and depth_source_metadata |
| `cargo test --locked -p marketforge-fixtures` and `cargo run --locked --offline -q -p marketforge-fixtures -- replay "$run"` | 12 passed and all 365 attempts replayed with byte-identical audits |
| `cargo build --locked -p marketforge-live -p marketforge-sdk --no-default-features`, `cargo tree --locked -e normal,build` per selection, external consumers | Default Live and SDK dependency-free. No tooling or legacy in production. 448 lock entries, no new dependencies |
| `cargo test --locked -p marketforge-live --features "$features" --test "$target"` | Individual websocket, http, numerical, exchanges, heartbeat and subscription, combined protocols and depth with numerical. Separate declaration consumers passed |
| `python -m pytest -c forge/pyproject.toml -q workshop/registry workshop/conformance/test_evidence.py` | 14 passed |
| `python -m pytest` for Forge CLI database and doctor, database environment and migrations, guarded workflow concurrent registration and Live startup | 60 + 1 + 1 passed |
| `cargo fmt --all -- --check`, `cargo clippy --locked --no-deps --workspace --exclude marketforge-engine --all-targets --all-features -- -D warnings`, strict Rustdoc with no dependencies | Passed for selected scope. Initial dependency-inclusive lint exposed 15 existing Engine diagnostics. Historical Engine was regression-tested separately |
| `ruff format --check`, `ruff check`, `pyright --project forge` | All 12 changed Python files passed |
| `zensical build --strict`, `python docs/check_links.py`, Workshop link checks | 158 HTML pages and 48 internal links checked |

Updated Workshop guidance and public setup, testing and maintenance documentation. The four named documentation standards (documentation, style, structure and publishing) were absent under `.agents/standards/`. Existing conventions were followed. No later roadmap work began.
