# 01 — H01 · Check the providers of each trade callback

**Status: verified on local main.** See the [execution result](RESULT.md).

## Scope and ownership

C05, C04 and the Batch 31 OKX exporter are available. Own trade binding
selection and the trade branch of compatibility in [plan.py](../../../workshop/builder/plan.py)
and focused tests. 03 consumes existing plan records. Keep request budgets
out of this validator. Use [batch skills](README.md#execution-contract)
with Python, graph mutation and differential checks.

[Builder](../../design/workshop/builder/DESIGN.md) §§3.4–3.8, 4.2–4.11,
6.2.1 and [compatibility](../../design/workshop/builder/COMPATIBILITY.md)
§§1, 3, 6–7 require the selected logical positions and socket-local
providers to agree. Check the actual
[declaration](../../../workshop/components/declarations/examples/registry/trades.rs).
Discovery already checks decoder projections, but ordinary equality
can accept a boolean for a count or revision. Derived report access
checks a narrower set of obligations than discovery.

## Acceptance

- [x] Apply consistent typed checks at discovery and on derived report
  access. Match each owner's ordered native selections, local count,
  endpoint, acknowledgment configuration and deadline, optional SBE
  classifier, frame requirement and borrowed atomic projection. Check
  each instrument's native unit, revision, signedness and decoder scale
  against its actual providers. Identify the owner/role and failed field.
  Use canonical typed configuration and existing bindings.
- [x] On the Batch 31 OKX pair with different scales, exchange two
  singleton decoders or acknowledgment contexts. On a Bitget fixture
  change count or revision from integer one to true, change a scale
  or lose an atomic/borrowed capability. Include a freshly rehydrated
  inconsistent plan and inconsistent discovery before import or warm
  construction. Assert refusal before compilation. A well-formed
  rejected alternative still participates in evidence consistency.
- [x] Preserve independent owner findings, optional unresolved proof,
  mandatory proof refusals, shared SBE local index two and hybrid
  ownership. Compare valid old/new snapshots and C06 receipts on the
  same inputs. Keep generated source and the shared trade case shape.
- [x] Run affected cases in `test_plan.py`, `test_allocation.py`,
  `test_compatibility.py` and `test_trade_choice.py` under
  `workshop/builder/`, plus the new mutation cases. Supply A.
