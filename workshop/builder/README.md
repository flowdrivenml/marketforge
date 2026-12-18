# Inspect and build a typed Live trade or depth composition

From the repository root, use the Forge environment and the locked local
Cargo cache. Planning opens no sockets and performs no database writes.

```python
import asyncio
from workshop.builder.plan import Subscription, Trades, resolve

spec = Trades(
    feed="bitget",
    market="spot",
    encoding="sbe",
    subscriptions=(
        Subscription(
            symbol="BTCUSDT",
            revision=2,
            native="base",
            price_scale=2,
            quantity_scale=3,
            signed_size=False,
        ),
        Subscription(
            symbol="ETHUSDT",
            revision=4,
            native="base",
            price_scale=4,
            quantity_scale=5,
            signed_size=False,
        ),
    ),
)
plan = asyncio.run(resolve(spec))
print(plan.snapshot())
print(plan.execution_summary)
print(plan.compatibility.table())
assert asyncio.run(resolve(spec, imported=plan.snapshot())) == plan
```

The example mirrors the fixed-point [loopback test](../../engine/src/live/tests/live_trades.rs).
Revisions here are test inputs. Provide the authoritative instrument revision
and wire unit for each real selection. Missing scales select Decimal. The
[CLI](../../engine/src/live/trade_command.rs) uses Decimal with nonnegative
price, signed size and a positive frame limit. The planner covers the
diagnostic `live_trades::run` path, catalog endpoints, WebPKI defaults,
generation zero and synchronous borrowed consumption. The default admits
one or two subscriptions per connection. Full frame rejection retires the
connection. Gate derivatives require signed sizes. All subscriptions share concrete decoder
types, while scales, domains and instruments stay per subscription.

The [development exporter](../components/declarations/examples/registry/trades.rs)
calls the same [preflight](../../engine/src/live/live_trades.rs) as Live.
It resolves requests at epoch zero to show their structure. Gate supplies
the actual Unix time when sending. The subscription settings `max_batch`
and `max_subscriptions` are local ceilings. Venue limits can be stricter.
Use `requests_at_epoch` to see the effective request grouping. JSON shares typed inspection with
projection. Binary frames use the subscription classifier. Control frames
stay distinct from financial output. Planning and compilation are separate operations.

## Choose the trade connections

The default `allocation="one_connection"` puts one or two symbols on one
socket. Its frame limit counts successful callbacks across that socket.
After both replies arrive, two BTCUSDT frames can consume a limit of two
before the first ETHUSDT trade. Reaching the limit while a reply is still
pending fails the session.

To give each symbol its own allowance, use the two-symbol example above
with a local peer that accepts two WebSocket connections.

```python
from workshop.builder.artifact import build

pair = spec.model_copy(update={"allocation": "dedicated", "frame_limit": 2})
paired_plan = asyncio.run(resolve(pair))
print(paired_plan.nodes["1.requests"].candidate.binding.configuration)
paired = asyncio.run(build(paired_plan))
print(paired.command("127.0.0.1:8080"))
```

Dedicated pairs accept two distinct Bitget spot `publicTrade` symbols
with base quantities and a common encoding (JSON or SBE schema 1 version
5), or two OKX spot JSON `trades` symbols with native base quantities.
For OKX, use `feed="okx"` and symbols such as `BTC-USDT` and `ETH-USDT`.
Each OKX owner correlates the string request ID and argument on its own
socket. Both singleton owners can use ID `"1"`. Each socket sends a single-symbol
request to the same loopback listener. Use a literal IPv4 or bracketed
IPv6 loopback address with a nonzero port. Both the command helper and
the executable reject `catalog` for this allocation.

To request grouped public `trades` on BTC-USDT and individual business
`trades-all` on ETH-USDT, supply the second feed explicitly. These OKX
spot JSON channels need different endpoints. A preference for one socket
cannot override that constraint. Swap both feed values to reverse the
assignment. Keep the two instruments distinct.

```python
from workshop.builder.trade_choice import TradeRequest, choose, construct
from workshop.conformance.okx_pair_cases import pair as okx_pair

channels = okx_pair().model_copy(update={"allocation": "dedicated", "second_feed": "okx-all"})
request = TradeRequest(base=channels, options=("one_connection", "dedicated"))
decision = asyncio.run(choose(request))
assert decision.selected == "dedicated" and decision.shared_refusal
print(decision.shared_refusal.endpoints)
artifact = asyncio.run(construct(decision))
```

Only the dedicated alternative has a plan. Offering just the shared
option returns an incompatible decision with the native endpoint
refusal. Omitting `second_feed` keeps the common feed on all positions.
For the [exact OKX fixtures](../conformance/okx_pair_cases.py), call
`workshop.builder.okx_pair_verification.complete` with that plan and an
`okx_pair_cases.Session`. Each script records its own effective frame
cap and acknowledgment deadline.

The [planner](plan.py) checks each socket through the typed exporter.
Roles such as `0.requests` and `1.requests` belong to separate owners.
Each C04 callback sees local index zero. The diagnostic line identifies
the logical subscription by its position in `subscriptions`, even when
the second socket confirms first. The SBE header keeps its local index.
Frame order holds within each socket. Output interleaving establishes
no order across sockets.

Each connection starts its own acknowledgment clock and heartbeat.
Early rows and controls consume no allowance. A confirmed peer can close
before reaching the limit. A successful session lets the other finish.
Only after both succeed does the writer print two summaries in logical
order. A session error identifies the logical subscription and stops
the other session. Both share the four-frame output queue and its
shutdown rules. A frame limit supplies no elapsed-time bound.

### Isolate one of three symbols

With three distinct Bitget spot symbols, use `Hybrid` to choose which
symbol gets its own connection. This example adds SOLUSDT to the original
selection and reserves the second connection for ETHUSDT.

```python
from workshop.builder.artifact import build
from workshop.builder.plan import Hybrid

third = Subscription(
    symbol="SOLUSDT",
    revision=6,
    native="base",
    price_scale=6,
    quantity_scale=7,
    signed_size=False,
)
hybrid = spec.model_copy(
    update={
        "subscriptions": (*spec.subscriptions, third),
        "allocation": Hybrid(isolated=1),
        "frame_limit": 2,
    }
)
hybrid_plan = asyncio.run(resolve(hybrid))
assert hybrid.groups == ((0, 2), (1,))
mixed = asyncio.run(build(hybrid_plan))
print(mixed.command("127.0.0.1:8080"))
```

