# Simulated execution contracts

The [SDK](../../sdk/src/execution.rs) separates financial identities, intents, request results, order reports, executions and account observations. This component validates typed fields after a caller identifies their native meaning. The validator has no client, credentials, signing or submission capability. A separate local tracker owns order state. The offline paper owner composes both with a simulated account.

## Binding and scope

Currency codes follow [Shared Currency](../../../engine/src/shared/domain/instrument/currency.rs).
Use one or more uppercase ASCII letters or digits for terms, fees, balances and margins.

Bind one account, category, symbol and metadata revision with `Binding::new`. Derive `Terms` from trusted instrument data using [Shared instrument semantics](../../../engine/src/shared/domain/instrument/spec.rs). Change revision if any term changes. Keep expiry in Unix milliseconds and option strike, call or put, multiplier and settlement explicit. For futures, a linear multiplier is in base and an inverse multiplier in quote. A `Contract` carries the effective amount per contract, including any contract multiplier. No implicit size conversion occurs.

Supply the applicable tick and quantity step, plus a separate quote increment for spot market value. Resolve any price-dependent tick bands before binding. The validator assumes one applicable grid. Choose independent [exact decoders](../numerical/README.md) for price, quantity and each money field. Retain the decoder settings with their outputs. The grid check requires exact signed 64-bit counts of increments even with Decimal outputs. Nonzero orders and fills must be positive. Precision and range failure return errors.

## Documented candidates

The following subset uses V5 documentation checked on 2026-12-14. All cases are synthetic. Account permissions, instruments, regional availability and acceptance in each environment remain **unverified**. Resolve current native terms before relying on any category. The projection deliberately omits hedge mode, margin borrowing, conditional orders, risk checks, minimum notional, maximum size, option IV and alternative price conventions.

