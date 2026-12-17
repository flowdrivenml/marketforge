# C08.1 offline recovery result

Completed on local `main` with `tasks` execute, `testing` standard, `git`
local and `documentation` development. The acquisition loop, gate and
consumer were developed together. A focused blocking-issue check was
performed. No separate audit or independent review was requested.

## Revisions and scope

| Item | Revision or evidence |
| --- | --- |
| Requested ancestor | `be4b2185d4570e6110a79c954a09eefb9ae1ab76` |
| Actual clean starting revision | `24f25ecebbdf6f3d795078df1a543dd84b974c40` |
| Implemented, tested and integrated on main | `931a44794d3d3c7e3e0f1e24d85536467cfe2aed` |
| Verified implementation tree | `3caef37521e3d8c4cd4f7a9e900e58626ecba53d` |
| Supplied patch SHA-256 | `e3f69b8f5ec67e0e49cdc0b28003ad07eca0d3c6b0abaf6f1d588cb5576f54db` |

Ancestry and the intervening documentation and publishing changes were
checked before applying the [assignment](README.md) and [fixture](cases.json).
The fixture is tracked explicitly under the repository's general JSON ignore
rule. No orchestration changes, external acquisition, credentials, database,
push, deployment or documentation publication were involved.

## Implementation and evidence

- The separate [Workshop component](../../../workshop/components/trade-recovery/README.md)
  uses B02, the SDK transport contract and C03 exact individual trades.
  The [Live adapter](../../../engine/src/live/trade_recovery.rs) selects
  one typed subscription. Its [loopback test](../../../engine/src/live/tests/trade_recovery.rs)
  receives a live suffix while HTTP is pending. Even a matching history
  leaves the native C07 gate suspended at ID 100.
- Only a unit-test binding can attest one common consecutive domain.
  [All 15 vectors](../../../workshop/components/trade-recovery/src/tests.rs)
  used actual loopback pages and raw trade decoding. Four delivered unique
  ordered batches. Eleven refused delivery, including missing first,
  interior or trigger history, a suffix gap and conflicting content.
  Overlap uses exact financial values and preserves the first receipt.
- The owner retains the trigger and tail across cancelled or refused
  attempts. Recovery stages C07 on a clone and commits after synchronous
  all-or-nothing delivery. The retry test delivered IDs 101–104 once,
  suppressed the repeated 104 and accepted 105. An invalid or lost tail
  blocks retry. Tests also cover stale attempts and generations, binding,
  granularity, HTTP errors, malformed final data, deadline and capacity.
- A focused regression initially failed with exit 101. A matching first
  page followed by a promised empty page incorrectly published. Requiring
  cursor progress on every follow-up fixed
  `promised_follow_up_page_must_advance_even_after_matching_trigger`.
  The loopback-only `X-MarketForge-More` marker states whether another
  scripted page follows. It carries no native financial authority.

Design references at the starting revision were
`.agents/design/live/recovery/recovery.md` §§1–4, 6–8,
`.agents/design/live/integrity/trade-liquidation-integrity.md` §§3–5, 7–10,
`.agents/design/live/networking/rest-acquisition.md` §§2–6,
`.agents/design/live/infrastructure/bootstrap-lifecycle.md` §2 and
`.agents/design/workshop/components/DESIGN.md` §§4, 7, 17.

## Verification

Rust and Cargo 1.94.1. All final commands below exited 0.
The test matrix ran once in debug and once with `--release`.
Both profiles used the existing local B04 fixtures.

~~~sh
export CARGO_NET_OFFLINE=true
export MARKETFORGE_B04_FIXTURES="$HOME/.local/share/marketforge/fixtures"
export MARKETFORGE_B04_DEPTH_RUN="$MARKETFORGE_B04_FIXTURES/b04-19d8a39d"
for mode in '' --release; do
    cargo test --frozen $mode -p marketforge-trade-recovery -p marketforge-admission -p marketforge-recovery --all-features
    cargo test --frozen $mode -p marketforge-live --features trade-recovery --test trade_recovery --test live_trades --test trade_consumers
    cargo test --frozen $mode -p marketforge-live --features admission,recovery --test admission --test recovery
    cargo run --frozen $mode -p marketforge-live --no-default-features
done
~~~

| Per profile | Passed | Failed | Ignored |
| --- | ---: | ---: | ---: |
| Historical recovery, admission and depth recovery | 11 + 19 + 23 | 0 | 0 |
| Live trade recovery, trades and consumers | 1 + 22 + 1 | 0 | 1 |
| Live admission and depth recovery | 2 | 0 | 0 |
| Total | 79 | 0 | 1 |

The existing `generated::differential` requires a C06 builder artifact and
was ignored in each profile. The three component doctest targets selected
zero tests. Disabled Live printed its offline startup message in both
profiles. The two focused commands in the component README passed again
on the implementation commit with 11 and 1 tests.

~~~sh
cargo fmt --check -p marketforge-live -p marketforge-trade-recovery -p marketforge-admission
cargo clippy --frozen --all-targets --no-deps -p marketforge-admission --all-features -- -D warnings
cargo clippy --frozen --all-targets --no-deps -p marketforge-trade-recovery -p marketforge-live --features trade-recovery -- -D warnings
cargo clippy --frozen --no-deps -p marketforge-live --no-default-features -- -D warnings
cargo check --frozen -p marketforge-live --features trade-recovery,recovery,admission
cargo check --frozen -p marketforge-admission --no-default-features
cargo tree --frozen -p marketforge-live --edges normal --prefix none
(cd docs && .venv/bin/zensical build --clean --strict)
python3 docs/check_links.py
git diff --cached --check
~~~

The tree command also ran with `--no-default-features` and separately
with `--features live-trades`, `--features recovery` and
`--features trade-recovery`. Default, ordinary trades and depth recovery
matched saved pre-change trees byte for byte. Disabled Live had no normal
dependencies. Trade recovery included HTTP, trades and admission and
excluded depth, books, depth recovery, observations and Engine. This check
covers runtime dependencies. Existing Live development dependencies still
include book analytics. The strict documentation build was clean and the
link checker validated 159 HTML pages. Local README targets were checked.

## Limits and attachment

Native C08 still requires independently established identity equivalence,
ordering, pagination completeness and access and rate-limit contracts for
the selected instrument and granularity. No current venue availability,
durable delivery or performance claim follows from these tests. E04 and
F-stage status remain unchanged.

`CHANGES.diff` is the ignored local full-index diff from the actual start
to the implementation commit, excluding this report. Applying it to a
temporary index at the starting revision reproduced the verified tree.
Reverse checks passed against the index and working tree. Its SHA-256 is
`f67b39149cd9add2a1739fd110c2df79b5a16eef060ab2795ed49575956e9b21`.
This is the initial implementation, with no revision diff.