`isolated` takes the integer position 0, 1 or 2 in the original order.
The snapshot stores `{"isolated":1}` for this example. The dedicated
pair's encoding, decoder, base quantity and loopback restrictions apply.
Each instrument retains its own revision, scales and field domains.
The command takes one literal loopback address, a positive acknowledgment
timeout and an optional positive limit applied independently per socket.

Connection 0 requests BTCUSDT and SOLUSDT together, in that order.
SOLUSDT can confirm and deliver first. Its diagnostic index is 2 and
its SBE header keeps local index 1. Once both confirm, BTCUSDT alone
can exhaust their shared limit. Connection 1 still has its own two
frames. Each socket preserves frame order across all its symbols.

On joint success the writer prints two summaries in connection order,
starting with `connection=0 subscriptions=[0, 2]` and then
`connection=1 subscriptions=[1]`. Frames, rows, early rows and processing
time are totals for that connection. Reaching the shared limit with a
reply pending delivers the last complete frame, then fails with
`Incomplete`. A session failure cancels unfinished work and suppresses
both summaries. For example, `connection 0 subscriptions [0, 2]: subscription 2: Rejected(1)`
identifies both the logical symbol and the local reply index. An error
without an index identifies the connection and its members.

## Requirements and proof

Invalid settings or conflicting typed exports raise errors. Use
`frame_bytes` to require a minimum single-frame capacity. Use
`require_verified=("B03.1",)` to require proof for every occurrence of that
requirement. Unmet or unknown mandatory requirements and failed current
cases produce `incompatible` with reasons. Plans otherwise remain
`experimental`, including those with unresolved evidence. No plan asserts
native availability, instrument eligibility or complete composition verification.

For a Registry assessment pass a guarded connection as `db` and an independent
[CatalogVerification](../conformance/catalog.py) instance as `catalog`.
Construct the latter separately to run both B03.1 cases against the local
compiled catalog. It supplies the current suite, fixture, toolchain,
environment and verification binary identities. Only the exact linked
passes can establish catalog selection. An exact current failure vetoes
generation and cache reuse even before binding registration. Inspect its
UUID and case digest in the requirement evidence. Missing or stale bindings
alone leave that requirement unresolved. A malformed scope in the
selected Registry history makes the selection incompatible, even for
optional proof. The reason lists invalid result UUIDs while the evidence
retains exact current failures. The [rollback example](test_plan.py)
registers a binding, links the two results and demonstrates a contradictory
unlinked failure. Other contracts have declarations and ordinary tests.
Their configuration-specific scopes remain open. No benchmark or test
of a different build supplies the missing coverage.

`plan.identity` identifies the selection independently of its evidence.
The snapshot includes the resolved normal and build graph for the
`live-trades` feature, the Cargo lock digest, toolchain, build settings
digest, compiler platform and a content hash of the participating local
Rust sources and manifests, including the development declarations.
A changed checkout, profile, target directory or graph can invalidate
an earlier binding. The verification executable and component library
have their own hashes. Imported snapshots must exactly match fresh
canonical output, including evidence UUIDs. The identity and snapshot
accessors reject nested edits to settings or findings after resolution.
Resolve a fresh plan to change a selection.
Existing allocations keep their snapshot shapes. Resolve again
after a change to the participating Rust inputs, including Live test
sources. Changing the allocation or moving the isolated symbol changes
the generated source and build identity. Changing only the operational
timeout or limit permits reuse after fresh assessment. For direct trade
inventory construction use `Inventory(trades=spec.export(owner))` once
per connection. This projects only the settings accepted by C04.

### Save a pre-build decision

After resolving the example above, save its canonical snapshot in a
trusted local directory. This step works for both `experimental` and
`incompatible` plans. Choose a new filename for each export.

```python
from pathlib import Path
from workshop.builder.plan import export_snapshot

folder = Path("target/workshop/plans")
folder.mkdir(parents=True, exist_ok=True)
export_snapshot(plan, folder / "pair.json")
```

