Exactly. This suggests an evidence-backed compatibility graph, derived from component contracts and implementation conformance records.

We should distinguish three validation layers:
Layer	Validation objective
Conformance	Does implementation \(I\) satisfy contract \(C\)?
Compatibility	Do the guarantees provided by component \(A\) satisfy the requirements of component \(B\)?
Composition	Does the complete pipeline satisfy global execution, resource, ordering and lifecycle constraints?


Consider an illustrative compliance matrix:
Requirement / guarantee	Implementation A	Implementation B	Implementation C
L2 market data	Verified	Verified	Unsupported
Sequence preservation	Verified	Verified	Verified
Fixed-point representation	Supported	Unsupported	Supported
Allocation-free execution	Verified	Unverified	Verified
Cross-thread transfer	Supported	Supported	Unsupported


Workshop can derive admissible connections from these properties.

Formally, a binding is valid when:
\[
G_A \implies R_B
\]
where \(G_A\) represents the provider's established guarantees and \(R_B\) represents the consumer's requirements, under the resolved configuration and execution conditions.

This produces a directed compatibility graph:
Registered implementations
          ↓
Conformance evidence + declared properties
          ↓
Compatibility resolution
          ↓
Admissible component bindings
          ↓
Global pipeline validation
          ↓
Valid execution plans

The important distinction: pairwise compatibility is necessary but insufficient for global pipeline correctness.

I would make this a foundational Workshop mechanism. Compliance records should be structured, machine-readable and queryable, with human-readable tables generated from them rather than maintained separately.

This also establishes the foundation for automated component selection, implementation substitution, execution topology exploration and constraint-based pipeline optimization.

## 1. Admission of fixed compositions

