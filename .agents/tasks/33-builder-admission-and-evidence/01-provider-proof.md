# 01 · Account for proof at every provider occurrence

**Verified on local main.** See the [execution result](RESULT.md).

H01. Own `workshop/builder/compatibility.py`, the shared admission boundary in `plan.py` if needed, and focused compatibility tests. Read [Compatibility §§1–2, 6](../../design/workshop/builder/COMPATIBILITY.md) and [Builder §§4, 6](../../design/workshop/builder/DESIGN.md). Dependencies and skills are in the [batch plan](README.md).

Discovery in `_findings` enumerates declaration requirements. In `assess_graph` the loop visits supplied findings, and the final missing-provider check pools keys across occurrences. Validate the complete set of findings against each bound declaration before aggregating. A sibling's valid proof can otherwise hide an omission in a rehydrated report. Preserve legitimate unbound callback sinks.

- [x] Remove a finding from just one of two owners with the same requirement. Add an undeclared key in a second control. Refuse each malformed graph and identify the role and requirement. Cover repeated trade feeds and a depth pair.
- [x] A present unresolved finding remains admissible when optional, rejects when mandatory, and an incompatible finding still vetoes. Preserve legitimate shared providers and the heartbeat feedback path. Exercise fresh resolution, report access after deserialization, imported decisions and warm construction with inconsistent discovery.
- [x] Valid unconstrained and constrained snapshots and ordinary receipts match the baseline on identical inputs. Run affected cases in `test_plan.py`, `test_compatibility.py` and the existing guarded registry veto controls when available. Derive checks once at the common boundary. Keep persisted record shapes and Registry authority intact.
- [x] Check the stored node identity/revision against the existing candidate derivation. For D13 reconstructed depth, check the selected declaration's existing one-loopback-generation constraint used by generated code. Exercise missing/altered declarations across single and paired owners. Preserve native zero retries and run the cap-three handoff as the H08 integration control. See [depth integrity §11](../../design/workshop/builder/depth-integrity-composition.md).
