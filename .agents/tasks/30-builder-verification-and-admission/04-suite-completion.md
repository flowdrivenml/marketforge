# 04 — H05.5 and H08.4 Complete exact diagnostic suites

## Objective and dependencies

H05 and H08 already support exact local subsets. Add a way to determine
the full applicable set and execute only missing observations. Start
after 03 settles shared Ledger retirement and publication semantics.

## References

[Conformance](../../design/workshop/conformance/DESIGN.md#92-completing-an-existing-local-suite)
§§8–12, 14 and [Builder](../../design/workshop/builder/DESIGN.md)
§§11.2–11.14. Retain the fixture boundaries in
[paired](../../../workshop/conformance/paired_cases.py),
[trade](../../../workshop/conformance/trade_cases.py) and
[recovery](../../../workshop/conformance/recovery_cases.py) cases.

## Skills and ownership

Use [batch skills](README.md#skills) with scope, differential and
lifecycle tests. Take over Ledger and case modules from 03. Own Builder
verification entry points and focused coverage tests.

## Requirements

Implement §9.2 as an explicit opt-in operation. Keep strict boolean
`reuse`, subset lookup and forced execution unchanged. Select `CASES`
for the exact uniform OKX prefix pair, `Suite.fixture` for Bitget
hybrid and dedicated trio, and `select(..., None)` for matching Binance
and Bybit subjects. Preserve required single controls, profile guards
and re-resolution before and after execution. No new oracle, persistent
store, cross-session inference or blanket Live certification.

## Acceptance criteria

- [x] Check exact order and counts on cold, partial and warm sessions
  with peer counters. Exercise conditional writer cases, fixed and
  Decimal inputs, initial and post-gap weights and reset variants.
  Reject mixed pairs, shared trios and mismatched fixtures before build.
- [x] Show lookup never starts peers, forced runs still execute and
  incomplete subsets never certify the suite. Preserve failed veto after
  a pass and distinguish execution error from missing and failed cases.
- [x] Change subject, control, harness or environment and prevent stale
  reuse. Reject recheck drift even when warm. Cancel a partial fill and
  verify no staged observations survive.
- [x] Run the affected verification modules and 03 controls. Demonstrate
  the [combined reset example](README.md#combined-acceptance) on real
  loopback releases. Use fixtures for the remaining scheduling matrix.
