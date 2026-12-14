# Batch 03 implementation review

## Latest independent review

**ACCEPTABLE** for `f377f29659f2f66a23f716dcb663ac30f37a3c50` against previous implementation `6c436d34012327fcd4c88969bc5ea5edbf1d57a4`. Reviewers inspected the incremental changes and affected contracts. The original review follows.

The protocol reviewer checked all nine XML layouts, Bitget request and reply scope, row identities, precision and the pending transport operations. All 27 targeted cases passed independently. The final change hoisted argument extraction ahead of candidate scanning on both control and data paths. The reviewer accepted it after 16 additional passing cases. Native behavior remains unverified.

The evidence reviewer checked 12 artifact hashes and reproduced two issues. Both were corrected in `b0ae021e` and independently accepted on recheck.

- **REV-E1, resolved.** Human database status could print success alongside a missing Workshop schema. Success now requires initialization, complete schemas and current migrations. CLI tests cover each missing namespace and the healthy case.
- **REV-E2, resolved.** A measurement could be reused with a different successful case with compatible builds. The canonical scope digest now binds verification identity, configuration and revision. Negative cases include valid alternate database keys. Old rows remain readable and ineligible for comparisons.

The coordinator verified persistence and reran combined checks. Existing workflow fixture type diagnostics are unchanged. Registry backup coverage was outside the requested status checks. Local benchmark files must be retained separately. No outstanding required corrections.

## Original reviewed revision

Baseline `6360c63e15cf507628a9a6c0cbe2128edf1c409b`. Integrated implementation `6c436d34012327fcd4c88969bc5ea5edbf1d57a4`. Two independent reviewers covered the protocol and development-tooling changes. The coordinator consolidated the findings and performed final verification.

## Findings

### REV-01 — Protocol identity and acknowledgment time

**Required correction, resolved in B04.** The initial Binance classifier could accept a fabricated partial-depth event, substitute a nested payload for a raw record or misidentify merged derivatives. Request handling also needed protection against clock regression. Tighten identity, validate market and pair at their native locations and reject regressing timestamps.

The reviewer rechecked `ca6d4cc0` and the merged catalog. Regression cases cover malformed spot envelopes, numeric derivatives identifiers, forced-order pair and instrument, stale confirmations and regressing clocks. URL binding is distinct from acceptance.

### REV-02 — Multiple observations and subscription scopes

**Required correction, resolved in B04 and Live.** Preserve nested OKX liquidation details with their instrument. Distinguish product-wide Bitget liquidation subscriptions from filtered ones. Keep per-record Gate ticker identities. The combined Bitget positive fixture now uses an update. The reviewer verified the corrected cases and checked the eligible SBE layouts against the official XMLs.

### REV-03 — Typed evidence identity

**Required correction, resolved in `be421770`.** Python equality conflated boolean, integer and floating settings. Compare canonical JSON with sorted keys and reject nonfinite numbers. Regressions distinguish true, 1 and 1.0, tolerate key ordering and reject incompatible stored configurations.

### REV-04 — Measurement provenance

**Required correction, resolved in `be421770`.** CPU identification was empty on the test host and the build description could miss changed compiler options. Record the processor model and fingerprint Cargo configuration, target, profile and compiler overrides. Re-review confirmed that changed build inputs change the identity.

### REV-05 — Requirement traceability

**Required correction, resolved in `36109fb4`.** The worked evidence path covered one numerical requirement. Add an explicit [requirement index](../../../workshop/conformance/README.md) mapping transport, catalog and protocol guarantees to concrete cases and applicability. Re-review confirmed the mapping. Ordinary test success does not imply persisted evidence or promotion.

## Assessment

| Area | Independent checks | Result |
|---|---|---|
| B04, B05 and joint composition | State transitions, clock handling, framing, catalog merge, synthetic protocol and loopback binaries including 27 rerun cases | Accepted |
| B07 | Concrete declarations, isolated consumers, conditional properties and dependency boundaries | Accepted |
| B09 | Generic suites, compiler diagnostics, negative control, typed identity and persistence test logs | Accepted |
| B10 | Shared primitives, workload preflight, isolation, provenance and comparison safeguards | Accepted |

Reviewers used source, build graphs, logs and selected test binaries. The coordinator ran database checks and measurements. Native exchange acceptance, production deployment and hardware profiling were outside the verified scope. See [execution results](RESULT.md) for the final command matrix.

## Outcome

**ACCEPTABLE**. No unresolved blocking defects or required corrections.
