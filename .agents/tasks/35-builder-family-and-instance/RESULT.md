# Batch 35 execution evidence

**Tasks 01–05 verified and integrated on local main.** The execution baseline was `aade1af3670f589031a88d8bce3b395c4db2f6e2`. The integrated implementation and main verification revision was `3b27a3524e948dc1374c9287367070f8a8efcaab`. The five isolated assignment lanes started together. A sixth worker owned combined checks. B ran when 03 integrated, C when 04/05 integrated and A when 01/02 integrated. Cargo, releases, links and integration tests shared a single serialized lane with one Cargo job. Sources and locked dependencies were local. No performance campaign, P3 evaluation, PGO, deployment, independent review or publication ran.

## Assignment outcomes

| Task and commit | Evidence |
|---|---|
| [01](01-family-coverage.md) · `cf867137` | Mapped supported trade and depth constructors against all nine global constraint categories. Cold resolution, import and warm construction reject a contradictory control guarantee on the losing RPI option. The selected valid plan keeps its ordinary assessment. A separate trade admission witness prevents H01 closure. |
| [02](02-depth-admission.md) · `7a018d22` | Depth checks the JSON control guarantee, native transport defaults, WebSocket frame ceiling and explicitly requested Bitget USDC product. The focused selector refused four independent modified exports and admitted a valid stream-only input. A separate main control resolved a real linear USDC depth plan and refused the same plan with a USDT route product. Other normalized products remain under native authority. |
| [03](03-native-eligibility.md) · `a6a790d3` | Using the same catalog, both OKX spot singletons prepared the expected request for their respective public/business endpoints. The distinct-symbol mixed group returned the native profile error. Existing homogeneous generated dispatch remained valid. |
| [04](04-queued-recovery.md) · `3f8b515a` | The existing verification, missing-only completion and historical inspection entries accept an explicit queued comparison. Selection holds both plans to cap two and weight two and derives exactly two obligations. Default inline and cap-three scopes remain separate. Standalone selection checked three inventories and six refusals. |
| [05](05-instance-oracle.md) · `8a0611e4` | An inline direct control and queued prefix subject each exercised reset and pending-request close. The peer verified independent financial output, generation, retirement, writer drain and child exit under bounded waits. A separate gate verified cancellation and scope drift publish no successful observation. |

## Combined controls

| Checkout | Control | Tested revision at start | Pytest selection |
|---|---|---|---|
| int | A | `3b27a3524e` | 14 passed |
| main | A | `3b27a3524e` | 14 passed |
| int | B | `dd0fe018c0` | 1 passed plus 1 native Rust test |
| main | B | `3b27a3524e` | 1 passed plus 1 native Rust test |
| int | C | `83f32096cf` | 9 passed |
| main | C | `3b27a3524e` | 9 passed |

- **A.** Ran `test_family_admission::test_losing_depth_control`, `test_depth_transport`, the Batch 34 losing trade-owner foreign-pass control, `test_linked_consumers`, `test_pair_choice::test_wrong_role_and_stale_loser`, the absent/veto and two-rate construction selectors in `test_analytics_choice`, and `test_joint::test_objective_freshness`. Synthetic H02 controls exercise applicability, veto, provenance and ordinary receipt parity only.
- **B.** Ran Cargo's `marketforge-subscription --test protocol local_and_native_limits_and_incompatible_selections -- --exact` and `test_okx_pair::test_releases`. The latter runs and asserts one explicitly enabled `generated::pair::okx_pair::allocations` Rust control across both generated allocations.
- **C.** Ran `test_queued_recovery`, the cap-three `test_recovery_handoff`, weight-one `test_recovery_writer[1]`, v2 cancellation and owner-contract selectors, and `test_retirement`'s recovery-prefix, queued-worker and recheck-cancel controls. Each round launched the new queued comparison four times total, twice per script including its inline control. The first reset observation was reused by missing-only completion. Fresh-session lookup missed, warm completion reused both observations and read-only inspection started zero peers.

