# Contract verification

Use ordinary Rust tests and the implementation's construction adapter.
The [shared cases](src/lib.rs) exercise SDK interfaces. Enable only
the transport feature needed by a test. Keep backend-specific
failures, resource limits and initialization checks beside the component.

## Requirement index

These revision 1 guarantees are scoped to the listed cases. The case ID
includes the package, target and Rust test name. Pin the suite and fixture
content at the tested source revision. Rows are independent. An exact match
for one row establishes no result for another.

| Requirement | Contract | Case in the corresponding component or Live | Scope and oracle |
|---|---|---|---|
| B01.1 | websocket.transport | transport / ordered_fragments_and_controls | Ordered bytes across fragments and Ping on an ephemeral peer |
| B01.2 | websocket.transport | transport / size_limits_reject_complete_and_fragmented_input | Local frame and message capacities |
| B01.3 | websocket.transport | transport / idle_receive_can_yield_to_send_and_resume_in_order | Interrupted receive preserves the socket and unread data |
| B01.3 | websocket.transport | SDK composition / transport_ownership | Rust accepts release of the borrow and rejects overlapping operations with E0499 |
| B02.1 | http.transport | conformance / exact_bytes_status_and_reuse_without_redirect_or_transform | A loopback peer sees the exact attempts and returns encoded bytes |
| B02.2 | http.transport | conformance / size_and_framing_failures_retire_the_socket_without_replay | Rejected bodies retire the connection |
| B03.1 | exchanges.websocket | inventory / all_variants_round_trip_without_substitution, binary_families_require_the_documented_schema | Catalog keys and documented exclusions only |
| B04.1 | subscription.requests | protocol / every_catalog_variant_can_prepare_a_request | Fixed subscription preparation against the pinned catalog |
| B04.2 | subscription.acknowledgments | protocol / independent_absolute_deadlines_and_replacement | Scripted confirmation windows and generation changes |
| B04.2, B04.3 | subscription.classify | protocol / bitget_product_wide_and_filtered_liquidations | Product-only replies, ambiguous plans, per-record symbol validation |
| B04.3 | subscription.classify | frames / all four cases | Borrowed JSON envelopes, exact numbers and native headers |
| B04.3 | subscription.classify | Live subscription / dedicated_and_multiplexed | Ordered per-row identity on synthetic Bybit frames |
| B04.3 | subscription.classify | sbe / gate_tickers_preserve_multiple_subscription_identities, bitget_mixed_controls_and_trade_records | Ordered identifiers and borrowed record boundaries. All four SBE cases check root timestamps and exponent availability against synthetic XML layouts |
| B05.1 | heartbeat | periodic_public_probes_match_exact_controls | Specification-derived requests and matched responses |
| B05.2 | heartbeat | expiry_has_priority_and_is_terminal | Deterministic absolute clock and timeout priority |
| B04.2, B04.3, B05.2 | Live composition | protocols / independent_deadlines_and_shared_frames | Bitget text controls, JSON and SBE observations, partial acceptance and independent expiry |
| B04.2, B05.2 | WebSocket | marketforge-websocket / tests::acknowledgment_expiry_during_heartbeat_backpressure | Acknowledgment expires during a partial write on a bounded duplex stream |
| C01.1 | numerical.decode | conformance package cents / signed_fixed_cents | Synthetic hand-calculated cents for signed scale two. See [other numerical guarantees](../components/numerical/README.md). |
| BAR.1, BAR.2 | spectra.trade_bars | declarations example registry / financial::cases::{close, order} | Exact two-tick OHLC, volume, delta, notional and closing time. Decreasing time preserves the open bar. |
| PAPER.1 | execution.spot_paper | declarations example registry / financial::cases::{direct_fill, reprice_fill} | Same five local quotes. Direct spends 990 units. Reprice spends 1010 after cancellation. Both pay ten basis points. |
| PAPER.2 | execution.spot_paper | declarations example registry / financial::cases::{direct_lost, reprice_lost} | A lost placement retains all ten units of exposure even when the next quote offers the full quantity. |

