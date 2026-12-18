# 01 · Validate the evidence behind verified findings

**Verified on local main.** See the [execution result](RESULT.md).

**Ready on execution authorization. H01.** Own `workshop/builder/compatibility.py`, proof-specific tests and the proof-validation portion of `plan.py` only if necessary. 03 owns D13 admission. Follow the [common skills and controls](README.md) and [Compatibility §§1, 6](../../design/workshop/builder/COMPATIBILITY.md).

Batch 33 checks each occurrence's declared keys and candidate identity. The graph still accepts a supplied finding labeled verified without checking its cases and references. Use the existing scope, digest and candidate matching rules in Registry and the findings assembled by `plan._findings`. Keep Registry responsible for discovering and assessing the complete current set.

- [x] At derived report access and fresh admission reject a claimed verified requirement with no cases, a foreign requirement/binding/provenance, uncovered expected digest, unrelated reference or current non-pass. Identify occurrence and requirement. Distinguish structural consistency of supplied references from authoritative completeness.
- [x] Preserve valid declared/unresolved paths including no DB and disabled heartbeat. A current failure vetoes; an execution error prevents verification. Import and warm build must repeat discovery, including losing options. A valid sibling cannot compensate for a corrupt occurrence.
- [x] Exercise one trade graph and a paired depth graph, a legitimate guarded Registry verification and adverse control, old snapshot and assessment bytes on identical inputs. Use synthetic mutations for permutations. Keep Registry, case shapes, and receipt schemas stable.
