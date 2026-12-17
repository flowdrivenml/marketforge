# 01 — H04.2 Isolate output for dense books

## Objective and dependencies

Let an ordinary OKX prefix consumer require a dense grid and nonwaiting
callbacks together. H02.3, E07 and H04.1 are available. The [single-book
generator](../../../workshop/builder/generate_depth.py) already separates
storage specialization and output. Start independently.

## References

- [Execution topology](../../design/workshop/builder/execution-topology.md#113-dense-stores-with-isolated-output)
  §§11–11.3 and [compatibility](../../design/workshop/builder/COMPATIBILITY.md) §§1–2.2, 4.
- [Book composition](../../design/workshop/builder/order-book-composition.md) §§1–5
  and [Builder](../../design/workshop/builder/DESIGN.md) §§7.9–7.11, 8.6–8.11, 10.2–10.8, 11.4–11.8.

## Skills and ownership

Use the [batch skills](README.md#skills) with Python admission,
differential and asynchronous lifecycle checks. Own [depth admission](../../../workshop/builder/depth.py),
placement and joint policy, their tests and single-writer terminal
controls. Keep new fixtures private to these tests.

## Requirements

Admit both dense variants per §11.3 through direct, sequential and joint
requests. Reuse the current writer and inline oracle. Preserve every
other fixture restriction, existing explicit pairs and default source.
Exclude new threads beyond the existing writer, alternative stores,
cross-owner changes, automatic domain inference and performance ranking.

## Acceptance criteria

- [ ] With tree 400 and bitmap 900–1300 step 1 writers permitted,
  799 slots refuses both, 800 admits only tree and 802 leaves a tie
  resolved by explicit bitmap preference. Exercise linear too. Reject
  old decisions recording a now obsolete refusal.
- [ ] After a successful build, a dense-only request still refuses 801
  slots, zero writer threads or three queue lines. Reject malformed
  grids. Keep unsupported-writer and unlisted-fallback regressions
  using a valid vector store. Reject nested placement in pairs.
- [ ] Compare direct and selected plans, assessments, native exports and
  emitted sources. Distinguish inline and queued builds. Compare healthy
  traces and exact analytics, then exercise the §11.3 off-grid revocation.
- [ ] Cover pending reads, broken and stalled pipes, terminal refusal with
  a held receiver and bounded drain. Assert initiating errors and process
  status. Repeat joint, placement, terminal and paired regressions.