| Environment and profile | Native size and execution restrictions |
| --- | --- |
| [Bybit Demo](https://bybit-exchange.github.io/docs/v5/demo) and [Bybit Testnet](https://bybit-exchange.github.io/docs/v5/guide), Unified one-way | [Spot](https://bybit-exchange.github.io/docs/v5/order/create-order) limits in base, market in base or quote via explicit `marketUnit`. Market follows IOC semantics. No spot reduce-only. Demo has no WS Trade. |
| Both Bybit profiles, [perpetual and expiry](https://www.bybit.com/en/help-center/article/Order-Cost-USDT-Contract) | Linear base size, inverse USD size with coin settlement. [Option](https://www.bybit.com/en/help-center/article/Bybit-Option-Fees-Explained) underlying size and USDT settlement. This profile selects priced option limits only and requires `orderLinkId`. Uniqueness is a caller obligation. |
| [OKX Demo](https://www.okx.com/docs-v5/en/#overview-demo-trading-services), [Spot and Futures modes](https://www.okx.com/docs-v5/en/#order-book-trading-trade-post-place-order) | Cash spot. Spot mode admits option buys in cash and excludes swaps and futures. Futures mode uses cross for derivatives. |
| OKX Demo, multi-currency and portfolio margin | Cross spot and derivatives. Spot limits in base, spot market in explicit `tgtCcy` with optional `banAmend`. Linear and inverse SWAP and FUTURES and [coin-settled options](https://www.okx.com/help/whats-options-trading) use contracts. Only native option `px` limits. Net reduce-only restricted to SWAP and FUTURES in Futures or multi-currency mode. |

The linear profile limits matching quote and settlement currencies to USDT and [USDC](https://www.bybit.com/help-center/article/USDC-Contract-FAQ). For [OKX USD-margined products](https://www.okx.com/en-gb/help/faq-on-usd-margined-futures-contracts) it also admits USD quotes settled in USDC or USDG. A permitted pair alone establishes no listing or regional availability.

The two intent types preserve separate parameter sets. Price-bearing orders support GTC, IOC, FOK and post-only. `validate` checks the selected subset without transmission. Exchange identification, account mode, numerical settings and membership in the instrument catalogue are externally supplied. Validation cannot prove listing, uniqueness or entitlement.

## Interpreting observations

Keep Bybit envelope milliseconds separate from OKX gateway microseconds and optional item milliseconds. The validator rejects success codes on failure items and preserves ambiguous results as unresolved. An empty item list establishes no individual outcomes.

- [Bybit batch replies](https://bybit-exchange.github.io/docs/v5/order/batch-place) can contain item errors under `retCode=0`. Treat [timeouts](https://bybit-exchange.github.io/docs/v5/error) `10000`, `170007`, `170146`, `170147` and `170310` as unresolved on both Demo and Testnet. This applies to the envelope and each item independently.
- [OKX batch replies](https://www.okx.com/docs-v5/en/#order-book-trading-trade-ws-place-multiple-orders) use `0` for success, `2` for partial success and other nonzero codes for failure. Reject definitive refusals under success and acknowledgments under failure. Partial success conflicts with an entirely acknowledged or entirely rejected list. An unresolved row supplies neither fact.
- [OKX errors](https://www.okx.com/docs-v5/en/#error-code-rest-api) explicitly leave outcomes `50004` and `51149` indeterminate. The validator also conservatively treats request timeout `51054` as unresolved. Code `51412` has conflicting cancellation descriptions, so the caller must distinguish a timeout from an explicit refusal using independent context. RFQ and balance-conversion errors are outside this order profile.

- A [transport failure](../../sdk/src/lib.rs) never supplies a financial rejection. `check_reply` checks the expected request, generation, environment, account and item shape. Return success means correlation and well-formed fields. Retain the envelope code and each classified result, including unresolved native timeouts. Review the [OKX batch response](https://www.okx.com/docs-v5/en/#order-book-trading-trade-post-place-multiple-orders) per item. Never infer a fill from acknowledgment.
- Financial identities survive connection changes. Keep the category with the symbol even if two markets share a ticker. Preserve message order, text IDs, repeated [Bybit order reports](https://bybit-exchange.github.io/docs/v5/websocket/private/order) and separate [executions](https://bybit-exchange.github.io/docs/v5/websocket/private/execution). A [filled OKX report](https://www.okx.com/docs-v5/en/#order-book-trading-trade-ws-order-channel) can lack an identified last execution. Keep cumulative quantity separate from incremental fills. Spot fills use base units even after a quote-sized request. Supply only per-fill fees with their native sign and independently expected asset.
- A [Bybit wallet](https://bybit-exchange.github.io/docs/v5/websocket/private/wallet) subscription supplies no opening snapshot. Preserve absent, explicitly unchanged and zero fields. Treat [Bybit position](https://bybit-exchange.github.io/docs/v5/websocket/private/position) size as a magnitude with direction, using Net exactly when the explicit size is zero. Preserve absent and unchanged sizes. [OKX net positions](https://www.okx.com/docs-v5/en/#trading-account-websocket) retain signed size. Account-level margin carries its own reporting currency. Never deduce missing balances from an update.

## Local verification

[Contract cases](tests/contract.rs) cover G02.1 identity and the product matrix, G02.2 numerical and fill semantics and G02.3 request and account boundaries. [Compile probes](../../sdk/tests/execution.rs) verify type separation. The [wallet example](examples/account.rs) consumes a sparse update without authentication or order tracking.

~~~sh
cargo test --locked -p marketforge-execution -p marketforge-sdk
cargo run --locked -p marketforge-execution --example account
cargo tree --locked -p marketforge-execution -e normal,build
~~~

## Local order lifecycle

[Lifecycle](src/lifecycle/mod.rs) is a synchronous, in-memory G04 owner.
Use one long-lived `Scope` for the whole physical connection lineage,
including replacements. Prepare validated actions with G03. Allocate a
tracker for each placement slot, reserve **every** item and keep its
`Attempt` before dispatch. Abort the batch if any reservation fails.
Later changes use that same order owner and the slot in the **new** batch.
Keep the selected target and action together. Route by the retained
capability, never by a client ID alone. The local
[adapter](../connectivity/auth/src/tracked.rs) demonstrates this boundary.

The caller assigns unique physical owners and namespaces. Do not reuse
them across independent scopes. Advance the generation on reconnect or
allocate a greater physical ID on replacement. Bind only the request ID
actually returned, including its original namespace and generation.
A cancelled write can consume a serial without returning it. Record
transmission uncertainty with the reserved attempt and leave the ID absent.
An ID-free reply requires independent, direct correlation by the calling
adapter. Never pass an uncorrelated socket reply.

The execution component selects account, order and clock policies
exhaustively for Bybit Demo, Bybit Testnet and OKX Demo. G03 classifies
native responses, including ambiguous cancellation outcomes. G04 checks
the clock family before assigning a receipt ordinal or opening a dispute.
A reversed OKX interval, an unexpected Bybit item timestamp or an explicit
envelope or item timeout cannot substantiate a definitive decision.
The Bybit service interruptions `10016` and `10019` also require
independent lookup. G02, G03 and G04 share this classification.
Explicit item and envelope codes must agree with the decision. A
nonzero Bybit envelope cannot acknowledge an item. OKX mixed batches
are checked per item at receipt admission and as a group in G02.
Definitive numeric codes must use canonical signed integer spelling.
Whitespace or leading zeros cannot turn a service interruption into a
refusal. OKX envelope 51412 cannot supply a definitive decision.
An item carrying 51412 can establish refusal only for an attempted
cancellation under envelope 1 or 2. The G03 classifier must still prove
the native cancellation reason before handing off that item. An ambiguous
item remains unresolved and retains its lookup obligation.
Same-family unresolved receipts can preserve clock diagnostics without
binding the placement.

### Transition and reconciliation table

| Input | Change | Evidence still needed |
| --- | --- | --- |
| Reservation, then NotSent | Close this attempt without placing an order | A new action would require separate authorization |
| Written or uncertain, no reply | Retain intent, transmission and unresolved slot | Look up this exact action, including after a lost response |
| G03 classified item | Preserve envelope, item code, timing and decision. A uniquely acknowledged order ID can bind the placement | No status, changed terms or executions follow from an ACK |
| Independent placement association | Attach the venue ID to the proven submission. Enrich compatible client metadata | Preserve original reply and separate subsequent effect proof |
| Effective placement or amendment | Apply proven price and total fields at their respective revisions | Preserve partial progress. A remaining-size observation alone cannot supply total |
| Refused or ambiguous action | Retain earlier financial facts and terms | Resolve ambiguous effects independently, including ambiguous OKX 51412 |
| First absolute report | Accept an intermediate or terminal state without invented earlier events | Unidentified cumulative volume requires fill history |
| Active report | Advance compatible Live or PartiallyFilled state with nondecreasing cumulative size | No ordering from local or exchange wall time |
| Filled, Cancelled, PartiallyFilledCancelled or Rejected | Keep the exact terminal state and cumulative size. No reopening | A cancellation can leave unfilled quantity and zero executable quantity |
| Identified fill | Add a new compatible ID once, even before acknowledgment or after terminal status | An absent fee stays unknown until compatible evidence supplies the asset and signed amount |
| Duplicate, stale or contradictory observation | Keep the consistent view. Quarantine contradictions, ignore superseded state | Resolve disputes through a demonstrable authoritative cutover |
| Disconnect or gap | Fence callbacks and scans, retain orders, actions and executions | Reconnect alone resolves nothing. Inspect each action's lookup requirement and the separate order and execution gaps |

### Source agreement

Use a trusted adapter with independently known environment, account,
instrument, specification revision and venue order. `Source` names this
binding, the current physical owner and an externally proven revision.
Normalize to one ordered revision domain per fact. Reject incomparable
sources at the adapter and call `source_gap` when continuity is lost.
A source label, native timestamp, raw push, wallet update or omission
from open orders supplies no such proof. Local ordinals describe receipt
order. A lookup issued by the replacement owner can include older fills.

Use `report` for absolute order observations and `snapshot` for a complete
point record. Use `fill` for identified deltas. A history scan starts at
origin through an inclusive boundary, with contiguous zero-based pages
and an explicit complete last page. Keep its token through completion.
Restart supersedes the old scan. Staging remains isolated until the
last page agrees with the existing ledger and concurrent updates join
by execution ID. Interrupt abandoned scans. On failure inspect gaps and
request only the missing proofs outside this component. Never infer fees
or incremental sizes by subtracting reports. Quote-sized spot requests
can fill in base units. No residual is implied across incompatible units.

An older report is stale only when it could precede the accepted state.
An earlier terminal state followed by an active state, or an earlier
larger cumulative quantity, disputes that progression. Keep the accepted
report and require a compatible snapshot beyond both revisions.
Disputes about placement or either effective term fence derived
residuals. A price change alone cannot supersede a size proof. A field
tie between incompatible values exposes an order conflict and withholds
residuals. Keep the highest contested revision for each supplied field.
At that revision an unambiguous matching witness can settle the tie
with a strictly newer confirmation. A witness effective before the
dispute cannot settle it, even with a later confirmation. An independently
proven later change can supersede the disputed field. If reconstruction
moves the winner below the dispute, withhold authority again. A denial
still requires its own resolution while it contributes to a current field.

For example, consider two different totals at revision 5. One witness
is then backdated to 2. A third total effective at 3 and confirmed at 6
cannot resolve what took effect at 5. Publishing the third total would
disagree with delivering the revision 2 evidence first. Wait for proof
covering the disputed revision or an independent later total. If the
rejected amendment also specified a price, the same protection applies
to that price even after an independent size update.

A quantity below identified fills can veto a change whose price would
otherwise win. Preserve that price revision too. If the proposed price
agrees with the current undisputed winner, that exact witness remains
usable. Replacing or backdating it rechecks the veto. This prevents a
delayed intermediate price from becoming actionable merely because it
arrived after a rejected quantity. A competing claim between the winning
price and a later agreeing veto revokes the agreement even if the latest
contested revision does not move. A newer price can itself move earlier,
so retain a veto even while its price loses. A failed reconstruction
against identified fills or a cumulative report also bounds the possible
effective date. A valid positive observation after a refusal or a client
dispute can contest supplied fields before any accepted proof exists.
The invalid client observation itself cannot establish an effect.

For comparable proofs of an applied action, use the earliest admitted
revision for field precedence and retain the latest confirmation on the
action. A refresh never reapplies old terms. An earlier proof can expose
a different winner or a prior unresolved tie. Recompute the winning terms
together. Reject an incompatible tie or a total inconsistent with unit,
identified fills or the accepted report. Keep the prior terms and require
resolution on the action. An earlier observation cannot clear an active
denial or reinstate a previously rejected effect. A contrary association
after refusal requires a fresh decision on the placement.

A positive amendment rejected at an equal-revision tie is not an
effective date. A later successful lookup may establish the effect
without dating it. A valid older positive received during a dispute
can widen the interval even before the competing witness arrives. It
does not adjudicate the dispute. Neither a denial nor an invalid client
creates a timing bound. A subsequent challenged revision, a strictly
intervening witness or an independently confirmed competitor at the
lower bound makes precedence uncertain. In this case
the view retains candidate terms for diagnosis, exposes an order conflict
and withholds residual authority. Reconfirming the same attempt cannot
order these actions. An independent newer replacement can supersede the
affected field. Rebuild the same checks on earlier evidence. This
conservative policy can withhold authority in a delivery order where
another order retained an undisputed earlier proof.

A disputed fee requires explicit matching history for that execution.
Omission cannot certify an earlier amount. If two rows in one staged
scan conflict, neither is committed. Record both financial identities
for replay across the history and live paths within the rejection limit.
Before discarding a walk with overlapping live mutations, compare all
conflicting execution IDs, including those after the first failed join.
A failed client check on the bound order cannot erase a contradictory
fee. A replacement must cover both sides of any known fee dispute.
A stale replacement leaves its predecessor intact.

A client-only refusal is scoped to the supplied client. A financial
contradiction against staged or committed evidence survives omission
of the optional client ID. Check both identities even when a replay
disagrees with a subsequently bound client. Check an existing ID against
its prior row and exclusion boundary without counting its quantity again.
For a new ID, check coverage and the committed sum plus the incoming
quantity even when the supplied client already disagrees. Include
distinct staged IDs on this rejection path. If an ID has conflicting
quantities, check the larger prospective contribution once. A smaller
replacement cannot erase a previous excess. Preserve rejected forms
for all newly implicated IDs plus any independently conflicting staged
row for a committed ID. A compatible committed overlap does not become
rejected just because another row exceeds the total.

A decoded row can prove an excess even if staging or overlap capacity
prevents insertion. Preserve the capacity error and independently require
a newer recovery boundary for the financial dispute. At the exact total,
a capacity failure alone does not disqualify compatible fee enrichment.
A page rejected before decoding supplies no per-row evidence.

Apply the same quantity check when discarding an unfinished history
walk, including on late client binding, a missing member or interruption.
Use the maximum observed quantity per ID across live, staged and
incoming rows as a conservative bound on a failed join. That bound
can invalidate a replay but supplies no new execution. Reject stale
replacements before consuming a disputed walk.

If another row supplies the disputed client, preserve any independent
financial conflict on the affected ID, including clientless observations.
If the joined quantity exceeds the order limit, quarantine the observed
forms of every new history ID. Rows already committed on the live side
retain their original identity. Increasing an order total later does
not authorize a rejected fill to backdate membership or add a fee.
An inexact residual exposes an overflow gap. Terminal orders still
have zero executable quantity.

A complete history boundary proves absence for executions omitted at
that revision. Each retained fill tracks the last such exclusion as well
as its earliest proven presence. A later inclusive scan cannot erase
that lower bound. Check it before adding a fee or accepting a duplicate.
Contradictory client metadata on the bound order invalidates the affected
fact and interrupts execution recovery when it concerns the ledger.

Use a single comparable financial revision domain per fact. A report
and snapshot can carry the same rejected observation. Likewise, a history
row and a live fill share a rejection identity only at the same financial
revision. For this interface the scan boundary supplies the row revision.
Do not project a native event onto that boundary without proof. Validate
scope and client compatibility before comparing financial payloads.
Compatible client enrichment does not create a new execution. Overlap
capacity applies to new fills and actual fee enrichment. An adjudicated
conflict still returns an error without interrupting an unrelated scan.

### Capacity and lifetime

Choose limits before use. One tracker admits one placement. The default
reserves 32 action slots and indexes up to 32 request IDs, 128 execution
IDs and at most one fee asset per fill. A scan adds a second ledger of
the configured fill capacity. Staging admits up to 128 distinct fills
by default and at most 16 concurrent changes during the scan. Metadata
copied into `Text` occupies 96 payload bytes and one length byte per
field. Numerical values are fixed-size exact decimals. Binding strings
remain borrowed. Map backing includes implementation-specific spare
buckets and control bytes. Each ledger also reserves one inline key per
fill for deterministic recovery traversal. Inspect high-water counts and the measured
backing for the selected toolchain. Bound the number of simultaneous
owners in the caller.

Each attempt has a preallocated proof slot. The tracker counts disputed
contributors separately for price and total. Each field retains one
maximum contested revision and whether its current witness has settled
that revision. All lower revisions remain fenced by the maximum. No
historical list or allocation is required for this comparison.
Ordinary updates, replacement and residual checks use direct indexing. Only a strictly
earlier admissible proof of an already applied term requires a pass over
the bounded attempt slots. That pass uses constant scratch space and
does not scan the execution ledger.

Each ledger entry records whether a bare row, a bare row with client
or a fee-bearing row with client was observed. This preserves exact
variants after enrichment without storing another copy of the trade.
A conflicting client can implicate several execution IDs. Only the
failed scan is traversed to collect those claims. Compare explicit fees
even on a failed join or capacity refusal.

A tracker remembers exact rejected facts in a keyed in-memory set.
Replays still return errors but leave reconciled authority intact.
Changed payloads and revisions are separate observations. Reserve entries
on conflict up to attempts + fills + 1 and track disputed fees separately
up to the fill limit. Never evict. Reserve all distinct claims from
one rejected comparison together. If the set cannot retain a group,
preserve existing entries and fence unknown live fills at or below
the highest unindexed rejection revision. This can reject unrelated
older evidence. Require later authoritative history for recovery.
Unrepresentable observations continue to fence on every arrival. Failure to retain a required
fee key blocks further coverage on this owner. Only a fresh owner with
independent proof can then restore coverage.

Retain the entire tracker, including terminal records and deduplication
keys, until shutdown. There is no automatic eviction, retry, durable journal,
history client or restart authority. After losing proof, fence the former
namespace and require fresh authoritative association and coverage.
Native order history and venue acceptance remain unverified.

### Measuring the owner

Run the two [auth examples](../connectivity/auth/examples/) separately
with `cargo run --locked --release -p marketforge-auth --features orders
--example classify` and `--example lifecycle`. Pin one CPU and repeat
three times without competing workloads. Each case warms 512 iterations
then measures 8192 operations with a monotonic clock and thread-local
allocation meter. The control classifies the same prepared Bybit Testnet
spot reply with 12-byte client and venue IDs. Tracking includes owner
construction, reservation, transmission, classification, reply and drop.
Steady-state cases exclude setup, use 12-byte execution IDs and seed
8 or 120 of 128 fills. A scan includes allocation, pages of eight and
final join. Refusal uses four occupied attempt slots. Latencies are ns.
Throughput includes clock and sample recording. Heap traffic counts
requested bytes, excluding allocator metadata, stack and resident pages.

The reconstruction case fills four or 32 attempt slots with one placement
and applied amendments. Each timed observation moves the latest winner
one revision earlier while keeping it ahead of all other witnesses.
The sample includes rebuilding both terms and reading the view. Setup
is outside the interval. Reserve one additional unused slot. After timing,
a different total at the expected final effective revision must conflict.
This catches an implementation that ignores every earlier proof while
preserving the latest confirmation. This measures a successful bounded pass.
First-time conflicts and rejected evidence storage are separate costs.

### Delivery-order regression

[Evidence tests](tests/lifecycle/evidence.rs) compare actionable quantity
and price across permutations of each set of amendment observations.
Three positive configurations cover size changes, simultaneous changes
and independent fields. A fourth substitutes a denial for one possible
observation. Four more start after four units have filled and include
an amendment below that quantity. The last pairs an agreeing price
with a competing dual-field change. Each configuration uses four possible
revisions per action. Enumerate sets of three or four observations by
default. Set `MARKETFORGE_G04_EXTENDED=1` to include five and six.
Run `cargo test --locked --release -p marketforge-execution --test contract
lifecycle::evidence:: -- --nocapture` to inspect counts.

The extended run covers 19,448 cases and 6,188,160 deliveries. It checks
uniqueness of actionable terms within each set. It permits explicit
conflicts and checks selected outcomes independently to rule out
blanket rejection. This finite check does not imply confluence of
availability, arbitrary histories or native revisions.

## Local paper and replay workload

The optional `paper` feature runs a **synthetic single-goal spot buy**.
It uses the G02 spot validator and a G04 tracker per child. Its private
`BASEQUOTE` fixture uses the Bybit Demo type solely for local validation.
The binary has no venue adapter, account access or submission path.

Run from the repository root with a local input file.

```sh
cargo build --frozen -p marketforge-execution --features paper --bin marketforge-paper
target/debug/marketforge-paper < workshop/components/execution/examples/paper.json
cargo test --frozen -p marketforge-execution --features paper --test paper
```

The [sample](examples/paper.json) buys 3 units at 99, then 2 at 100
while cancellation is pending. The confirmed cancellation releases 5
units. The replacement buys precisely those 5 units at 100. Gross spend
is 997 quote units. The fee is 9970 ten-thousandths of one quote unit.
A complete run returns JSON on stdout. Inspect `status` for economic
completion. Partial, refused, stopped and uncertain outcomes are valid
observations. Malformed input and capacity or reconciliation failures
return a nonzero exit with a diagnostic on stderr.

### Version 1 assumptions

- One UTF-8 JSON object up to 1 MiB. Each event also requires a JSON
  object with unique named fields. Mode, policy and signal are strings.
  Both local engines use the [shared JSON contract](../parsing/workload.rs).
  Use `version` 1 and `mode` either
  `replay` (batch) or `paper` (one admission at a time). Both consume the
  same array of 1–4096 events and share [one implementation](src/paper.rs).
  Feed an already running `Paper<P>` directly for incremental local use.
- Start flat. `goal` and `max_position` are positive integer base units.
  `max_price` is a positive integer quote amount per base unit. All three
  use unsigned 32-bit integers. Each GTC buy reserves the entire remaining
  goal before local dispatch. Only one child can be outstanding. A goal
  exceeding the position cap or a proposed price outside the limits
  produces a refusal. A later quote can trigger a fresh decision.
- `policy` selects `direct` (keep the initial ask) or `reprice` (request
  cancellation when the ask changes, then reconsider on confirmation).
  A custom Rust `Policy` sees only available quotes, remaining quantity
  and working price. The local owner controls risk and reservations.
- Each event supplies increasing `time_ms` and nondecreasing
  `available_ms` on one unsigned 64-bit clock. Availability cannot
  precede event time. The stream must represent **fresh executable
  liquidity** per event. Repeated snapshots of unchanged liquidity
  would double count supply. The positive `ask` and nonnegative `size`
  are unsigned 32-bit price and base size.
- Placement and ordinary cancellation take `latency_ms` after the
  triggering observation becomes available. Each later event at or
  after placement eligibility can execute once up to its offered size
  at an ask within the limit. Fills at the cancellation deadline win
  the race. Cancellation completes on the first observation reaching
  that deadline. No same-event fill follows a new placement.
- Optional `signal` defaults to `quote`. A `gap` or `stop` replaces
  matching with immediate local withdrawal and confirmed cancellation.
  Only `resume` after a gap permits fresh admission. A stop is final.
  `lose_placement` injects a lost placement response. The run freezes
  with its original reservation and no automatic retry. End of input
  leaves open exposure visible. In-memory simulation offers no restart
  guarantee. A session retains up to 128 child trackers through shutdown.
  Each child has capacity for 128 identified fills.
- `spent` is gross quote amount. `fee_bps` ranges from 0 to 10000.
  The G04 ledger carries the signed quote debit. `fee_1e4` reports its
  positive magnitude as an exact integer. Use an arbitrary precision
  integer reader for large totals. Each trace record shows the two
  clocks, action, child identity when applicable, quantity, price and
  remaining reservation. Order numbers are one-based placement event
  indices. Zero denotes an inapplicable price on control records.

These fixture choices do not establish market impact, queue priority,
real liquidity, account readiness or profitable trading. Native execution
acceptance, multi-strategy risk ownership and durable restart remain open.

## Generate and verify a local robot

Use the Forge environment and the offline Cargo cache from the repository
root. The [generator](../../builder/generate_paper.py) binds one concrete
policy and one set of risk limits at build time. The executable runs either
recorded replay or incremental paper admission. Both use the same local
spot owner, financial units, cancellation rules and evidence limits described
above. The existing `marketforge-paper` request interface is unchanged.

```python
import asyncio
import json
from pathlib import Path

from workshop.builder.artifact import build_paper
from workshop.builder.generate_paper import PaperRobot
from workshop.conformance import processes

spec = PaperRobot(
    policy="reprice", goal=10, max_position=10,
    max_price=110, fee_bps=10, latency_ms=1,
)
robot = asyncio.run(build_paper(spec))
recording = Path("workshop/components/execution/examples/offers.ndjson")
result = processes.run(
    robot.command(), input=recording.read_text(), timeout=5, check=True
)
print(robot.recipe.identity, robot.sha256, json.loads(result.stdout))
```

The [recording](examples/offers.ndjson) starts with a price refusal. A
later order becomes eligible at 3 ms, fills 3 units, then another 2 race
cancellation. A gap retires the replacement. Admission resumes explicitly
before the last 5 fill at 99. Total gross spend is 992 and the fee numerator
is 9,920. Changing `policy` to `direct` retains the first working price
until the gap. It produces the same economic result with a different
cancellation history.

Builder retains portable release inputs, the manifest and executable in
`target/workshop/paper`. A returned command validates the retained files.
Build success establishes neither a Live verdict nor deployment eligibility.

### Supply current offers from a local publisher

Pass a literal loopback socket address to `robot.command(peer)`. The
generated executable connects to a local TCP publisher. The application
sends no bytes to the publisher. Use the same newline-delimited UTF-8
JSON format as the recording.

- The header declares `stream` equal to
  `synthetic-fresh-spot-asks-v1:BASEQUOTE` and `events` between 1 and
  4,096 inclusive. Each subsequent object contains a contiguous one-based
  `sequence` and a named `event` using the version 1 fields above.
- Each quote must represent fresh executable supply. Repeated book images
  and individual trade records cannot establish this property. An
  explicitly sequenced `gap` pauses financial admission. Missing or
  repeated transport sequence numbers invalidate the run.
- Each line including its newline must fit in 256 bytes. Close the write
  side after the declared events. The socket uses a ten-second total
  connection and read budget. Supervise the child and drain stdout while
  feeding it.
- After each observation the child flushes local progress with `admitted`,
  `filled` and `reserved`. Only a successful exit with a final JSON
  outcome establishes completion. Truncated input, a bad sequence or an
  output error can leave earlier progress visible. No simulated order
  survives process termination.

Run the [independent publisher and replay comparison](../../builder/test_paper.py)
with `python -m pytest -c forge/pyproject.toml -q workshop/builder/test_paper.py`.
The publisher withholds each new offer until the owner reports the preceding
exposure. This fixture establishes local sequencing and recovery for the
two selected policies. It does not establish market liquidity, a production
risk model or automated recovery after a crash.
