# Batch 33 execution result

**Verified on local main.** The baseline was `a83e1e7a52d99019c1f26261b68485be70fb703c`. The tested and integrated implementation was `802a5dc3c02e2eed5f8ff96cfa98ea1b4cfde102`. Four independent workers used isolated worktrees. Combined controls ran as their producers integrated, then repeated on main. The evidence commit follows the implementation.

## Delivered assignments

| Assignment | Commit | Outcome |
|---|---|---|
| [01](01-provider-proof.md) | e67739e4 | Every bound occurrence supplies exactly its declared keys and matches its candidate identity/revision. Optional unresolved findings, mandatory proof and incompatible findings retain their meaning. Reconstructed depth requires the original one-loopback-generation declaration, including after deserialization. |
| [02](02-connection-partitions.md) | 7cf6cf4f | Normalized same-owner and different-owner pairs constrain the actual logical-to-physical partition. The checks compose with isolation, queue/socket limits and native payload size. Valid unsatisfiable requests retain explicit refusals. |
| [03](03-joint-resource-choice.md) | 4872f8a2`, `d6701913 | The caller's ordered objective minimizes configured costs across admitted store/output pairs. A preference applies among equal best pairs. Existing hard constraints and unsupported-writer diagnostics precede ranking. |
| [04](04-archive-delivery.md) | 61b8affd | An in-memory recording session retains a pending set UUID and stable per-position IDs across rollback or lost acknowledgment. A conflicting existing row fails checksum/readback in the same transaction. Concurrent delivery retires the set once. New forced observations obtain new identities. Existing receipts and caller-owned final transactions retain their semantics. |

Execution used tasks, testing, local Git and documentation with the design sections in each assignment. Updated Builder and Conformance guides and internal contracts. The three decision briefs remain pending.

Isolated workers additionally verified 51 distinct provider controls, 52 partition controls, 28 joint controls and 17 archive/retirement controls. Mutation tests that initially exercised the earlier plan-mutation guard were corrected to deserialize the modified synthetic input, then repeated. Legacy comparisons included six plan/receipt byte checks on three OKX layouts/limit selections, both the two- and five-layout trade decisions, and two joint decisions of 28,555 and 42,828 bytes.

## Combined controls

| Control | Producer revision at start | Integration run | Main repeat |
|---|---|---|---|
| A | 1a0ceac4 | 3 passed | 3 passed |
| B | 1a0ceac4 | 4 passed | 4 passed |
| C | 1a0ceac4 | 3 passed | 3 passed |
| C-db | 1a0ceac4 | 1 passed | 1 passed |

- **A.** OKX admits dedicated sockets at 77 bytes and shared at 118. Bitget co-location of 0/2 with 0/1 separated selects the hybrid isolating 1. Three constructed assessments match ordinary pinned builds. Removing B03.1 from a losing owner leaves its sibling intact and blocks selection, import and warm construction. The OKX differential selected one ignored Rust test and the fixed SBE control checked each selected case marker.
- **B.** On the same OKX fixture, slot-first selects BTree-writer (800 slots, one writer, four lines). Thread-first selects dense-inline (802, zero, zero). Both match direct and staged receipts. Required proof and an altered one-generation declaration refuse admission. The Bybit cap-two writer/cap-three handoff and synthetic two-rate winner/staleness controls passed.
- **C.** Both stages used C04 driver SHA-256 `d1f1fdfd2b76329302181fdafcced96907d581686e54df39990cfc4946c4b35b`. The double committed Exhausted then lost acknowledgment. Retry returned the same checked row. Completion added the remaining five attempts once. Readback preserved order, outcomes and markers; inspection made zero peer calls and a fresh ledger missed all six. Cancellation, retirement and a real PostgreSQL round trip used the existing bounded controls. The database test used the pre-migrated testing database and outer forced rollback.

## Verification

| Main regression selection | Exit 0 |
|---|---|
| Builder plan, compatibility, linked consumers and trade bindings | 53 passed, 2 deselected |
| Trade choice, trade relations, request bytes and OKX pair | 52 passed |
| Joint selection, staged placement and analytics choice | 62 passed |
| Conformance history and retirement, Builder shared-trio history and completion | 28 passed, 2 deselected |
| Guarded Registry proof/veto (trade and depth) and archive rollback | 3 passed |

These selections cover 198 distinct tests. Combined checks overlap with regressions and are counted separately. Used `python -m pytest -c forge/pyproject.toml -q -s` with explicit affected files and `-m 'not database'` by default. Guarded selectors used `-m database`. A ran again on the final main revision after a test-only fix. The initial joint freshness fixture hit the earlier post-discovery mutation guard. Rehydrating the synthetic changed plan exercised the intended stale-decision check. Worker and coordinator heavy operations shared a file lock. Cargo ran offline with one ordinary job, and generated builds retained the existing internal bound. Stores were local and artifacts were reassessed. Full selectors, command logs and temporary combined harnesses are in `/tmp/mf33`.

Ruff lint/format and strict Pyright passed on the changed Python files. Baseline/current comparisons on main matched all seven canonical decision snapshots, concrete plan snapshots and assessment contents. The same fixtures exercised the new guide examples. Internal documentation links and anchors were checked. No Rust or public site source changed.

The local cumulative attachment is `CHANGES.diff`, 42,930 bytes, SHA-256 `d53e3896a3a625791dd2a655af680ad6a28555e36e6ccf525c7547abd31cb100`. Reverse application checked cleanly against the tested implementation.

## Milestones and decisions

The [existing rubric](README.md#milestone-estimate-and-blockers) still gives **Builder 8/11 (72.7%) and Stage H 5/8 (62.5%)**. C05, C06 and D13 remain at 1. H01–H06 remain at 0.75 each. H07 remains at 0 and H08 at 0.5. M04 is met and M10 remains open. H01 gained per-provider coverage, H03 relational partition selection and H02/H04 deterministic resource ranking. Other component families, native partition constraints and representative measured choices remain. H05 strengthened delivery but still needs broader composition coverage and an approved reuse policy. H06/H07 require representative workload evidence and an evaluation budget. H08 still lacks approved multi-generation ownership.

No execution blocker remains. The [decision briefs](DECISIONS.md) recommend session-local verdicts with read-only historical inspection, versioned native retry if running multi-owner continuity is required, and approval for one bounded portable release/Thin-LTO timing study before any expansion to PGO or computational placement. No new performance or lifecycle authority was exercised.
