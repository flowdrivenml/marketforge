# Batch 16 — C08.2 execution result

**VERIFIED on local `main` for the [offline assignment](README.md).**
The reader acquired the original BTCUSDT historical page over loopback.
Pagination remains unproven, interval coverage is unknown and native
admission stays suspended. Native C08 remains open.

## Revisions and scope

| Item | Revision |
|---|---|
| Execution baseline including the approved plan | `dc5b5857d40de6640750377be7124ac42cf98670` |
| Reader, budget and conformance | `6bb0acaf`, `22b5a594` |
| Individual REST granularity correction | `e437e95c` |
| Pinned replay and corruption checks | `7780ff67`, `f2fe3976` |
| Typed Live integration | `5cff3549` |
| First combined implementation | `63bbc3ae0bf68ad4dbe3992c1c55983ed322d46d` |
| Empty-page receipt correction | `bde1cb5f` |
| Final implementation, documentation, integration and tested revision | `f0537d98534c978f5be2b2786ed773fd77b61090` |
| Tested tree | `0273ab9011e40273e3731705a7bdb469c50ffe0a` |

Four implementers used isolated branches. Their commits are reachable
from `main` and the clean task worktrees and branches were removed after
combined verification. The existing skill and agent configuration edits
were preserved. No separate review or audit was requested or performed.

