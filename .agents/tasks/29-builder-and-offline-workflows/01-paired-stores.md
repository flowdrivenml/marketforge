# 01 — H01.4 and H02.4 Choose stores by book owner

## Objective and dependencies

Select an OKX ordinary grid without requiring the same domain for RPI.
H01.3, H02.3, C06, D11 and D13 already supply admission, homogeneous
choices and native books. [DepthPair](../../../workshop/builder/depth.py)
derives RPI from ordinary and the queued generator specializes once.
Start independently.

## References

- [Compatibility](../../design/workshop/builder/COMPATIBILITY.md#5-ordered-store-permissions-for-paired-books)
  §§1–2.2, 4–5 and [depth integrity](../../design/workshop/builder/depth-integrity-composition.md#64-role-specific-stores)
  §§6–7.
- [Book composition](../../design/workshop/builder/order-book-composition.md)
  §§1–5 and [Builder](../../design/workshop/builder/DESIGN.md) §§4.3–4.11, 5, 8, 10–11.

## Skills and ownership

Use the [batch skills](README.md#skills) with Python model, differential,
numerical and terminal lifecycle checks. Own paired depth, store choice,
depth branches of [planning](../../../workshop/builder/plan.py), paired
generation, uniform verifier guard and focused tests. Leave trade
planning to 02 and inventory interpretation to 04.

## Requirements

Implement the ordered permissions and concrete specification in §5
and §6.4. Reuse existing store validation and native discovery per role.
Preserve dual ownership and the shared output contract. Exclude new
placement choices, inferred grids, cross-products and mixed H05 evidence.

## Acceptance criteria

- [ ] Exercise the §5 budget example including equality, one socket,
  warm-cache refusal and a swapped tie with and without preference.
  Reject duplicate, invalid and unlisted choices. Check both dense variants.
- [ ] Compare direct and chosen bindings, roles, dispatch, cost, sources
  and assessment. Reject swapped owners, wrong equal-sized grids and
  stale losing evidence. Preserve homogeneous identities on equal inputs.
- [ ] Compare each generated stream with its matching single under
  interleaving. Exercise a price outside the grid on each owner separately.
  Verify revocation, unaffected tree behavior up to shutdown and bounded
  writer retirement. Repeat paired, placement, joint and verifier controls.