**Implemented H01.1.** Apply [Builder §§4.3–4.11](DESIGN.md#43-requirement-and-guarantee-matching)
to the [current planner](../../../../workshop/builder/plan.py). Evaluate
a caller's explicit composition before construction. A complete answer
can be a refusal. A resource ceiling never authorizes switching channels,
shrinking a store or changing the requested topology.

### 1.1 Occurrences and edges

Identify a vertex by its role in the selection. Reference the immutable
candidate identity, applicable findings and conditions separately. Two
socket occurrences can have identical candidates. A logical instrument
position and a physical owner can share a number with different meanings.
Derive ownership from the typed groups or members. Treat callback endpoints
as explicit sinks, including the shared trade consumer. Preserve the
local-to-logical mapping and lifetime of borrowed outputs.

Require every bound occurrence to report exactly its declared requirements and
match its stored node revision and identity to its candidate. Reconstructed
depth requires the generation contract selected by its version. The v1
contract specifies one loopback generation. The paired v2 contract binds
per-owner retry policy and cumulative publication limits. The serialized
execution field describes startup for both versions. Use
`Plan.execution_summary` to include the v2 retry boundary without changing
historical snapshot identity.

When inspecting a stored plan, check provider provenance against the
enclosing build inputs and require repeated occurrences of one binding to
agree on claims and findings. One result ID can name only one case and
outcome. A failed result must veto admission. These structural checks
cannot authenticate a saved verdict. Import still repeats discovery and
compares the complete snapshot. After consulting evidence, resolution
checks the selected source and build inputs again. Cancellation waits for
any active native inspection to finish before returning control.

Preserve the order of refusal reasons across canonical JSON round trips.
For trades, visit each owner's roles in sorted order. For depth, visit
the feed, socket, session and any snapshot in stream order. Within a
role use the declaration's requirement order.

Check each actual connection against its owner and selected contracts.
For example, the SBE classifier and projection must serve the same
request group. A depth publication and revocation must reach the same
stream's consumer. Distinguish data, control and lifecycle relationships.
The heartbeat feedback path through a socket and projection is legitimate.
A blanket acyclicity check on runtime wiring would reject working plans.
Use typed relationships to validate structure. Human-readable wire values
are presentation, not a grammar.

The C04 trade path and D13 depth path both instantiate the native
WebSocket defaults. Reconcile each socket's declared configuration with
these defaults and require its advertised payload ceiling to equal the
smaller of its positive frame and message capacities. A trade request
can require that exact ceiling. Compare the heartbeat probe claim with
the selected native timing configuration before interpreting disabled
probes. Revalidate each selected binding against its original typed
inventory export before relying on its guarantees.

Retain the cause of each refusal at its source occurrence or aggregate
constraint. Keep incompatible evidence, missing mandatory proof and
unresolved optional proof distinguishable. A passing count contributes
no conformance evidence. Report every contribution in stable role order.
`Plan.compatibility.table()` displays each occurrence's requirements,
mandatory flags, evidence states and reasons in stable order.

### 1.2 Aggregate limits and identity

Apply independent optional ceilings per diagnostic. For output, see
[writer budgets](execution-topology.md#114-composition-wide-writer-budgets).
For connection and storage budgets, count configured
WebSocket owners and the sum of configured per-side level capacities
over both sides of every reconstructed book. These quantities describe
configured limits. Actual occupancy, guaranteed coverage, resident bytes,
HTTP use and venue quotas require different evidence.

| Existing selection | WebSocket owners | Book level slots |
|---|---:|---:|
| One socket with two trade bindings | 1 | 0 |
| Three hybrid trades | 2 | 0 |
| One depth observation | 1 | 0 |
| One bounded book with capacity 400 | 1 | 800 |
| [Paired books](depth-integrity-composition.md#6-paired-ordinary-and-rpi-authority) with capacity 400 each | 2 | 1600 |
| Two dense grids from 900 through 1300 inclusive at step 1 | 2 | 1604 |

For the pair, a ceiling of 800 accepts each book in isolation and
rejects the joint composition. Use exact arithmetic. Equality fits,
zero is a real ceiling and omission leaves that dimension unconstrained.
Keep optional requests in the specification so fresh resolution can
reproduce them. Bind explicit limits to selection and assessment identity.
Exclude them from native adapter inputs and generated code. Preserve
unconstrained canonical snapshots. A cache hit must still pass current
admission. Derive the report from an intact plan and fresh findings,
without introducing an independent mutable verdict.

## 2. Resolving a bounded choice of book stores

**Implemented H01.2 and H02.1.** Keep §1 as the authority for each
concrete plan. An explicit [Depth or DepthPair](../../../../workshop/builder/depth.py)
remains pinned. For an opt-in choice, separate the common reconstruction
requirements from the finite set of permitted store configurations.
Each option binds storage, per-side capacity and the grid where required.
Reject ambiguous duplicate options and malformed input. Never infer a
price domain from a sample or widen the domain of allowed alternatives.

### 2.1 Joint admission

Hold the feed, instrument revision, units, changes, analytics, valuation,
recovery, lifetime, proof and limits fixed. For a uniform request both
owners use the same option. See §5 for ordered alternatives. Test the
complete option against both consumers and the aggregate.
Never assemble the result from independently chosen members.
Prune only on known constraints. Preserve a reason for every exclusion.
Reconstruct remaining plans through the real resolver under consistent
input identities. A drifted export or unavailable tool invalidates the
comparison. Catching every adapter `ValueError` as an ordinary exclusion
could silently favor the next store.

[Dense coordinates](../../../../workshop/components/books/src/dense.rs)
are positive integers in the selected representation. Require explicit
range and alignment guarantees. Count both endpoints. A grid of 900
through 1300 at step 1 needs 401 positions per side. Two books use 1604
slots. A sparse option of capacity 400 uses 1600 but can reject a 401st
live level. Compare them only when the caller permits both contracts,
including off-grid and overflow behavior. A budget cannot establish
that an instrument will stay in range.

### 2.2 Selection and freshness

Return the feasible set in stable order. Select a sole survivor or
apply an explicit caller preference over eligible choices. Explain
ambiguity without relying on iteration order. Distinguish a preference
from a hard pin. Keep the requested domain, policy, exclusions, evidence
and chosen concrete identity in a reproducible decision separate from
the C05 plan and C06 recipe. Recompute the decision before accepting
an import or constructing from it, including previously losing choices.
Use ordinary fresh construction for the winner. The [D11 results](../../../tasks/06-normalization-integrity-and-evaluation/RESULT.md#d11-local-measurement-evidence)
apply to their own workloads and revisions. No performance ordering
follows for the pair.


## 3. Choosing a trade allocation

**Implemented H02.2 and H03.4.** Use the [fixed subscription rules](DESIGN.md#621-resolving-a-fixed-subscription-set)
to admit alternatives only after the caller authorizes changing the
allocation. Keep direct trade requests pinned. A choice request fixes
ordered subscriptions, endpoint, wire and numerical settings, operational
limits, proof and budgets. It names a nonempty finite set of layouts
and can require particular logical positions to have their own socket.
The caller may also require pairs of original logical positions to share
an owner or use different owners. Evaluate both relations on each permitted
partition. Omitted relations preserve earlier decision identities.
Validate positions strictly. Preserve the distinction between an invalid
request and a well-formed option that fails admission.

For two Bitget spot base subscriptions compare one shared socket with
two dedicated sockets. For three compare explicitly authorized hybrids,
the [dedicated trio](dispatch-specialization.md#3-three-independent-trade-allowances)
and the [shared trio](dispatch-specialization.md#4-explicit-shared-trio).
Never silently add a candidate or permute logical positions.
Inspect actual [groups](../../../../workshop/builder/plan.py)
for isolation, including the shared group on a hybrid. Isolation of
two positions in a three-symbol request can be unsatisfiable. Check
actual per-owner preparation, requirements, edges and total socket
cost under one consistent discovery context.

A frame allowance is local to each socket. Moving a subscription can
change which rows arrive before close, how many callbacks may succeed,
and which acknowledgements share a deadline. Report these consequences
with the mapping. Equal logical subscriptions supply no equivalence
proof across groupings. Never infer exchange quotas or expected rates.
Apply §2.2 freshness and tie rules to the complete authorized set.
Only the concrete winner enters ordinary construction. A changed
preference requires fresh selection even when the same assessment can
subsequently support an exact verification lookup.

### 3.1 Explicit OKX channels on distinct owners

An optional `second_feed` selects the other OKX channel for the second
logical instrument in a dedicated spot JSON pair. Both subscriptions
require native base quantities and distinct symbols. Accept either order
of grouped `trades` and individual `trades-all`. Bind each owner with its
actual channel, native request, endpoint, instrument and original index.
The selected endpoints must differ. Shared preparation cannot satisfy
both channels. Keep the existing homogeneous plan and its serialized
shape when the second channel is omitted.

## 4. Joint book and output selection

**Implemented H01.3 and H02.3.** A preferred vector store can win §2 and
then fail the [single writer restriction](execution-topology.md#11-diagnostic-output-placement).
A tie can also stop selection before output constraints are considered.
For callers permitting a trade-off, compare complete alternatives before
applying preference. Keep the existing sequential APIs for callers who
want to hold a store decision fixed.

Start with the ordinary synthetic OKX spot prefix single in §11 of
[execution topology](execution-topology.md). Fix every property except
storage, capacity, grid and output placement. Accept a finite nonempty
set of explicit (store, placement) pairs and an optional ordered subset
as preference. Separate permissions for two pairs grant no permission
for their cross combinations. Apply one common set of slot, socket,
additional writer thread and queue limits and the callback wait policy.
A required nonwaiting callback excludes inline even on a warm cache.

Validate each [store](../../../../workshop/builder/choice.py) independently
of placement. Reject structurally invalid input, duplicates and foreign
preferences. For a valid store with an unsupported writer, retain its
base evidence and report the restriction against that pair. Never create
a fictitious writer plan. Reuse [placement accounting](../../../../workshop/builder/placement.py)
and §1 admission. A store resolved for evidence cannot become an
unlisted inline fallback. Only fully admitted pairs compete under §2.2.

An optional ordered resource objective minimizes the configured book slots,
writer threads or queue lines of admitted pairs lexicographically. Apply
preferences only among equal minima. Omission preserves legacy selection.

Bind every alternative, refusal and preference to the decision. Require
consistent discovery inputs and findings for repeated identical bindings
across alternatives. Recheck even rejected stores before constructing
the winner. Keep the chosen plan and assessment identical to direct
resolution of that concrete configuration on the same inputs.

## 5. Ordered store permissions for paired books

**Implemented H01.4 and H02.4.** Extend §2.1 only for explicit ordered
permissions. A caller may guarantee a tick domain for ordinary liquidity
without making that guarantee for RPI. Keep the existing uniform
[store choice](../../../../workshop/builder/choice.py) intact. Offer
a separate paired choice over complete (ordinary, RPI) alternatives.
Do not accept a uniform request that can silently discard an override.
Reject duplicate permissions and preferences outside the permitted set.
Use §2.2 for ties, freshness and the full comparison including losers.

For example, permit a 401-level ordinary bitmap on 900–1300 step 1 with
a 400-level RPI BTree, and the same bitmap on both. Charge two sockets
and respectively 1,602 and 1,604 level slots. At 1,602 only the first
fits. At 1,601 refuse both even though an unlisted pair of trees would
fit. Swapping stores is a distinct permission with equal resource cost.
A tie needs an explicit preference to produce a winner.

Resolve each role against its own native binding and declared domain.
Check storage kind and coordinates even at equal capacity. Keep shared
instrument, representations, analytics, publication settings and
aggregate limits. Follow [paired generation](depth-integrity-composition.md#64-role-specific-stores)
for identity and lifetime. This extension supplies no ranking evidence.

## 6. Consistency across book alternatives

**Implemented H01.5 and H02.5.** A decision is one observation of its inputs.
For every explicitly permitted option, require the returned concrete
specification to equal the option applied to the base. Compare input
snapshots across the whole decision. For each repeated binding identity,
compare canonical complete node content, including capabilities and
requirement findings, regardless of role or eligibility. Use the same
equivalence as joint and trade choices. Distinct bindings can differ.

A conflicting observation invalidates the decision before ranking or
construction. Dropping that alternative would allow availability or
preference to mask stale evidence. Reapply these checks during fresh
resolution before cache use. Keep the existing ordered permissions,
decision serialization and per-plan alias checks.

## 7. Linked depth consumers

**Implemented H01.6.** A single callback wire in §1.1 can serve several
[consumers](order-book-composition.md#3-consumer-driven-composition).
Derive their joint requirements from the selected [depth member](../../../../workshop/builder/depth.py)
and check them against the actual session and feed. Expose the links
on the derived compatibility report. Keep one callback, one charge for
the book and one owner for its mutable state.

| Selected use | Required from the same stream |
|---|---|
| Independent observation | Observation policy, native units and borrowed rows. No reconstructed view. |
| Best bid and ask | Committed reconstructed book, its instrument revision, exact field representations, store and declared domain. |
| Effective changes | The same publication and change-enabled specialization. Images and recovered replacements carry no incremental list. |
| All-side totals | Direct or prefix as selected, compatible valuation terms and exact quote scale on that publication. Retain the coverage flag. |

Intersect the requirements per owner before ranking. Check the
[declaration](../../../../workshop/components/declarations/examples/registry/depth.rs)
including configuration, representation and conditional capabilities.
For example, a store match cannot establish that the binding supplies
prefix analytics or the selected quantum. Trace a failed obligation
to its consumer, provider and conflicting field. Keep unavailable proof
distinct from contradictory exports. Never infer full liquidity from
capacity or treat requested settings alone as verified guarantees.

Follow [paired authority](depth-integrity-composition.md#62-independent-publication-and-retirement)
for revocation. A shared type or identical sequence cannot connect an
ordinary publication to an RPI consumer. Keep links within the callback
lifetime even when a writer receives the formatted result. These are
derived uses of the existing [static calls](../../../../workshop/builder/generate_depth.py).
They require no new Registry candidates, receipt fields or runtime bus.

Generated depth sessions consume JSON feed controls and construct the WebSocket
and optional snapshot HTTP transports with native defaults. Match their
exported configurations to the declared defaults and reconcile the socket
payload ceiling with both frame and message capacities. HTTP body limits
and snapshot request weight constrain separate resources. The explicit
Bitget USDC selection must agree with the exported route product. Other
product defaults come from the native decoder; the feed export supplies
no independent normalized product for those selections.

## 8. Measured choice of an analytics parameter

**Implemented H02.6.** Apply [Builder §§5.4–5.11](DESIGN.md#54-parameter-resolution)
only on an explicit request to choose between direct and prefix totals
for the generated Bybit level-50 [E08 workload](../../../../workshop/benchmarking/composition/README.md).
Hold the exact fixture and portable release projection fixed. Compare
scheduled completion p99 at one requested rate, 1,000 or 10,000 frames/s.
The instrumented sink measures computation through financial result
commit. It cannot rank stdout performance, recovery, other stores or
profiles. Ordinary pinned plans and the E08 runner retain their behavior.

[Benchmarking](../../../../workshop/benchmarking/matched.py) owns campaign
validation and the matched contrast. Require an audited, applicable
campaign with current projection, host and revision evidence. Compare
generated direct to generated prefix in run order. Prefix wins if
its p99 is below 90% of direct in each run. Direct wins if prefix
exceeds 110% of direct in each run. Apply the protocol strictly to
positive raw times before rounding. Equality at
either boundary, a split direction or one small difference is
inconclusive. A repeat of the same experiment and a comparison across
parameters answer different questions.

Builder owns admissibility and the decision. A signal can choose only
between eligible, explicitly permitted options. Record the baseline
separately and explain its use on absent or inconclusive evidence.
Never silently convert rejected evidence into absence. Preserve §6
consistency and §2.2 freshness across both plans and the evidence.
Keep provenance on the decision. Selecting the same concrete plan
keeps its normal recipe. No benchmark or optimizer runs during selection.

### 8.1 Agreement across declared rates

A caller operating at both supported depth
rates can require a winner to satisfy §8 independently at each rate.
Retain two applicability scopes and their original ordered comparisons
from one audited campaign. If either comparison is inconclusive, or
the directions differ, retain the admitted explicit baseline. This
conjunction assigns no relative weight to either workload. A caller
requesting one rate keeps the existing decision and identity.

## 9. Native subscription payload ceilings

For the fixed trade choices in §3, measure
a caller's outbound byte ceiling on each native subscription text emitted
by one owner. Use the ordered request strings exported by the native
preparation path. The limit applies before ranking and is distinct from
the socket's inbound frame capacity and the owner's callback allowance.
Do not infer venue policy or rewrite the message to satisfy a limit.
