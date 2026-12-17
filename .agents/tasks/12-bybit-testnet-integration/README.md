# Batch 12 — Bybit Testnet execution integration

**Offline §A executed. Sections B–D remain gated.** Baseline local
main `76651144`, settled Batch 11.2 implementation `376fadf4`.
This plan grants no access to credentials, network peers or accounts.
No exchange capability has been verified during planning.

## Objective and readiness

Demonstrate exactly which Bybit Testnet operations can be correlated with
private evidence and reconciled after a lost reply. Produce a capability
matrix with replayable evidence and explicit gaps. Scope the broader
[roadmap](../ROADMAP.md) G05 entry to Testnet. Preserve Demo and OKX
behavior and tests. Defer OKX G06, generated execution G07, durable
recovery, worker changes and robot development. [G08 offline review](../13-hyperliquid-testnet-integration/README.md)
proceeds independently outside this batch.

| Input | Established locally | G05 gap |
| --- | --- | --- |
| [G01 and G03](../../../workshop/components/connectivity/auth/README.md) | Scoped signing, budgets, REST order calls, private and Trade sessions, prepared operations and reply classification | [REST probes](../../../workshop/components/connectivity/auth/src/rest.rs) lack scoped order and execution history. Private pushes borrow raw frames. Native access and permission limits unknown |
| [SDK](../../../workshop/sdk/src/execution.rs) and [G02](../../../workshop/components/execution/src/lib.rs) | Separate identities, exact terms, reports, fills and account validation | Native field mapping, account mode, listing revisions, fee currency and units need proof |
| [G04](../11-order-lifecycle-and-composition-benchmarks/RESULT.md) | Bounded in-memory ownership, staged joins and dispute fences | [Existing bridge](../../../workshop/components/connectivity/auth/src/tracked.rs) is test-only. No native ordering, completeness or restart guarantees |

Follow [execution connectivity §§2–4](../../design/live/networking/execution-connectivity.md),
[financial representations](../../design/live/numerical/numerical-representation.md),
[testing environments](../../design/live/execution/testing-environments.md),
[G03](../10-market-state-topologies-and-orders/03-order-operations.md)
and [G04](../11-order-lifecycle-and-composition-benchmarks/01-order-lifecycle.md).
The current no-access restriction overrides any earlier access language.
Retain existing G04 source requirements. If the venue cannot supply a
required proof, document that gap and propose a separate amendment.

## Public verification

Use the [public spot procedure](PUBLIC-SPOT.md) for a separately
authorized clock and BTCUSDT Testnet listing observation. No account,
private route or order permission follows. Sections B–D remain gated.

## Work order

See the [offline evidence contract](G05-A.md) for the fixture inventory,
source authority table and reconnect cases. The [source ownership
draft](SOURCE-OWNERSHIP.md) proposes an opt-in G04 interface and
acceptance traces for review. Approval and §B prerequisites remain open.

One [G05 assignment](01-bybit-testnet.md) owns acceptance. Agree on
the evidence schema and authority table first. Scoped query and native
decoder work can then proceed independently against frozen fixtures.
One integrator owns public interfaces, manifests, shared fixtures,
composition and final acceptance. Serialize shared-target builds and
isolate measurements. Review the offline integration before proposing
any native session. Keep all Batch 12 work scoped to Bybit.

Report exact commits, fixture identities, capability decisions, redacted
traces, missing proofs, measurements and unresolved orders in RESULT.md.
Require independent review of source precedence, cancellation and evidence
handling in REVIEW.md. Repeat affected checks after corrections. Offline
completion alone leaves native acceptance outstanding.
