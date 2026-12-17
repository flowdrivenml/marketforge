# 02 — H02 · Require agreement across the two E08 depth rates

## Scope and ownership

H01 admission, D11 and the Batch 31 audited E08 selector are available.
Own [Benchmarking's contrast](../../../workshop/benchmarking/analytics.py),
[Builder's request and decision](../../../workshop/builder/analytics_choice.py),
focused selection tests and the E08 consumption note. Follow
[compatibility](../../design/workshop/builder/COMPATIBILITY.md) §§2.2, 6–8.1,
[Builder](../../design/workshop/builder/DESIGN.md) §§5.4–5.11 and
[Benchmarking](../../design/workshop/benchmarking/DESIGN.md) §§5–7, 9.
Use [batch skills](README.md#execution-contract) with paired numerical
comparisons and synthetic campaign fixtures.

The current selector answers a question about one rate. Add an explicit
caller request requiring the same admitted mode to win at *both* 1,000
and 10,000 frames/s on the unchanged Bybit level-50 workload. Reuse
the existing three paired comparisons independently at each rate.
There is no general cross-workload ranking policy to implement.

## Acceptance

- [ ] Resolve all permitted candidates and check their shared evidence.
  Audit the same immutable clean-revision campaign once per decision,
  retaining independent host/release checks, current recipe projections
  and generated arm identities. Keep ordered trials, raw p99 pairs,
  signal and reason for each rate. Recheck on construction/import.
- [ ] Score a measured choice only when both sets pass the existing
  strict integer ±10% rule in the same direction. Test both directions,
  opposite signals, equality at a boundary and one inconclusive rate.
  With two eligible options and valid inconclusive evidence retain the
  explicit baseline. Preserve absent evidence, sole survivor, proof veto
  and empty eligibility semantics. A malformed supplied campaign fails
  even if a candidate is pinned. Exclude rate pooling and interpolation.
- [ ] A changed trial in the second cell invalidates a warm decision
  even when the winner stays the same. Preserve the existing single-rate
  request and decision bytes. Same concrete winner produces the ordinary
  recipe/assessment. Pinned construction still has no campaign dependency.
- [ ] Use `workshop/builder/test_analytics_choice.py`, including
  `test_one_rate_only`, and the non-database
  `workshop/benchmarking/test_matched.py` controls. Reuse the reduced
  synthetic campaign only in tests. No campaign execution or new timing.
  Supply B.
