# Batch 13 — Hyperliquid Testnet execution integration

**G08-A only. Offline contract and evidence review.** Baseline
`2c312da9`. This assignment grants no access to an exchange, wallet,
account or credentials. No venue capability is accepted by this work.

## Objective

Determine whether one candidate Hyperliquid Testnet perpetual can be
represented, validated and reconciled through existing Workshop contracts.
Deliver a reproducible synthetic case, a compatibility assessment and a
list of missing proofs in [G08-A](G08-A.md). Keep the candidate unverified
where listing or protocol evidence is absent.

## Context and dependencies

The [roadmap](../ROADMAP.md#stage-g--execution) prioritizes G08 and G05
independently. Neither venue requires the other's acceptance. Preserve
G06 evidence while authenticated OKX integration is deferred. Each G07
composition requires G04, C06 and acceptance for that specific venue.

Review [B01](../../../workshop/components/connectivity/websocket/),
[B02](../../../workshop/components/connectivity/http/) and the
[G04 lifecycle](../11-order-lifecycle-and-composition-benchmarks/01-order-lifecycle.md).
The [independent source proposal](../12-bybit-testnet-integration/SOURCE-OWNERSHIP.md)
remains under review. Existing simulated operations provide comparison
cases only. No account, funding or multisource implementation is needed
for this assessment.

## References

- [Hyperliquid execution design](../../design/live/execution/hyperliquid.md) §§3–10.
- [Execution connectivity](../../design/live/networking/execution-connectivity.md) §§2–4 and [testing environments](../../design/live/execution/testing-environments.md).
- [SDK execution types](../../../workshop/sdk/src/execution.rs), [G02 terms](../../../workshop/components/execution/src/lib.rs) and [G03 simulated orders](../../../workshop/components/connectivity/auth/README.md#simulated-orders).

## Skills

`tasks` for planning.

## Requirements

1. **Scope the instrument.** Separate environment, trading account,
   signer, delegated authority and subaccount using synthetic aliases.
   Record product, asset identity, symbol, specification revision,
   denomination, settlement, multiplier, price and size constraints.
   Determine which rules a fixed tick and lot can express. Flag any
   significant-digit or price-dependent rule requiring additional
   validation. Preserve exact values throughout.
2. **Trace the interfaces.** Locate every affected use of
   `Environment`, `ReplyTime`, account mode, order intent, client ID,
   response classification and lifecycle receipt. Identify branches
   that treat every non-OKX input as Bybit. Specify explicit venue
   discrimination and rejection of mismatched inputs before proposing
   an SDK extension. Preserve generic transports and independent
   selection of market-data components.
3. **Map evidence.** For each candidate operation distinguish local
   transmission, operation result, effective order state, identified
   executions and fees. Document source scope, ordering, tie semantics,
   history limits and cutover requirements. Keep missing or incomparable
   evidence unresolved. Specify which independent reference vectors,
   environment checks, signer ownership and nonce continuity proofs
   would be required before future signing work.
4. **Verify the example offline.** Record input provenance, revision,
   reproducible fixture identity and expected state after each event.
   Check exact quantities, fee signs, residual authority and outstanding
   obligations. Specify negative cases for venue confusion, stale
   terms, invalid precision, ambiguous replies, duplicate or conflicting
   fills and incomplete recovery. Distinguish exercised cases from
   proposed checks. Never infer a retry from an uncertain outcome.

Interface review, numerical analysis and lifecycle evidence review can
proceed independently against the same candidate. One coordinator owns
the final mapping and fixture. Obtain an independent review of financial
expectations and unsupported assumptions.

## Out of scope

No SDK or runtime changes, signing implementation, native session, order
submission, funding, production execution or real funds. Preserve G05
entry conditions. Public Testnet verification and authenticated acceptance
require separately scoped authorization. Defer spot, additional instruments,
generated execution and durable recovery.

## Acceptance criteria

- [x] Every claimed capability identifies its evidence and scope. Missing
  observations remain explicit. Synthetic checks confer no native acceptance.
- [x] Reviewers can reproduce fixture identity and expected transitions
  without an account. Each negative case identifies the required rejection
  or unresolved state and the facts that must survive.
- [x] The compatibility assessment names concrete consumers, proposed
  changes, remaining decisions and regression coverage for Bybit and OKX.
- [x] Record revision, actual checks, skipped cases and unresolved gates
  in `RESULT.md`, and independent findings and disposition in `REVIEW.md`.
  Verify local references and whitespace before integration.
