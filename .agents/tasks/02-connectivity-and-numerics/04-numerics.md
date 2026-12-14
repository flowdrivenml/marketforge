# C01 — Exact numerical representations

## Objective

Introduce reusable SDK numerical contracts alongside Decimal compatibility, direct signed 64-bit fixed-point decoding and integer ticks.

## Context and references

- [Numerical representations](../../design/live/numerical/numerical-representation.md) §§1–6, [SDK](../../design/workshop/sdk/DESIGN.md) §§3–5, 8 and [batch ownership](README.md).
- Inspect `domain/canonical/{numeric,trade}.rs`, `domain/instrument/spec.rs` and `normalization/decimal.rs` under Shared. Reuse compatible semantics without pulling all of Engine into SDK or changing historical behavior.

## Skills

`tasks` for planning only.

## Dependencies

A02 and existing Shared definitions. A03 for Live. Synthetic field fixtures suffice independently of exchange connectivity.

## Requirements

- Separate decoding, representation and financial normalization. Bind zero-origin scale, exact quantum, range, signedness and checked intermediate arithmetic per field at composition or initialization. Use authoritative tick metadata. Preserve distinct price, quantity units and timestamp semantics.
- Support applicable decimal, integer and scientific text and explicitly specified binary mantissa/scale inputs. Decode fixed-point and tick values directly without mandatory Decimal, floating-point or allocated strings. Reject malformed, out-of-range and inexact values explicitly. Keep contract types open to additional representations without implementing speculative variants.

## Verification and acceptance criteria

- [ ] Shared cases compare against independently calculated exact values over common domains. Include signed extrema, adjacent overflow, intermediate overflow, invalid exponents, binary bounds, missing or invalid metadata and non-divisible values.
- [ ] Live composes different field representations simultaneously without a global selector. For quantum `0.05`, `12.35` yields 247 ticks and `12.36` fails. Verify independent quantity scale and exact round trips. No transport required.
- [ ] Existing Shared decimal and Lab normalization tests pass with unchanged canonical types. Inspect minimal builds for dependency cycles and unwanted networking or Engine dependencies.
- [ ] Run equivalent field decoding workloads over common valid domains, separating initialization, malformed inputs and range failures. Compare throughput only after proving numerical equivalence.

## Out of scope

Exchange message decoding, trade normalization, alternate origins, approximate analytics, exhaustive integer widths and new canonical financial families.
