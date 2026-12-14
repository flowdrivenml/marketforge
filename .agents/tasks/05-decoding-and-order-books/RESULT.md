# Batch 05 execution result

**Implementation verified. Native coverage is partial.** Independent reviewers accepted the seven implementation scopes after [five corrections](REVIEW.md).

- Original baseline `a2d608e9561cd4d4be09fb2f15ed72c9dcb510d7`
- Implementation, tested and integrated revision `563b7d593f0aa58a7b795a9dc32b247d83a88e2e`
- Concurrent worktrees integrated on `batch05/stage`, fast-forwarded to local `main`. Separate report commit. No remote push or publication.
- Local `CHANGES.diff` contains 57 files, 7,894 insertions and seven deletions. SHA-256 `062671d40ecaccbf90281c469797a4ace25d6eb886ffa260a15d199cbef65179`. Applying it to the baseline index reproduced the implementation tree. Reverse check passed. Reports, captures and measurement artifacts are excluded.

## Acceptance

| Task | Result | Implementation and evidence |
|---|---|---|
| C02 | PASS on captured variants | [Trades](../../../workshop/components/parsing/trades/README.md), `f8839774`, `67004c65`, `be687c8c`. 770 trades, all 23 WS variants and 27 successful GET variants. One unavailable history page. |
| D02 | PASS on captured variants | [Depth](../../../workshop/components/parsing/depth/README.md), `2db2b4d9`, `563b7d59`. Independent oracle verified 191,152 levels across 1,434 frames on 182 variants. Twenty WS variants unverified. |
| D03 | PASS | [Stores](../../../workshop/components/books/README.md), `0fd98daa`. Dynamic BTreeMap per side and native inclusive range traversal. |
| D04 | PASS | Fixed aligned tick span, preallocated validation scratch, linear and bitmap traversal. Financial coverage independent of allocated slots. |
| D05 | PASS | Fixed per-side vector capacity and linear or binary lookup. Simultaneous inserts and deletions checked against final occupancy. |
| D06 | PASS | [Cases](../../../workshop/conformance/README.md#book-cases), `4cedfec4`, `687d2e09`, `ff53cb68`. Eight integration cases across five policies, including counts, negative controls in the library, a 129-slot oracle and unchanged Shared comparisons for supported absolute semantics. |
| D07 | PASS | [Workloads](../../../workshop/benchmarking/README.md#book-workloads), `59664821`, `d4a306e3`. 75 bounded release measurements, including all five policies. No ranking or promotion. |

Typed borrowed JSON and pinned SBE layouts retain original frames and exact checksum inputs. C01 handles signed exponents separately from the prior unsigned-scale API. SBE nulls are checked at the wire boundary. Depth supports native consumption, separated and direct normalization. Optional denomination conversion uses exact Decimal inputs and checked integer ratios. Inexact or unrepresentable conversions fail. The caller supplies authoritative instrument settings, units, connection identity and any prior coverage.

Stores stage touched rows before committing, with deletes first and effective changes in input order. Integer widths, metadata and change emission are selectable. The development declarations cover i64 bindings. Shared and historical sources are unchanged. Trade normalization, synchronization, recovery, D11 comparisons, D12 and later work remain outside this batch.

## Native evidence

Use `~/.local/share/marketforge/fixtures/` and the [Batch 04 artifact pins](../04-fixtures-registry-and-depth/RESULT.md). All five original runs and the supplemental run replayed offline with identical audits. Classification, native payload availability and financial checks are separate.

- C02 verified 146 JSON WS messages and 29 SBE WS messages, plus 27 REST pages. The original Gate inverse capture ended after two complete updates. No sustained-session or complete-history claim.
- D02 verified 129 JSON WS, 25 SBE WS and 28 REST variants, with signed XML fields, native and normalized order, time, sequence, counts and exact amounts. This includes Bitget 1/v5 and Gate USDT 1/v1. Missing data affects eight Bitget spot/linear and twelve Gate spot RPI variants.
- At the baseline, `cargo run --locked -p marketforge-fixtures -- select` recorded five public attempts in `b05-a2d608e9` (170,748 file bytes). Matrix SHA-256 `6b484c005fb8a47e3669421967f2e0722500102098bbf6dce80a629f8c6863d5`. Bitget inverse history returned 40034. Spot books5 and linear books RPI subscriptions returned 30001. Gate spot RPI depth 20 at 500 and 1,000 ms was accepted without data. No restricted access or automatic retries.

## Final verification

All commands below exited 0. Combined tests ran on the integration worktree and again on local main at the same revision. Focused repeats overlap the totals. No selected tests failed or were ignored.

| Commands or selection | Verified outcome |
|---|---|
| `cargo test --locked --workspace --exclude marketforge-engine --all-features --no-fail-fast` | 148 passed, including SDK compilation probes and rejection controls |
| `cargo test --locked -p marketforge-engine --features historical` with 13 individual test targets | 68 book/depth regressions from Batch 04 and 36 historical_normalize_benchmark cases passed |
| `cargo test --locked -p marketforge-live --features FEATURE --test TARGET` | Separate numerical, subscription, trades, decode, books and depth with numerical. Original captures supplied for both decoder tests. Default startup passed |
| `cargo test --locked` per affected package, including `marketforge-conformance --features books --test books` | Seven trade and ten depth cases, book debug and release checks, SDK, numerical, subscription, fixture and declaration tests passed |
| `cargo build --locked -p marketforge-live -p marketforge-sdk --no-default-features`, external SDK consumer and `cargo tree --locked -e normal,build` by feature | Default Live and SDK have no dependencies. No Engine, legacy or verification tools in production paths. All 448 external lock entries unchanged |
| `cargo run --locked -p marketforge-fixtures -- replay RUN` and `cargo run --locked -p marketforge-trades --example replay -- ROOT` | 370 attempts replayed and independent financial checks passed for the trade matrix |
| `python workshop/components/parsing/depth/oracle.py ROOT` into `cargo run --locked --release -p marketforge-depth-decoding --example verify_depth` | Both decoding paths passed. Preloaded decoding, normalization and fused loops ran separately |
| `cargo run --locked -p marketforge-live --features books,decode --example checked_snapshot -- BODY` | Binance spot `b04-19d8a39d/0105/1.bin`. All 100 levels contributed to independent sums. Each policy rejected a late out-of-coverage edit and handled a controlled best deletion |
| `python -m pytest -c forge/pyproject.toml -q workshop/benchmarking workshop/conformance/test_evidence.py` and `python -m pytest -q scripts/engine/testing/test_live_startup.py` | Eight plus one passed. Verified `marketforge_test` purpose testing, 27 migrations and no missing schemas before rollback-only history checks. No production access |
| `cargo fmt --all -- --check`, strict Clippy and Rustdoc for workspace excluding Engine with `--all-features --no-deps`, Clippy `--all-targets -- -D warnings` | Passed. Existing Engine dead-code warnings and a pytest-asyncio deprecation remain |
| Ruff format check, Ruff lint and `pyright --project forge` for four changed Python files, strict Zensical, `python docs/check_links.py` | Passed. 158 HTML pages and 58 Workshop links checked |

Updated Workshop guides, public setup and testing documentation. The four named documentation standards remain absent in `.agents/standards/`. Existing conventions were used. Temporary storage quota interrupted preliminary worker checks. Repeating them with home-cache scratch directories succeeded.

## Local measurement evidence

Ran `python -m workshop.benchmarking.verify_books` and the existing `python -m workshop.benchmarking.verify_cents` on a clean integration checkout. Both exited 0 without database persistence. Under `~/.local/share/marketforge/benchmarks/` the following manifest pins identify the external results.

| Run | File bytes in run | manifest.json SHA-256 |
|---|---:|---|
| `64439836-4d51-4a0e-9b8c-03bbb7701df5` | 813993 | `97f0ce949f8b5f1882c627ca2192c2d765879b4ddc19ac5f3e468672534b9f89` |
| `2d26b35f-317a-4ef8-865c-d5707f7d32c5` | 14237 | `bb4cf59232247f737b983d3621a9dc0a465227be677a0362b8ef8af978d3773f` |

Revalidated 375 book and 12 cents artifact hashes, exact source revision and separate verification and benchmark build identities. Criterion measured complete cycles with ten samples per case. Shared HDR histograms recorded three repetitions of 512 initialization and steady-state samples each. A separate allocation probe distinguished inline size, retained heap including scratch, allocation traffic and peak extra live bytes. All 30 dense cases recorded zero warm and steady allocations. The 65 i64 cases used D06 preflight. Ten i32 workload probes have independent expected states only and remain ineligible for verified repeats. Measurements are local and unranked.
