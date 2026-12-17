# 03 · Choose an admitted book and output layout by resource cost

**Verified on local main.** See the [execution result](RESULT.md).

H02/H04. Own `workshop/builder/joint.py` and `test_joint.py`. Use [Compatibility §§2, 4, 6](../../design/workshop/builder/COMPATIBILITY.md) and [execution topology §§11.1–11.5](../../design/workshop/builder/execution-topology.md). Follow the [common contract](README.md).

Joint selection already resolves explicit store/output pairs, checks their evidence and applies ceilings and a preference. Add an optional caller-ordered objective over existing configured units (reserved book slots, writer threads, queue lines). Rank eligible alternatives lexicographically by minimized counts. Honor explicit pair preferences among equal best costs. Retain ambiguity on unresolved ties. Expose the costs and selection reason from the checked plans without introducing measurements or implicit priorities.

- [x] Reject unknown or duplicate dimensions. Omitting the objective reproduces current decisions byte for byte. Preserve input freshness, every losing alternative and unsupported writer diagnostics. An explicit objective changes decision identity even when the ordinary selected artifact is identical.
- [x] On the existing OKX prefix fixture, compare dense-inline (802 slots, zero threads/lines) to BTree-writer (800 slots, one thread/four lines). Changing first priority changes the winner. Nonwaiting, zero-thread, slot ceilings, unavailable proof and an unsupported store/placement always constrain eligibility before ranking.
- [x] Exercise equal costs, no survivor, a stale losing finding and changed objective on warm import/build. Match both winners to direct assessments and the existing inline/writer trace. Regress staged placement and E08 single/both-rate choice. The objective conveys no throughput, latency, or memory-in-bytes estimate.
