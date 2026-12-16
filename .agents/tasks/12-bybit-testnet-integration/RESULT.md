# Batch 12 result — G05 §A only

## Source evidence proposal alongside 11.8

[Independent-source manifest v2](SOURCE-MANIFEST.md) at `2f943b54`
extends the [ownership draft](SOURCE-OWNERSHIP.md) with a versioned
schedule, immutable session references, authority checks, synthetic
trace expectations and resource budgets. Design only. No schema reader,
multisource runtime or exchange access. G05-B remains gated.

## Ownership review alongside 11.4

Reviewed the [source ownership amendment](SOURCE-OWNERSHIP.md) on local
main against `dfdc2cb6` and settled G04 `7fe9f141`. Supplied patch SHA-256
`a09905f1324cd56980d47f6e7dd23b3d3d361a3d8b08cf4e48b521870c7d97b9`.
The architect performed independent read-only review before and after
integration. The coordinator applied the checked documentation patch,
refined its contracts and verified local references. The other three
parallel reviewers examined G04 correctness and conformance. See
[Batch 11.4](../11-order-lifecycle-and-composition-benchmarks/RESULT.md#corrective-revision-114)
for the shared verification matrix and single-owner measurements.

The [register](CAPABILITIES.md) now records spot and option Trade WS
cancellation preparation separately from wire evidence. Verified
the helper and budget test in [orders.rs](../../../workshop/components/connectivity/auth/tests/orders.rs).
Rechecked the existing synthetic manifest and its 89-byte payload.
No source table, lease, multi-lane harness, capture or new dependency was
implemented. No ownership cost or native capability has been measured.
The amendment remains a proposal and §B remains gated.

Offline review completed 2026-12-16 on local main. Input
`265f93664fa796dd40b30de32dd262556ced393b`. Reviewed the supplied
contract after git apply --check and application. Patch SHA-256
`c2f1d12c20b60006e01925d38f5bf95f4e6f9e074acfe35b7c910d0b85523089`.
The [evidence contract](G05-A.md) and [fixture and capability register](CAPABILITIES.md)
are the deliverables. [Review and entry decision](REVIEW.md).

- Reviewed the repository's synthetic, public and historical inputs and
  official V5 documentation. No admitted native private captures. No
  Testnet account, permissions, listings, latency or financial effect
  verified. No credential access or exchange operations.
- Checked the example's JSON against the exact literal in the pinned
  source. SHA-256 of the UTF-8 bytes between JSON fences excluding the
  final newline is
  `c38337e2827f2d19cbb4e9dbb38c05c2d72270ce94ba30ba9dbead277d9a8b68`.
  Verified source and lockfile hashes against the baseline and checkout,
  payload length 89 and payload digest, request, operation, success,
  venue and client IDs and separation of ACK from financial expectations.
  This was a consistency check without a native capture or new decoder.
- [Batch 11.3](../11-order-lifecycle-and-composition-benchmarks/RESULT.md#corrective-revision-113)
  at `83b8783c4798b5b07651a721baec0bf7d590753e` supplied the settled
  source for F1–F6. Both locked profiles passed 61 execution contract cases,
  plus 10, 32 and 61 auth cases with orders alone, HTTP and WS respectively.
  The combined all-feature run also selected the documented fixtures.
  Counts overlap. Multi-lane traces 1–4 remain design checks, without a
  runnable multi-owner adapter. Trace 5 passed in the G04 suite.
- Checked local document links and headings, Git whitespace and the
  existing documentation build. No generated or private fixture added.

**§B remains closed.** No G05 implementation, native session, OKX work
or Hyperliquid adoption. No orders were submitted or require cleanup.