Use the [financial verification workflow](../registry/README.md#inspect-financial-bindings)
to obtain individual evidence scopes for the bound configurations.

Run from the root after installing locked dependencies.

```sh
cargo test --locked -p marketforge-sdk --test composition
cargo test --locked -p marketforge-conformance -p marketforge-numerical -p marketforge-websocket -p marketforge-http --all-features
cargo test --locked -p marketforge-exchanges -p marketforge-heartbeat -p marketforge-subscription -p marketforge-live --all-features
```

Compiler diagnostics depend on the toolchain. Inspect the error and the
positive control before approving any snapshot change. A missing test or
broken toolchain supplies no passing evidence. Use the [public fixture runner](../fixtures/README.md) separately for
authentic captures. These cases cannot establish native support.

## Simulated account boundaries

Run `cargo test --locked -p marketforge-conformance --features http --test execution`.
The [development cases](tests/execution.rs) exercise G01 session fencing and G02.3 account isolation with a scripted [wallet delta](https://bybit-exchange.github.io/docs/v5/websocket/private/wallet). A loopback GET demonstrates uncertain transmission. A separate scripted acknowledgment and [execution](https://bybit-exchange.github.io/docs/v5/websocket/private/execution) establish distinct request and fill facts. No credential lookup, order operation or native verification occurs.

## Synthetic perpetual admission

Run `cargo test --locked -p marketforge-conformance --test g08_admission`
and repeat with `--release`. The [test](tests/g08_admission.rs) reads the
[pinned SYN fixture](../../.agents/tasks/13-hyperliquid-testnet-integration/fixture.json).
It exercises the existing decimal and fixed-tick decoders. The test-local
rules require the complete synthetic scope, distinguish integer prices
from precision-limited fractional prices and check minimum notional
separately. An unrepresentable coefficient or product fails admission.
The [independent replay](../../.agents/tasks/13-hyperliquid-testnet-integration/check_fixture.py)
checks the source digest and lifecycle transitions. No venue variant,
adapter, exchange listing or native execution support follows from this test.

## Evidence

[Scope](evidence.py) identifies one case, requirement, fixture, candidate
revision, typed settings, dependencies and environment. Use a digest or
immutable external reference for large inputs. Keep confidential values
out of evidence. Append a fresh result for each run. Prior results remain
historical when any scope input changes. Distinguish failed assertions,
unverified requirements, inapplicable cases and execution errors.
Database errors propagate separately. The [Registry](../registry/README.md) can associate existing evidence
with an immutable binding. Recording alone grants no promotion.

The [database integration test](test_evidence.py) uses the Forge testing
guard and rolls back test rows and pending Workshop DDL. It requires the
existing testing database and test credentials. Run explicitly.

```sh
python -m pytest -c forge/pyproject.toml workshop/conformance/test_evidence.py
```

The [worked example](../benchmarking/verify_cents.py) emits only C01.1
evidence for the declared fixed-point configuration. Its verification
build identifies the release test executable and numerical library by
SHA-256, with Cargo profile, features and a digest of common settings.
The [benchmark](../benchmarking/README.md) records its build separately.
Other cases above
remain ordinary tests until explicitly recorded with their own scopes.

## Book cases

Enable the development-only `books` feature. Run
`cargo test --locked -p marketforge-conformance --features books --test books`
and `cargo test --locked -p marketforge-sdk --test depth`. The latter checks
narrow access and rejects unsupported capabilities and overlapping borrows.

| Revision 1 cases | Requirement and independent expectation |
|---|---|
| D06.1 replacement | D01.3 and D01.4 distinguish clear, nonempty and empty images |
| D06.2 traversal | D01.4 and D01.5 preserve exact reads, order and complete windows |
| D06.3 bounded | D01.2–4 distinguish known absence from an unknown delta baseline |
| D06.4 rejection | D01.1–3 preserve both sides, coverage and sequence on late failure |
| D06.5 preflight | D01.1–5 apply a fixed full image, absolute updates and signed deltas |
| D06.6 policy tests | Effective changes in source order, unchanged and rejected rows excluded |
| D06.7 physical_limits_and_final_occupancy | Per-side capacity at commit and atomic rejection outside the dense span |
| D06.8 permuted_grid | Independent 129-slot oracle after each step across both bitmap word boundaries |
| D06.9 counts | Optional count-only edits, zero deltas and late rejection with retained metadata |

The [shared cases](src/books.rs) use a synthetic whole-unit base context.
The [bindings](tests/books.rs) exercise tree, linear and bitmap dense,
linear and binary vector stores with emission off and on. They compare
full images and absolute updates with unchanged Shared BookStore under
uncapped historical limits. Relative results use hand-computed expectations.
A preflight pass alone cannot verify another numerical type, setting or build.

[CatalogVerification](catalog.py) runs the two required B03.1 inventory
cases independently of Registry contents and supplies exact scopes for
the [trade plan](../builder/README.md). The verification target is the
release inventory test. The tests cover the compiled catalog, including
schema exclusions. They do not contact an exchange.
Each returned scope owns a separate copy of the checked build profile.
Changes to nested catalog sources also invalidate the run.

## Archive checked composition attempts

Create the suite session with `recording=True`. After a successful
verification call, archive its new observations using a guarded
PostgreSQL connection to the migrated Conformance schema.

Restart Python after editing a loaded verification adapter, peer or
helper. Each exact suite checks its imported sources before accepting
observations. A changed harness has a different scope. The previous
receipts stay available for inspection.

```python
from workshop.conformance.history import read_attempt
from workshop.conformance.recovery_cases import Session
from workshop.builder.recovery_verification import complete

session = Session(recording=True)
coverage = await complete(direct, prefix, session)
receipts = await session.archive_next(connection)
attempts = [await read_attempt(connection, receipt) for receipt in receipts]
```

Each call drains the oldest pending nonempty publication in peer order.
After draining, a warm lookup yields an empty tuple. A forced retry
produces a separate attempt even when the session retains a prior failed
verdict. Storage failure leaves the checked publication pending. If the acknowledgment is lost
after commit, retry `archive_next` on the same live session and store.
It returns the original ordered receipts after checking existing content.
A conflicting row aborts delivery. Pending delivery identities live in
the recording session. An outer transaction owns its final commit. Keep the receipt with the case evidence
for subsequent readback. Its checksum binds the UUID, scope, outcome and
detail. The detail carries the batch UUID, position and observation time.
New receipt IDs derive from the batch UUID and row position. Older
random UUIDs remain readable. Concurrent completion calls on the same
session check for missing work in turn.
The scope retains the case's exact assessment and recipe references,
which identify the original bindings, toolchain and dependency graph.
Historical reads have no effect on a fresh session or Registry eligibility.

### Inspect receipts for a current shared trio

Use the Builder inspection entry with a freshly resolved shared-trio
plan and up to 256 distinct receipts from checked publications.

```python
from workshop.builder.shared_trio_history import inspect

report = await inspect(plan, connection, receipts, profile="release")
for obligation in report.obligations:
    for attempt in obligation.attempts:
        print(obligation.case.name, attempt.receipt.id,
              attempt.observation.outcome, attempt.observation.observed_ns)
```

Obligations follow suite order. Attempts under each obligation and the
valid receipts in `report.outside` follow supplied order. An empty
attempt list means that the supplied set lacks a match. Missing records
or a broken receipt raise an error. Inspection rechecks current inputs
after reading the records. It can prepare a local build and starts zero
peers. A new verification session still requires its own observations.

For other exact suites, use the matching function from
`workshop.builder.composition_history`. Pass the current selection
followed by the archive connection and ordered receipt tuple.

| Inspector | Selection |
|---|---|
| `inspect_paired` | Paired depth decision |
| `inspect_recovery` | Direct and prefix recovery plans, in order |
| `inspect_hybrid`, `inspect_trio`, `inspect_shared_trio` | Respective hybrid, dedicated-trio or shared-trio trade plan |
| `inspect_okx_pair` | [OKX spot trade pair](okx_pair_cases.py) with a shared or dedicated public feed, or dedicated public and business feeds in either order |
| `inspect_reconnect` | Reconstructed OKX native-v2 verification plan |

Each inspector derives its obligations twice through the ordinary
verification adapter with a fresh session. Historical matches retain
individual outcomes and times. Only observations checked in the live
session can satisfy that session's missing-only completion.


### Queued Bybit recovery comparison

Pass `queued=True` to recovery `verify`, `complete` or `inspect_recovery` for the
spot full-book direct inline control and queued prefix subject, in that order.
Both use publication cap two, HTTP weight two and generation one. The two
obligations are `reset` and `replacement_close`. The latter retires an
outstanding replacement GET when the WebSocket closes. Each obligation binds
the checked artifacts for both placements and the current recovery harness.
The default entry retains its inline-only scope. Supplied receipts are
read-only history. Only observations in the active session can suppress a run.