Used `tasks` execute with architecture, execution and standard artifacts,
`testing` standard with design, conformance, integration, lifecycle, replay,
network and Rust references, `documentation` development with authoring and
Zensical, and `git` local. The [design paths and sections](README.md#references)
apply at the execution baseline.

## Contract decisions

| Evidence | Decision |
|---|---|
| **Documented locally** on 2026-12-14 in [A04](../01-stage-a-foundation/04-exchange-research-results.md#binance) and [B06](../../../workshop/fixtures/ROUTES.md#public-trade-history) | Raw spot JSON `@trade` and a single experimental old-trade GET are distinct individual sources. A04 leaves entitlement and weight open. B06 used a public default and an inventory-wide budget estimate. Neither establishes current permission or a route-specific charge. |
| **Observed** in [pinned B04](../04-fixtures-registry-and-depth/RESULT.md#native-evidence) run `b04-19d8a39d` | `0025` returned HTTP 200 and 20 trades for `GET https://api.binance.com/api/v3/historicalTrades?symbol=BTCUSDT&fromId=1&limit=20`. Its first ID was `4271859527`. The reason for the jump is unknown. The 10 raw trades in `0005` and 20 recent trades in `0023` are disjoint from this page. The latter cannot replace history. |
| **Unknown** for public selection | Current access, instrument eligibility and revision, page limits, shared quotas, weight and cooldown rules require confirmation. Keep the [B03 profile](../../../workshop/components/connectivity/exchanges/src/binance.rs) and catalogue revision unchanged. Preserve B06 format 1–5 mappings, URLs and ordinals. No public selector was added. |
| **Unknown** for continuation and admission | Cursor inclusivity, direction, ordering, overlap, lag, retention and termination lack sufficient evidence. Neither matching fills nor numeric adjacency proves shared ID scope, filters, consecutive allocation or completeness through the trigger. Read one page only. Keep the synthetic common domain test-only. |

The [component guide](../../../workshop/components/trade-recovery/README.md)
describes the request and budget contract. Replay uses local instrument
revision 7, exact base quantity, price, aggressor side and millisecond
execution timestamps converted to nanoseconds. The interruption is synthetic.
No current exchange specification or public service was queried.

## Acceptance

| Criterion | Result | Evidence |
|---|---|---|
| Provenance and replay | PASS | [Archive checks](../../../workshop/components/trade-recovery/tests/native_replay/archive.rs) validate the pinned index, matrix, audit, manifests, ordinals and original bytes. Changed bindings, a substituted recent page, a damaged payload and a self-consistent replacement manifest fail. [Replay](../../../workshop/components/trade-recovery/tests/native_replay.rs) independently compares 50 observations and distinguishes recorded clocks from the fresh HTTP receipt. |
| Acquisition and binding | PASS | One exact GET decoded all 20 original rows without a script header. An injected marker cannot continue a native read. Tests reject incompatible symbols, revisions, granularity and source bindings. |
| Failure semantics and bounds | PASS | [Reader tests](../../../workshop/components/trade-recovery/src/tests/native.rs) exercise pre-send refusal, per-page charging, truncated 418/429 responses, cooldown, cancellation uncertainty, deadline, framing, capacity and invalid data. [Script tests](../../../workshop/components/trade-recovery/src/tests.rs) cover stalled and overflowing cursors, stale attempts and generations. |
| Live suspension | PASS | [Two-peer checks](../../../engine/src/live/tests/trade_recovery.rs) exercise acknowledgments, Ping/Pong during delayed HTTP, exact and sparse overlap, cancellation, retirement, conflict and reconnect. No native delivery or advance. A lost tail prevents retry. |
| Reconciliation | PASS | All [15 C08.1 vectors](../15-historical-trade-recovery/cases.json) passed. Four synthetic batches committed atomically and eleven cases refused. Downstream refusal preserved the baseline for a duplicate-free retry. |
| Distinct outcomes | PASS | [NativePage](../../../workshop/components/trade-recovery/src/acquisition.rs) exposes the request, receipt, ordered response rows, unproven pagination, unknown coverage and suspension. It has no admission or delivery operation. |
| Isolation and verification | PASS | Both profiles, offline startup, dependency checks and documentation validation passed as detailed below. |

The original Binance REST projection accepted a final individual row
carrying an aggregate ID. The new [regression](../../../workshop/components/parsing/trades/tests/normalize.rs)
failed before the fix with exit 101. Rejecting aggregate ID or range keys
now invalidates the entire page in native, separated and fused decoding.
Integration also exposed loss of the receipt on empty pages. The reader
now retains the same clock on the page and every row, including a test
of an empty chunked response. Test-only borrow and lifetime errors were
corrected before integration.

## Verification

Rust and Cargo 1.94.1. All final commands exited 0 on the tested revision.
The matrix ran once per profile after the receipt fix.

~~~sh
export CARGO_NET_OFFLINE=true
export MARKETFORGE_B04_FIXTURES="$HOME/.local/share/marketforge/fixtures"
export MARKETFORGE_B04_DEPTH_RUN="$MARKETFORGE_B04_FIXTURES/b04-19d8a39d"
for mode in '' --release; do
    cargo test --frozen $mode -p marketforge-trade-recovery -p marketforge-admission -p marketforge-recovery --all-features
    cargo test --frozen $mode -p marketforge-trade-recovery --test native_replay -- --ignored
    cargo test --frozen $mode -p marketforge-live --features trade-recovery --test trade_recovery --test live_trades --test trade_consumers
    cargo test --frozen $mode -p marketforge-live --features admission,recovery --test admission --test recovery
    cargo run --frozen $mode -p marketforge-live --no-default-features
    cargo test --frozen $mode -p marketforge-http --test conformance
    cargo test --frozen $mode -p marketforge-exchanges --test inventory
    cargo test --frozen $mode -p marketforge-declarations --features exchanges --test consumer
    cargo test --frozen $mode -p marketforge-fixtures
    cargo test --frozen $mode -p marketforge-fixtures --bin marketforge-fixtures routes::tests
    cargo test --frozen $mode -p marketforge-trades
    cargo test --frozen $mode -p marketforge-trades --features normalize
    cargo run --frozen $mode -p marketforge-trades --features normalize --example replay -- "$MARKETFORGE_B04_FIXTURES"
    cargo test --frozen $mode -p marketforge-live --features normalize --test normalize --test trades
done
~~~

| Per profile | Passed | Failed | Left ignored |
|---|---:|---:|---:|
| Trade recovery, admission, depth recovery, explicit archive replay | 19 + 19 + 23 + 2 | 0 | 0 |
| Live trade recovery, trades, consumers, admission and depth recovery | 5 + 22 + 1 + 2 | 0 | 1 |
| HTTP, exchange inventory, declarations and fixtures | 9 + 6 + 1 + 15 | 0 | 0 |
| Trade parsing and normalization, Live consumers | 23 + 2 | 0 | 0 |
| Distinct cases | 149 | 0 | 1 |

The 164 passing executions per profile include 12 parser cases run under
both configurations and three route tests repeated by the binary filter.
The two opt-in replay tests passed explicitly. The existing
`generated::differential` remained ignored because it requires a C06
Builder artifact outside this assignment. Empty doctest selections add
no coverage. Disabled Live printed its offline startup message.

C03 verified 770 trades in 29 binary messages, 146 text messages and 27
pages, plus one rejection. In each profile, for each of the five B04 runs,
`cargo run --frozen -q $mode -p marketforge-fixtures -- replay "$run"`
wrote to a temporary file. `cmp` matched every adjacent saved audit byte
for byte across 365 attempts. The original archive remained read-only.
The trade index SHA-256 was
`6078157b665e3ca2671b417c865fb76016ec43f551bde3531b1482553af7ed6c`
and the selected matrix SHA-256 was
`a1524d197511cb48c1cd59c4dbcd01447f19ef588bc557d07afac81d16bdd935`.

~~~sh
cargo fmt --check -p marketforge-live -p marketforge-trade-recovery -p marketforge-admission -p marketforge-trades
cargo clippy --frozen --all-targets --no-deps -p marketforge-admission --all-features -- -D warnings
cargo clippy --frozen --all-targets --no-deps -p marketforge-trades --features normalize -- -D warnings
cargo clippy --frozen --all-targets --no-deps -p marketforge-trade-recovery -p marketforge-live --features trade-recovery -- -D warnings
cargo clippy --frozen --no-deps -p marketforge-live --no-default-features -- -D warnings
cargo check --frozen -p marketforge-live --features trade-recovery,recovery,admission
cargo check --frozen -p marketforge-admission --no-default-features
RUSTDOCFLAGS="-D warnings" cargo doc --frozen --no-deps -p marketforge-trade-recovery
cargo tree --frozen -p marketforge-live --edges normal,build --prefix none
(cd docs && .venv/bin/zensical build --clean --strict)
python3 docs/check_links.py
git diff --cached --check
~~~

Compared trees with the execution baseline. Default, `--no-default-features`,
`--features live-trades` and `--features recovery` matched byte for byte.
Both disabled graphs contain Live alone. With `--features trade-recovery`
the package set stayed identical. Serde and serde_json are direct dependencies
for typed venue errors. Fixture tooling, Engine, depth, books and depth
recovery stay outside the normal/build graph. The two focused commands
in the component guide passed again with 19 and 5 portable tests. The
strict site build passed and the link checker validated 159 HTML pages.

## Limits and attachment

No blocker remains for the offline scope. Native C08 still requires the
missing contracts above and separately authorized verification of correlated
history and live observations. E04 and F-stage status remain unchanged.
No external acquisition, credentials, database, deployment, push or
documentation publication was involved.

The ignored local `CHANGES.diff` contains the 15 implementation files
from the execution baseline through the tested revision, excluding this
report. Git generated it with full indexes and five context lines.
Forward and reverse application in a temporary index reproduced both
trees. Reverse checks passed against the implementation index and worktree.
SHA-256 `0dc99aa58139c8e2277974323871b35d48eaf245197c71b5f36e51b5e803c360`.
This is the initial Batch 16 implementation. No revision attachment applies.
