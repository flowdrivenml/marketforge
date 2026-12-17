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

**Proposed H01 scope.** Apply [Builder §§4.3–4.11](DESIGN.md#43-requirement-and-guarantee-matching)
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

Check each actual connection against its owner and selected contracts.
For example, the SBE classifier and projection must serve the same
request group. A depth publication and revocation must reach the same
stream's consumer. Distinguish data, control and lifecycle relationships.
The heartbeat feedback path through a socket and projection is legitimate.
A blanket acyclicity check on runtime wiring would reject working plans.
Use typed relationships to validate structure. Human-readable wire values
are presentation, not a grammar.

Retain the cause of each refusal at its source occurrence or aggregate
constraint. Keep incompatible evidence, missing mandatory proof and
unresolved optional proof distinguishable. A passing count contributes
no conformance evidence. Report every contribution in stable role order.

### 1.2 Aggregate limits and identity

Use two independent optional ceilings per diagnostic. Count configured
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
