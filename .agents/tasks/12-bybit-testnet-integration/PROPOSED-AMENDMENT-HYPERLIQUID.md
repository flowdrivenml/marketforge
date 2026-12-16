# Proposed roadmap amendment — Hyperliquid Testnet

**Historical proposal, outside Batch 12.** The [Stage G roadmap](../ROADMAP.md#stage-g--execution)
at `2c312da9` adopts G08 as an independent priority alongside G05,
defers G06 and splits G07 by accepted venue. See [Batch 13](../13-hyperliquid-testnet-integration/README.md)
for offline review. The original proposal below is retained for provenance.
No implementation, signing, wallet access or network authority follows.

## Proposed changes to execution work

| Item | Proposed disposition | Dependencies |
| --- | --- | --- |
| G08 | Evaluate Hyperliquid Testnet as a separate venue, starting with one perpetual instrument | B01, B02, G04 and a reviewed venue-specific capability and identity contract |
| G06 | Retain OKX Demo implementation and evidence. Defer native acceptance pending availability | G04 |
| G07 | Consider generated composition separately for each accepted venue | G04, C06 and acceptance for that venue |

The committed roadmap at `76651144` couples G07 to G05 and G06.
Decide the G07 change independently. G08 would neither gate G05 nor
inherit Bybit acceptance. Revisit the authenticated venue list in
[execution connectivity](../../design/live/networking/execution-connectivity.md)
and [testing environments](../../design/live/execution/testing-environments.md)
only if approved. The [public roadmap](../../../ROADMAP.md) makes no
venue acceptance claim.

## Evidence required before scheduling

- Establish native Testnet metadata, asset identity, precision and order
  constraints, collateral and position semantics, account eligibility
  and simulated funding availability. Keep spot and additional markets
  separate until justified.
- Review environment separation, trading account, signer, delegated
  wallet and subaccount identities. Require independent offline signing
  vectors, redaction, nonce ownership across concurrent writers and
  restart behavior. Key custody and persistence decisions remain TBD.
- Map native acknowledgments, order status, executions, fees, history
  limits and reconnect evidence to G02–G04. Document any unprovable
  ordering or coverage. Reuse typed transports and exact financial
  representations where compatible. Review contract changes separately.
- Require synthetic, read-only and authenticated Testnet stages with
  distinct approvals. Evaluate saturation, cancellation, recovery,
  allocations and disabled-path isolation. No Mainnet, real funds,
  automatic fallback, autonomous replay or shared production secrets.

Remaining decisions include staffing, nonce coordination, supported
wallet models and acceptable evidence for reconciliation.