Open **Instances → Plans** in Forge, or run
`mf workshop plans --id pair.json` from the project root. See the
[inspection workflow](../../forge/orchestration/WORKSHOP.md#inspect-a-saved-plan).
A refusal that occurs before resolution returns a Plan, such as an
invalid typed specification or a failed native declaration export,
raises at the caller and produces no snapshot. Keep that exception
with the original request.

### Check a shared budget

Pass `Limits` on the top-level `Trades`, `Depth` or `DepthPair` specification.
The [paired example](#paired-okx-depth) can check both books together.

```python
from workshop.builder.plan import Limits

ceilings = Limits(sockets=2, book_slots=1600, writer_threads=1, queue_lines=4)
bounded = DepthPair(ordinary=ordinary, limits=ceilings)
plan = asyncio.run(resolve(bounded))
report = plan.compatibility
print(report.sockets, report.book_slots, report.contributions)
print(report.writer_threads, report.queue_lines)
print(report.rejected)
```

The two owners each reserve 400 levels on each side. A ceiling of 1599
rejects the pair. A three-symbol hybrid trade selection uses two sockets
and zero book slots. Omit a ceiling to leave it unconstrained. Zero permits
no use of that resource. These counts describe configured capacity. They
cannot establish resident memory, depth coverage or venue quotas.

All generated trade diagnostics, paired books and queued single books
use **one writer thread and four queue entries per executable**. Inline
single books use zero of each. A three-line ceiling excludes queued
layouts regardless of the number of sockets. Builder checks both the
aggregate limits and any placement request before choosing. It never
resizes a channel to fit a smaller limit.

Inspect `report.occurrences` for ownership and per-role findings and
`report.edges` for typed relationships. A shared consumer can receive
events from several owners. Heartbeat feedback is a valid control path.
Builder checks the requested arrangement without choosing a replacement.
Changing a ceiling changes selection identity and requires reassessment,
even when the generated source and executable are reusable.

Each bound occurrence must account for every requirement in its own declaration.
A finding on a sibling owner cannot fill a missing entry. An explicit unresolved
finding remains admissible when the requirement is optional. Reconstructed depth
requires the selected generation contract. A verified finding must carry
applicable passing references covering each required case. Fresh Registry
assessment establishes which current cases are required.

For trades, the report checks the ordered native requests and acknowledgment
context for each socket against that owner's logical subscriptions. It also
checks each instrument's decoder and projection bindings when inspecting a
rehydrated plan. An inconsistent binding on a losing option prevents selection.

For depth, inspect `plan.compatibility.edges`. The data and lifecycle
edges from the session to its consumer map each selected use to its
condition. For example, the data edge maps `effective_changes` to
`incremental_update`, and the lifecycle edge maps it to `revocation`.
Each use follows the same owner through publication and invalidation. In a pair, inspect the
provider occurrence to distinguish ordinary liquidity from RPI.

### Choose a reconstructed store

Use the paired example and `bounded` above to compare a BTree with a
dense bitmap on an explicitly guaranteed synthetic price grid.

```python
from workshop.builder.choice import BookRequest, Store, choose, construct

tree = Store(storage="btree", capacity=400)
dense = Store(storage="dense-bitmap", capacity=401, grid=(900, 1300, 1))
request = BookRequest(base=bounded, options=(tree, dense), preference=(tree,))
decision = asyncio.run(choose(request))
print(decision.reason, decision.selected)
for option in decision.alternatives:
    print(option.option, option.plan.compatibility.rejected)
artifact = asyncio.run(construct(decision))
```

The dense pair needs 1604 slots. Only the BTree fits at 1600. With
both eligible, the first admitted explicit preference wins. Without
a preference that resolves the tie, the decision is ambiguous. With
no eligible alternative it is incompatible. Both outcomes have no
plan. Inspect every alternative before changing a limit or a grid.
The request covers one single or paired reconstructed book with a
finite list of stores. It never infers a price range or ranks performance.

Keep `decision.snapshot()` to compare with a fresh
`choose(request, imported=snapshot)`. Construction rechecks the full
decision, including the losing alternatives. An identical concrete
winner retains its own plan and build identities.

### Choose the E08 totals calculation

For the supported Bybit level-50 fixture, authorize the two implementations
and name the baseline and rate. With no applicable campaign supplied,
both eligible plans leave the explicit baseline selected.

```python
from workshop.builder import analytics_choice

request = analytics_choice.Request(options=("direct", "prefix"), baseline="direct", rate=1000)
decision = await analytics_choice.choose(request)
assert decision.selected == "direct" and decision.reason == "absent"
```

Supply the local campaign directory through `campaign` to apply the
[audited E08 comparison](../benchmarking/composition/README.md). Inspect
`decision.evidence` before constructing with `analytics_choice.construct`.
Set `rate="both"` to require agreement at 1,000 and 10,000 updates/s.
Inspect the low-rate comparison in `decision.evidence` and the high-rate
comparison in `decision.second_rate_evidence`. When both plans are eligible,
an inconclusive rate or opposing directions retain the explicit baseline.
The historical E08 rates were inconclusive. The campaign measures the
instrumented financial result on its declared workload.
The reader checks the plan for each arm, the emitted recipe, trial mode
and burst records. Changing a trace during the audit invalidates the
comparison. Treat synthetic selector tests as controls only.

### Choose stores by owner

If only ordinary liquidity has a guaranteed price domain, list complete
ordered alternatives. Starting with the [OKX pair](#paired-okx-depth)
below, give the dense store to ordinary and keep RPI on a bounded tree.

```python
from workshop.builder.choice import PairRequest, Store, StorePair, choose, construct
from workshop.builder.plan import Limits

tree = Store(storage="btree", capacity=400)
bitmap = Store(storage="dense-bitmap", capacity=401, grid=(900, 1300, 1))
mixed = StorePair(ordinary=bitmap, rpi=tree)
request = PairRequest(
    base=DepthPair(ordinary=ordinary, limits=Limits(sockets=2, book_slots=1602)),
    options=(mixed,),
)
chosen = asyncio.run(choose(request))
assert chosen.selected == mixed
mixed_output = asyncio.run(construct(chosen))
```

Builder checks every permitted option against the requested stores.
If two options report different evidence for the same binding, the
entire comparison fails, even when one option exceeds its budget.
Resolve the decision again on consistent inputs before constructing it.

The pair needs 1,602 slots. A ceiling of 1,601 rejects it even if two
trees would fit. Only list another combination when both owners can
honor its contracts. Swapping stores creates a distinct option. The
concrete pair uses `rpi_store=tree` alongside the ordinary specification.
Equal stores retain the original shape. The uniform prefix verifier
below excludes mixed pairs. See the [per-owner controls](test_pair_choice.py)
for the generated trace and off-grid checks.

## Build a standalone diagnostic executable

Use the plan above from the repository root on Linux with rustup, Cargo,
the local dependency cache, standard native build tools and the Forge
environment. The build performs no exchange requests.

```python
from workshop.builder.artifact import build

artifact = asyncio.run(build(plan))
print(artifact.build, artifact.sha256, artifact.reused)
print(artifact.assessment)
print(artifact.command("127.0.0.1:8080"))
```

[Builder](artifact.py) requires a fresh, identical C05 snapshot before
construction and again before publication or reuse. Supply the same
`db` and `catalog` used for an evidence-backed plan. Changed evidence
requires resolving again, even on an executable cache hit. Mandatory
verification requirements still apply.

[Generation](generate.py) binds one venue, symbol array, per-position feeds, encoding,
instrument revisions, native units, decoder types, scales and domains.
The emitted Rust calls C04 directly. The inline consumer attempts to enqueue
one owned diagnostic per complete frame. A [writer](diagnostics.rs) prints
the generation, index and typed Debug value to stdout. Drain stdout promptly.
A full four-frame queue rejects the new frame without emitting any part of
it. A write failure interrupts all active sessions, including idle reads.
Shutdown allows one second for queued output. Even a previously accepted
frame may be lost on output failure or drain timeout. This diagnostic format
has no persistence or stable wire contract. The three arguments are the
peer (loopback address, or `catalog` for a single connection only),
positive acknowledgment timeout in milliseconds and frame limit
(positive count or `none`). Use the command from the assessed artifact.
Changing runtime parameters can invalidate evidence. The binary alone
requires no repository, Registry, configuration files or Python.

[Compilation](compile.py) copies the selected local Rust inputs into a
private workspace and removes development targets and dependencies.
Cargo prunes the repository lock offline. New external pins are rejected.
The release build uses the resulting lock and host target with standard
CPU settings. Ambient Rust flags, profile overrides and wrappers are
excluded. Rustup resolves the absolute Cargo and rustc executables. Native
tools use a system-only search path. The manifest includes both the bundled
`gcc-ld/ld.lld` shim and `rust-lld` alongside native tool digests. The build
requires the standard Linux GNU toolchain and a Rust host with those bundled
tools. Cargo configuration files on the generated path are unsupported.
This local model trusts the installed toolchain, system libraries and Cargo
registry cache. It does not promise byte-identical cross-host compilation.
Before compilation Builder checks the generated files, locked graph and
compiler identity against the prepared recipe. Cargo runs with one job.
A timeout retires the compiler process group.

The default private store is `target/workshop/trades/`. One writer holds
the store lock. Cancelling a build during staging or final validation keeps this lock and
its temporary directory until the executor finishes, including repeated
cancellation and asyncio runner shutdown. Cancellation then propagates
without publishing the staged output. A completed directory named by build and executable SHA-256
contains the source workspace, manifest and executable. Its manifest records
file hashes, unified normal and build features, locked dependencies, target,
compiler and native tool identities. Intermediate Cargo files, temporary
stages and failed compiler diagnostics are separate. A rename publishes
the validated directory. An interrupted association can leave reusable
compiled bytes without a plan receipt. Reassessment is still required.
Corrupt committed entries fail closed and remain available for diagnosis.

To release the reproducible Cargo intermediates for a checked artifact,
call `await discard_intermediates(artifact)` from
`workshop.builder.artifact`. This explicit operation affects the shared
compiler cache in the same private store. It keeps the committed source,
manifest, executable, assessments and case history. A later compilation
using that compiler may need to rebuild dependencies.

`assessment-*.json` binds immutable plan and selection identities to exact
artifacts. `case-*.json` records individual differential checks using the
actual test driver, fixture, suite, assessment, build and executable hashes.
These historical records establish only scoped local behavior. Compiled
plans remain experimental and do not claim native acceptance or deployment
eligibility.

### Compare portable builds

For an accepted plan, compare the default release with a second build
that explicitly enables Thin LTO in the private Cargo manifest.

```python
baseline = asyncio.run(build(plan))
candidate = asyncio.run(build(plan, profile="thin-lto"))
print(baseline.assessment, candidate.assessment)
```

Both use the same host target and ordinary CPU settings. The compiler
profile separates intermediate caches and build identities even if the
executable hashes coincide. A failed candidate leaves the baseline intact.
The [profile checks](test_profiles.py) inspect fresh compiler commands
and run the fixed Bitget and paired OKX loopback controls against each
executable. These checks establish behavior only. They provide no timing
comparison or deployment recommendation.

### Require a local CPU profile

For an explicit Linux GNU x86-64 release use
`asyncio.run(build(plan, profile="x86-64-v2"))`. This checks the selected
compiler's feature set, Linux flags on every online CPU and stable
affinity. Missing or inconsistent evidence stops the request, including
on a cache hit. Only target crates receive the specialized flag.
The profile has a distinct recipe and cache. It cannot be combined
with Thin LTO. Use `artifact.command(...)` on the execution host to
repeat preflight. A historical receipt cannot establish current host
support. Migration or later changes in processor availability require
another check.

### Verify the selected prefix pair

For the synthetic OKX prefix decision above, use an in-memory session
to check both owner orders against single controls and expected traces,
plus wrong acknowledgement, gap and checksum refusals.

```python
from workshop.builder.verification import verify
from workshop.conformance.paired_cases import Session

session = Session()
for profile in ("release", "thin-lto"):
    observed = asyncio.run(verify(decision, session, profile=profile, reuse=False))
    cached = asyncio.run(verify(decision, session, profile=profile, reuse=True))
    for result in cached:
        print(result.scope.name, result.outcome, result.reused, result.detail)
```

Both modes revalidate selection and construct the applicable artifacts.
Of these two calls, only `reuse=False` runs loopback peers. A lookup without an exact
observation reports missing coverage. The scope includes the assessment,
profile, bytes, test inputs, implementation and any required controls.
A contradictory failure blocks a previous pass. Historical success files
cannot populate a new session. Optimized Python and specialized CPU
profiles are outside this verifier's contract.

## Verification

```sh
python -m pytest -c forge/pyproject.toml workshop/builder -m 'not database'
python -m pytest -c forge/pyproject.toml workshop/builder workshop/registry -m database
cargo test --locked -p marketforge-live --features live-trades --test live_trades
```

The non-database suite builds eight single-connection Bitget spot
selections covering JSON and SBE, one and two subscriptions, Decimal
and fixed fields. Five [paired runs](../../engine/src/live/tests/combined/dedicated.rs)
cover both encodings and representations plus reversed fixed-point
JSON symbols. Five [hybrid runs](../../engine/src/live/tests/combined/hybrid.rs)
isolate ETHUSDT in all four combinations and BTCUSDT in fixed-point JSON.
They check partial confirmation, shared frame order and limits, local
indices, error attribution and cancellation. The [pytest driver](test_artifact.py) explicitly selects
the [artifact-dependent Rust tests](../../engine/src/live/tests/combined/generated.rs)
that ordinary Cargo runs ignore. The harness compares frames, early
rows, malformed tails, rejection and Close against handwritten C04,
independently checking values and bounding variable clocks. The paired
cases also exercise wrong-socket traffic, unequal completion, cancellation
and the difference between shared and per-symbol limits. JSON cases
exercise closed and stalled stdout. A changed
linker fingerprint must invalidate the previous executable cache. Run pytest
with `-s` to print the case identities. Use `nm -C` and `objdump -Cd` on
the returned executable to inspect the selected protocol specialization,
preflight and direct projection calls.

The database cases require migrated, guarded `marketforge_test` storage.
They roll back every change.

## Depth selections

Generate a single-session [Live depth](../../engine/src/live/DEPTH.md)
executable from the same directory and environment as the trade example.
For two independent books see [paired OKX depth](#paired-okx-depth).
Use literal, unscoped loopback IP addresses with nonzero ports for
WebSocket and HTTP peers. Inline output can block on writes. A successful
exit requires writing the final invalidation and flushing output.

```python
import asyncio
from workshop.builder.artifact import build
from workshop.builder.depth import Depth, Units
from workshop.builder.plan import resolve

spec = Depth(
    venue="bybit",
    market="spot",
    feed="orderbook",
    depth=50,
    interval_ms=20,
    symbol="X",
    revision=7,
    native="base",
    price=Units(scale=2, tick=1),
    quantity=Units(scale=2),
    storage="vec-binary",
    capacity=50,
    analytics="prefix",
    quote_scale=2,
)
plan = asyncio.run(resolve(spec))
print(plan.snapshot())
artifact = asyncio.run(build(plan))
print(artifact.command("127.0.0.1:8080"))
```

The [declaration adapter](../components/declarations/examples/registry/depth.rs)
resolves the catalog route, product, epoch request, native unit, D08 policy
and any required D09 pairing and weight. Missing proof keeps the composition
experimental. The same catalog veto and cache checks as for trades apply.
Use `Inventory(depth=spec.model_dump_json(exclude={"require_verified", "frame_limit"}))`
for registration. Depth builds default to `target/workshop/depth`.

- Choose `none` for independent observations, omitting capacity and analytics.
  Reconstructed paths take a per-side `capacity`. Use `btree`, `vec-linear`,
  `vec-binary`, `dense-linear` or `dense-bitmap`. For dense stores provide
  `grid=(minimum, maximum, step)` in stored integer keys. The inclusive
  span must equal capacity. Occupancy can be lower. A grid says nothing
  about liquidity beyond the published coverage.
- Each field stores exact i64 values. `Units(scale=s)` uses fixed point.
  Adding `tick=t` chooses a quantum of t times ten to the power −s.
  `changes=True` enables continuous committed differences. Images and
  recoveries never expose tentative changes.
- Analytics `direct` and `prefix` return both full retained side totals.
  Check `complete` on each. Specify a quote scale, and for contracts
  supply `contract=Units(scale=s, tick=t)` in base per linear contract
  or quote per inverse contract. Resolution rejects unrepresentable valuation factors.
  Inexact totals and arithmetic overflow terminate publication. Prefixes rebuild only at committed publications,
  using increasing ordinals across recoveries and sequence resets.
  Invalidation revokes the index synchronously. Answers are consumed
  inline and never cached. Treat printed lines as historical diagnostics.
- The executable takes a loopback socket address, ACK timeout in ms and
  publication count. REST pairs also take a final loopback HTTP address
  via `artifact.command(peer, http=...)`. Specify `snapshot` (request
  depth) and `weight` (total allowance) together. Acquisition uses D10's
  frame, byte, attempt and deadline limits. The default executable owns a single
  generation. Ordinary and RPI stream numbers are 0 and 1 within that
  process. No discovery, registry or credential access occurs at runtime.
  Drain the diagnostic output while running. Blocking stdout can stall
  the session. These local programs establish no native acceptance.

Run `python -m pytest -c forge/pyproject.toml workshop/builder/test_depth.py`
for the [scripted peers](depth_peers.py) and normal/build graph checks.

### Paired OKX depth

Use `DepthPair` to inspect ordinary and retail price improvement (RPI)
depth for one synthetic instrument. The example builds an experimental
release and prints its command without opening a connection.

```python
import asyncio
from workshop.builder.artifact import build
from workshop.builder.depth import Depth, DepthPair, Units
from workshop.builder.plan import resolve

ordinary = Depth(
    venue="okx", market="spot", feed="books", symbol="X", revision=7,
    depth=400, interval_ms=100, native="base",
    price=Units(scale=2), quantity=Units(scale=2),
    storage="btree", capacity=400, changes=True,
    analytics="prefix", quote_scale=2, frame_limit=2,
)
pair = DepthPair(ordinary=ordinary)
plan = asyncio.run(resolve(pair))
print([member.feed for member in pair.members])
artifact = asyncio.run(build(plan))
print(artifact.command("127.0.0.1:8080"))
```

The pair requires OKX spot JSON at 400 levels and 100 ms. Start with
`books` and a bounded store. Builder derives `books-rpi` with the same
terms. To override RPI storage, [choose stores by owner](#choose-stores-by-owner).
Each member has a separate catalog binding, subscription, store
and optional analytics index. A single assessment covers both. Existing
single-depth plans keep their shape. Pairing changes the selection and
build. Changing only timeout or limit requires reassessment and can reuse
the executable.

Supply one literal IPv4 or bracketed IPv6 loopback address with a nonzero
port. The listener must accept two WebSocket connections. The command
also takes a positive acknowledgment timeout in milliseconds and a
positive publication limit. Each applies separately per connection.
The pair uses local WebSocket snapshots. Its default v1 selection runs
one generation per owner.

Read each line by stream ID. Ordinary is 0 and RPI is 1, both at
generation 1 at startup. Each book keeps its own sequence and publication ordinals.
The RPI size already includes the organic quantity. Adding the two
books can double count liquidity. Equal sequence numbers or adjacent
lines give no cross-stream ordering guarantee.

At its limit a stream emits `invalidated` and the other can keep publishing.
A terminal session failure stops both owners.
Drain stdout promptly. Both streams share a four-line queue and a
one-second shutdown drain. Revocation is synchronous even when output
fails. A refused terminal line fails the process. Output can be lost
on failure. Only exit zero establishes successful completion of both
sessions and output drain.

The [loopback comparisons](test_depth_pair.py) run both retirement orders
against individual releases and check failure attribution. Run them with
`python -m pytest -c forge/pyproject.toml -q -s workshop/builder/test_depth_pair.py`.
The printed case records refer to local artifacts in `target/workshop/depth/`.

### Opt into bounded native reconnect

For a reconstructed OKX pair, select `reconnect="native-v2"` on
`DepthPair`. Ordinary depth can reconnect once after a 1 ms backoff.
RPI continues independently with zero retries. Each owner keeps a
positive cumulative publication cap. The v2 executable checks its cap
against the selection. Both generations use the same four-line writer.
After ordinary revocation, its replacement image starts generation two
at ordinal one. A terminal pair error retires both streams.

In an async session, the exact prefix fixture below uses a cap of two per
owner. Its verifier binds observations to the v2 release and policy.

```python
from workshop.builder.plan import resolve
from workshop.builder.reconnect_verification import complete
from workshop.conformance.paired_depth import paired
from workshop.conformance.reconnect_cases import Session

plan = await resolve(paired("prefix").model_copy(update={"reconnect": "native-v2"}))
session = Session(recording=True)
coverage = await complete(plan, session)
```

### Choosing diagnostic output

For the ordinary OKX prefix fixture, first choose the book. Then decide
whether callbacks may wait for stdout. Run the following examples from
the repository root in an async Python session with the Forge dev group.
They build local releases and use only synthetic loopback peers.

```python
from workshop.builder import choice, placement
from workshop.conformance.paired_depth import paired, run

book = await choice.choose(choice.BookRequest(
    base=paired("prefix").ordinary,
    options=(choice.Store(storage="btree", capacity=400),),
))
both = ("inline", "writer")
direct = await placement.place(book, placement.OutputRequest(options=both, max_threads=0))
request = placement.OutputRequest(
    options=both, nonwaiting=True, max_threads=1, max_lines=4,
)
queued = await placement.place(book, request)
inline = await placement.construct(direct)
writer = await placement.construct(queued)
assert run(inline, "single", members=(0,)) == run(writer, "single", members=(0,))
```

The OKX prefix fixture with a vec-binary store admits inline output only.
A decision listing both outputs retains the writer refusal. Requiring
nonwaiting output leaves this store without an eligible placement.

Inline remains the default. The writer needs one thread and four queue
slots. A full queue fails the session. Drain the pipe through shutdown
and check the exit status as for pairs. Book processing stays on one
owner. With both options feasible, supply a preference or inspect the
ambiguous decision. With no feasible option construction refuses, even
if the executable is cached.

### Choosing and verifying trade layouts

Authorize only acceptable layouts. Each connection owns its own frame
limit and acknowledgment deadline. With two symbols, use
`("one_connection", "dedicated")` to consider shared and separate sockets.
For three symbols, list the permitted shared, hybrid or dedicated layouts.
Positions are zero-based in the original subscription order.
Set `max_request_bytes` on `TradeRequest` to cap each exported subscribe
message in UTF-8 bytes. For the BTC-USDT/ETH-USDT OKX pair, 77 bytes
admits dedicated sockets and excludes the shared request. Omit the
field to preserve the original decision identity.

```python
from workshop.builder import trade_choice
from workshop.builder.hybrid_verification import verify
from workshop.builder.plan import Hybrid
from workshop.conformance.hybrid_cases import Session
from workshop.conformance.trade_driver import selection

trade = trade_choice.TradeRequest(
    base=selection("sbe", True, 3, isolated=2),
    options=(Hybrid(isolated=0), Hybrid(isolated=2)),
    require_isolated=(2,),
)
decision = await trade_choice.choose(trade)
current = await trade_choice.choose(trade, imported=decision.snapshot())
assert current.plan is not None
session = Session()
cases = ("RejectShared", "ExpireShared")
observed = await verify(current.plan, session, cases=cases, reuse=False)
hits = await verify(current.plan, session, cases=cases, reuse=True)
assert all(hit.reused for hit in hits)
```

To separate positions 0 and 1 while permitting either to share a third
socket, set `different_owner=((0, 1),)`. Add `same_owner=((0, 2),)` to
require 0 and 2 on one socket. Among all three permitted hybrids this
selects the one isolating position 1, provided the other limits admit it.
Omit both fields to retain the legacy decision identity.

Inspect `decision.alternatives` for ownership and refusal reasons.
Recheck the whole choice before using its plan. Here the second shared
member is position 1. Expiry uses a 500 ms acknowledgment timeout.
Lookup may build and validate local artifacts but never runs a peer.
Missing coverage stays unverified. Only exact successful observations
in the same session can be reused. The independent Rust comparison
requires an exact synthetic fixture and a portable release or Thin LTO
profile. Neither layout selection nor these checks rank performance or
establish production eligibility.

### Choosing the book and output together

When storage is still open, supply complete allowed combinations. Run
these examples in an async Python session from the checkout root with
the Forge dev group. They use local synthetic fixtures.

```python
from workshop.builder import choice, joint
from workshop.builder.plan import Limits
from workshop.conformance.paired_depth import paired

base = paired("prefix").ordinary.model_copy(update={"limits": Limits(book_slots=802)})
dense = joint.Pair(
    store=choice.Store(storage="dense-bitmap", capacity=401, grid=(900, 1300, 1)),
    placement="writer",
)
queued = joint.Pair(store=choice.Store(storage="btree", capacity=400), placement="writer")
request = joint.JointRequest(
    base=base, options=(dense, queued), preference=(dense,),
    nonwaiting=True, max_threads=1, max_lines=4,
)
book = await joint.choose(request)
assert book.selected == dense
depth_output = await joint.construct(book)
```

The dense option assumes every price lies on the declared grid.
At 802 slots both writers fit. The explicit preference selects the bitmap
store. At 800 only BTree fits. The ordinary OKX prefix fixture supports
a single writer with BTree 400, dense-linear or dense-bitmap. An off-grid
update can invalidate a dense book. Inspect each alternative's `rejected`
reasons. A refusal never grants permission to switch to inline output.
Unsupported writers keep the inline control evidence and report all
applicable aggregate and request limits. Resolve older decisions again
if their refusal details differ.

For a structural cost choice, allow dense-inline and BTree-writer and set
`objective=("book_slots", "writer_threads")`. On this fixture their costs
are 802 slots with zero additional threads and 800 slots with one thread.
The slot-first objective selects BTree-writer. Reversing the objective
selects dense-inline. Hard limits apply first. Preferences resolve ties
among the lowest-cost eligible pairs. Inspect the compatibility report
for the configured costs. Omit the objective for ordinary selection.

### Share one allowance across three symbols

For three distinct Bitget spot base symbols, explicitly allow
`shared_trio` when no position requires isolation. Use a single literal
loopback peer. This asynchronous example selects one socket under a
budget and builds its diagnostic.

```python
from workshop.builder import trade_choice
from workshop.builder.plan import Hybrid, Limits
from workshop.conformance.trade_driver import selection

base = selection("sbe", True, 3, isolated=1).model_copy(
    update={"limits": Limits(sockets=1), "frame_limit": 3}
)
request = trade_choice.TradeRequest(
    base=base, options=("shared_trio", Hybrid(isolated=1), "dedicated_trio"),
)
shared = await trade_choice.choose(request)
assert shared.selected == "shared_trio"
shared_output = await trade_choice.construct(shared)
```

All three positions share confirmation and frame limits. If the third
symbol consumes the allowance before the first two confirm, the session
ends incomplete. Use the [shared trio controls](test_shared_trio.py)
for JSON and SBE. Hybrid and dedicated evidence covers other layouts.

Check individual shared scenarios on the selection above. On the local
fixture an expected `Incomplete` passes the `Exhausted` case. Complete
the five remaining cases in the same session.

```python
from workshop.builder import shared_trio_verification
from workshop.conformance.shared_trio_cases import Session

session = Session()
(first,) = await shared_trio_verification.verify(
    shared.plan, session, cases=("Exhausted",), reuse=False
)
coverage = await shared_trio_verification.complete(shared.plan, session)
assert coverage.complete and coverage.required == 6
```

### Three independent trade allowances

Two required isolations in a three-symbol set rule out every hybrid.
Authorize `dedicated_trio` explicitly when three sockets fit.

```python
from workshop.builder import trade_choice
from workshop.builder.plan import Hybrid, Limits
from workshop.conformance.trade_driver import selection

base = selection("sbe", True, 3, isolated=1).model_copy(update={"limits": Limits(sockets=3)})
trade = trade_choice.TradeRequest(
    base=base, options=(Hybrid(isolated=1), "dedicated_trio"), require_isolated=(0, 2),
)
trio = await trade_choice.choose(trade)
assert trio.selected == "dedicated_trio"
trade_output = await trade_choice.construct(trio)
```

Pass one literal loopback listener address to `trade_output.command`.
The peer must accept three connections and identify each by its request.
Each subscription has local index zero, its own confirmation deadline
and a separate two-frame allowance here. Frames retain logical labels.
Only the successful summaries have a fixed order across sockets.
A session failure cancels unfinished peers. Drain the shared writer
and check process status. The [trio comparison](../../engine/src/live/tests/combined/trio.rs)
runs through `test_trade_choice.py`. The two-symbol `dedicated` option
and hybrid-only verification keep their original scope.

To check a specific owner, continue with the same plan. The exact
trio comparison runs an independent Rust test against the generated
release. This example checks expiry of owner 1 at 500 ms and rejection
of owner 2 at the default deadline.

```python
from workshop.builder import trio_verification
from workshop.conformance import trio_cases
from workshop.conformance.evidence import Outcome

checks = trio_cases.Session()
results = await trio_verification.verify(
    trade_output.plan, checks, reuse=False, cases=("Expire1", "Reject2"),
)
assert all(item.outcome == Outcome.PASSED for item in results)
lookup = await trio_verification.verify(
    trade_output.plan, checks, reuse=True, cases=("Reject2", "Expire2"),
)
assert lookup[0].reused and lookup[1].outcome == Outcome.NOT_VERIFIED
```

A successful comparison of an expected refusal covers only that
scenario. The closed and stalled writer controls require JSON Decimal
and run without a frame limit. Lookup starts no peers.

### Checking same-socket depth recovery

Compare direct and prefix analytics on the same Binance spot fixture.
This runs generated releases against scripted WebSocket and HTTP peers.

```python
from workshop.builder.plan import resolve
from workshop.builder.recovery_verification import verify
from workshop.conformance.recovery_cases import Session, fixture
from workshop.conformance.evidence import Outcome

direct = await resolve(fixture("direct"))
prefix = await resolve(fixture("prefix"))
session = Session()
observed = await verify(direct, prefix, session, reuse=False)
assert all(item.outcome == Outcome.PASSED for item in observed)
hits = await verify(direct, prefix, session, cases=("fresh", "behind_gap"), reuse=True)
assert all(item.reused for item in hits)
```

The first publication reaches 11. After gap 15, a replacement reaching
13 must fail even though it advanced past 11. Only the fresh case
publishes a second view at 17. Expected refusals pass when both the
trace and cause agree with the script. Weight 10 exercises fresh,
stale, behind-gap and malformed replay. Pass `weight=5` to both fixtures
for the budget refusal. Coverage applies only to the exact comparison
in this session. Lookup can build artifacts but starts no peers.

### Checking initial book authority

Continue with the recovery session above. The initial fixture allows
one publication and one HTTP request. The early update must be retained
through confirmation and applied to the first image.

```python
from workshop.conformance.recovery_cases import initial_fixture

first = await resolve(initial_fixture("direct"))
indexed = await resolve(initial_fixture("prefix"))
initial = await verify(first, indexed, session, cases=("early",), reuse=False)
assert initial[0].outcome == Outcome.PASSED
cached = await verify(first, indexed, session, cases=("early", "overflow"), reuse=True)
assert cached[0].reused and cached[1].outcome == Outcome.NOT_VERIFIED
```

Omit `cases` on a fresh run for all seven checks. They include two
early frames, a wrong or expired acknowledgment, the full 128-frame
tail, overflow and Close during acquisition. This covers the first
book in one generation. Deployment readiness remains separate.

### Check a Bybit full-book reset

In an asynchronous session, verify two replacement images on separate
loopback scripts. The first lowers the update ID while meeting the reset
sequence. The second advances the ID but falls short of that sequence.

```python
from workshop.builder.plan import resolve
from workshop.builder.recovery_verification import verify
from workshop.conformance.recovery_cases import Session, bybit_fixture
from workshop.conformance.evidence import Outcome

direct = await resolve(bybit_fixture("direct"))
prefix = await resolve(bybit_fixture("prefix"))
checks = Session()
observed = await verify(direct, prefix, checks, cases=("reset", "stale_reset"), reuse=False)
assert all(item.outcome == Outcome.PASSED for item in observed)
hits = await verify(direct, prefix, checks, cases=("reset", "mismatched_delta"), reuse=True)
assert hits[0].reused and hits[1].outcome == Outcome.NOT_VERIFIED
```

A successful stale-image check means both releases revoked the old
book and refused the replacement. The unseen delta mismatch has no
evidence. Set `weight=1` on both fixtures to exercise `reset_refused`
before a second HTTP request. All cases stay within one generation.

For a nonwaiting diagnostic pipe, select `placement="writer"` on the
prefix Bybit full recovery fixture. Explicit selection, staged placement
and joint selection use the same BTree with 10,000 levels per side.
Budget one writer thread and four queue lines. To verify the cap-two, weight-two writer, resolve the inline direct
fixture and the prefix fixture with `placement="writer"`. Pass
`queued=True` to `recovery_verification.verify` or
`recovery_verification.complete`. The two obligations cover a successful
reset and a WebSocket close while the second HTTP request is outstanding.
Use `composition_history.inspect_recovery(..., queued=True)` with those
plans to inspect supplied receipts. A fresh session must still run its
missing cases. Omitting `queued` selects the original inline comparison.

Use `bybit_reset.handoff_fixture("direct")` and
`bybit_reset.handoff_fixture("prefix")` from `workshop.conformance` for
the three-publication suite. Resolve both fixtures and call the same
`complete` entry point. Its two cases cover the first contiguous update
after replacement and a WebSocket close during replacement.

### Complete missing verification cases

Continue with the Bybit session above to run just the missing direct
and prefix comparison. Repeat on the same inputs to check a warm suite.

```python
from workshop.builder.recovery_verification import complete

coverage = await complete(direct, prefix, checks)
assert coverage.complete and coverage.passed == coverage.required == 3
assert [item.reused for item in coverage.results] == [True, True, False]
warm = await complete(direct, prefix, checks)
assert warm.complete and all(item.reused for item in warm.results)
```

The paired, shared trio, hybrid, dedicated trio and recovery verification modules
each expose `complete` for their supported fixtures. The operation
derives the full case list. It runs only missing cases and rechecks
inputs even on a warm session. Use `verify(..., reuse=False)` to retry
an execution error. A recorded failure still vetoes a later pass in
that scope. A complete result covers only the named diagnostic suite.

On cancellation, await the verification task through peer cleanup.
The active observation may take until its existing timeout to retire.
No later control or case starts once cancellation reaches the worker.
A cancelled call publishes none of its pending results.

To retain checked attempts, create the suite session with
`recording=True`. After verification, call
`await session.archive_next(connection)` for the oldest pending set.
Read its ordered receipts with
`await read_attempt(connection, receipt)` from
[Conformance history](../conformance/history.py). A warm completion
adds no attempts. A fresh session still needs its own observations.

### Compare portable profiles on the fixed SBE shared trio

Call `await profile_comparison.compare(plan, release_session, thin_session,
reuse=False)` from `workshop.builder` with a separate shared-trio case
session for each profile. Each arm reports the checked recipe, executable
byte length and observations for Accepted and Exhausted. With `reuse=True`,
a fresh session reports missing observations. The
[PGO readiness assessment](../../.agents/design/workshop/builder/profile-guided-optimization.md)
records the remaining workload and toolchain prerequisites. For read-only
inspection of archived observations, use the
[Conformance guide](../conformance/README.md).

### Check LLVM profile generation and use locally

The optional [PGO path](pgo.py) accepts the same fixed SBE shared trio as
the portable comparison. Ordinary `build` callers never invoke profiling.
The Linux diagnostic requires a trusted local `llvm-profdata` executable
matching the full LLVM version printed by `rustc -vV`, and
`/usr/bin/readelf`. The [synthetic control](test_pgo.py) uses LLVM 21.

From the checkout root with the Forge test environment active, serialize
the following probes with any other Cargo or generated build work.

```sh
export CARGO_BUILD_JOBS=1 CARGO_NET_OFFLINE=true PYTHONPATH="$PWD"
python -m pytest -c forge/pyproject.toml -q \
  workshop/builder/test_pgo.py \
  workshop/benchmarking/composition/test_compiler_study.py
```

This compiles the generated release, profile-generation and profile-use
executables. It checks ordered financial output over loopback, the C04
success and refusal controls, cache reuse, damaged evidence and a second
holdout. The test skips the LLVM integration if the matching tool name
is unavailable. The compiler study tests use synthetic clock rows and
substitute trial producers. No timing campaign runs.

For an authorized input population, call
`await pgo.compare(plan, training=training, holdout=holdout, profdata=tool)`.
Supply the absolute trusted tool path and two tuples of one to 64
`pgo.Replay(acquisition, frames)` values. Each replay contains a source
provenance SHA-256 and exactly three original Bitget v5 public trade SBE
messages without transport framing. Use the fixed BTCUSDT, ETHUSDT and
SOLUSDT spot bindings. The adapter checks native symbol and trade ID
uniqueness across both populations, and requires every held-out trade
time to follow the latest training event. It preserves supplied message
order. The operator must independently establish acquisition provenance
and workload representativeness.

Inspect the returned `report` for the release recipe, selection, compiler
and merge tool, training and holdout identities, raw and merged profiles,
candidate identity, controls and output hashes. The local
`target/workshop/pgo` store is private to the user. A cache hit rechecks
the training inventory and repeats behavioral controls and holdout.
A changed training set gets a separate key. Never deploy from this cache.
The comparison retains experimental files and makes no speed claim.

Each new recording and consuming build uses a fresh Cargo target. Its
[command record](invocations.py) in `checked-builds` retains the executable
digest and the Cargo and rustc arguments for every crate. Each command
must match a cold Cargo artifact, including host tools and build scripts.
The verifier checks the locked package inventory, follows each external
crate reference to an earlier output, and requires the expected release
settings and exact profile flag on every target. Unrecognized code
generation settings fail closed. Cache entry names bind the recipe or
profile-use identity to the command record digest. Reuse rechecks the
generated source, lock, graph, compiler, command records and executable.
Retain the report SHA-256 independently.
Use `pgo.review(control, pin, training, holdout)` to check the local
comparison and recover the expected output digests without another
compilation or replay. It requires the retained files and toolchain.

### Review a compiler experiment

[Compiler study](../benchmarking/composition/compiler_study.py) keeps
measurement separate from construction. Both measurement entry points
require separate authorization, a clean pinned checkout, reserved
resources and a fresh output directory outside the checkout. Run from
the root of the checkout supplying the imported modules, without Git
directory, worktree or index overrides. Symlink aliases back into the
checkout are rejected. The caller must enforce hard time and disk limits
and stop on interference. An
`attempt.failed` marker excludes incomplete evidence.

* For the [proposed P3 protocol](../../.agents/tasks/34-builder-milestone-closure/APPROVALS.md),
  reserve CPUs 10 and 11 and pin the peer to CPU 10. Agree on the Linux
  node, E08 host identity, checkout and release compiler digest in advance.
  The compiler digest is `digest(compiler.model_dump())` from the generated
  release recipe using `workshop.registry.catalog.digest`. Supply
  `Conditions(node=node, compiler=compiler_sha256, isolation=reservation,
  noise=observations, objective="scheduled-completion-p99-ns")` to
  `measure(out, host=host, checkout=checkout, conditions=conditions)`. Preflight retains the declaration before any
  cold build. The operator owns isolation and interference monitoring.
  Keep the resulting manifest SHA-256 independently. Use
  `audit(out, host=host, checkout=checkout, conditions=conditions,
  manifest_sha256=pin)` on the designated node. It reconstructs recipes,
  verifies retained sources and commands, and checks every control and
  sample in strict chronological order. The three release and Thin LTO
  scheduled-completion p99 pairs in nanoseconds describe the generated
  instrumented Bybit prefix sink.
* For a separately approved PGO trial, independently pin an existing
  successful comparison and its report SHA-256. Use
  `measure_pgo(plan, training, holdout, out, checkout=checkout, host=node,
  cpu=cpu, profdata=tool, control_sha256=control_pin,
  objective="c04-session-processing-ns")`. It requires the
  named workstation, singleton process affinity and the retained comparison
  in `target/workshop/pgo`. Admission checks the full plan assessment,
  training and holdout provenance and bytes, merge tool, C04 driver and
  checked build and profile inventories. Retain the driver at the local
  path recorded in the comparison. A missing or changed input stops the
  study. It never builds, trains or merges profiles. It repeats C04 and
  the holdout comparison before recording three alternating pairs of
  aggregate C04 processing counters on each held-out session. Keep its returned
  manifest SHA-256. Recheck both pins with
  `audit_pgo(out, control, training, holdout, checkout=checkout, host=node,
  cpu=cpu, control_sha256=control_pin, manifest_sha256=pin,
  objective="c04-session-processing-ns")`.
  This returns the per-session nanoseconds grouped by pair, release first.
  It rejects changed binaries and outputs, invalid counters and overlapping
  sessions. The counters exclude network I/O and include diagnostic
  processing. They do not measure throughput, scheduled latency or
  individual tail events.

Neither protocol promotes an artifact or changes a default. Wider hardware
counters, host isolation and deployment evidence require separate controls.