The reset delivered the initial 2,000-cent bid quote total and a fresh 5,000-cent replacement, with the ask total at 4,800 cents throughout. Both sides retained bounded coverage. The close script held the second HTTP request pending, verified its connection closed when the WebSocket retired, and observed terminal invalidation with no extra publication or accept. Both scripts stayed in generation one. Two real queued-scope receipts were compared in both directions against a controlled inline error scoped to a real inline obligation. Storage for this comparison was a transaction double.

| Main subject | Recipe | Executable SHA-256 | Assessment ID |
|---|---|---|---|
| direct inline | `f76f127cb1f788d179f389eb01385624be3cac729a8e54e428d56f6ab12faa2b` | `6c9cd37e6308475a0dc1e17ef3f8d67f64167f09ad1990976f60f11f75d0d9bd` | `94822c64558a01a9036bbfa229aaa7ff8acee43725309902a488b3556c778aa8` |
| prefix writer | `6de6eb1d993b6b5220e0b1499cdd827096099d4352b34d87babcd028f2575ea9` | `4a311db05fec9cf53b8a29ac7f049903af265b70998188bfc5abe89c9e531a54` | `2edddb585eb6248015e3fc9ea48b62cfe9dbed732ef325b766ba5e1513379917` |

Both subjects retained the same recipe, executable and assessment identities across integration and main. Main supplementary controls returned **7 passed** for exact historical shapes, strict publication, uncertain commit, suite inspection, proof and legacy selection, plus **1 passed** for guarded archive rollback. Three controlled legacy receipt rows written by baseline code (early, fresh, reset) decoded with their original checksums after integration and on main. The established native declaration/source provenance includes Rust test source changes; historical rows keep their original identities. Ruff lint/format, strict Pyright, Rustfmt, targeted locked Cargo check and Clippy passed. All 117 internal links in the 11 affected documents resolved. The cumulative diff passed `git diff --check`. The updated Builder and Conformance guides describe the opt-in boundary.

The local cumulative [CHANGES.diff](CHANGES.diff) covers 50,914 bytes from the execution baseline through the tested implementation. SHA-256 `208d212cf11c251c11a3691848a4f65802aab7d09f858ff06e80c66ecd3ee899`. Reverse application checked cleanly at that revision. The tracked execution record contains the selected controls, hashes and coverage limits. Local raw transcripts are under `/tmp/mf35`.

## Milestones and audit readiness

The [existing rubric](../32-builder-constraints-and-lifecycle/README.md#builder-estimate-and-remaining-milestones) yields **Builder 8.5/11 (77.3%) and Stage H 5.5/8 (68.75%)**. C05, C06 and D13 remain at one each. M04 remains met and M10 open.

| Milestone | Credit | Evidence still needed |
|---|---:|---|
| H01 | 0.75 | The native Bitget socket truthfully reports a 4,194,304-byte frame limit and refuses a request for 4,194,305 bytes. With only the advertised limit raised to 4,194,305, trade admission accepts that request despite unchanged native defaults. The trade path needs coherent capability/configuration checks with cold, import and warm evidence. Its production admission was outside task 02's depth-only ownership. |
| H02 | 0.75 | A second eligible matched ordinary implementation/parameter choice with current comparable evidence. No additional existing campaign was supplied. |
| H03 | 0.75 | Representative native eligibility changing a real generated allocation. The current request takes one feed. User decision required on explicit mixed-feed semantics and the intended venue/product scope. |
| H04 | 0.75 | A demonstrated computational bottleneck and matched evidence justifying another placement. |
| H05 | 1 | P1 remains satisfied for the added exact comparison. Historical passes do not suppress a new session's missing work. |
| H06 / H07 | 0.75 / 0 | P3 compiler evaluation and PGO remain deferred. |
| H08 | 0.75 | Decide the representative complete-instance scope. Queued REST retirement now has evidence within generation one. Cross-generation REST retry would require separate approval for budget lifetime, stale-response fencing and retirement. P2 retains its existing OKX WebSocket scope. |

The supported implementation is ready for a **comprehensive Builder audit** against the recorded baseline, constructor/constraint map, independent oracles, reproducible commit range and explicit gaps. Start the audit with the trade capacity witness and trace cold/import/warm enforcement before considering H01 closure. Treat H02 evidence, H03 allocation scope and the H08 complete-instance boundary as open items. A comprehensive audit has not been performed in this execution.
