# 04 — H04 · Make staged placement honor the admitted book and output

**Status: verified on local main.** See the [execution result](RESULT.md).

## Scope and ownership

H02 store decisions, E07 and the Batch 31 recovery writer are available.
Own [placement.py](../../../workshop/builder/placement.py) and staged
placement tests. Use [joint.py](../../../workshop/builder/joint.py) and
direct resolution as controls. See [topology](../../design/workshop/builder/execution-topology.md)
§§6, 10–11.5 and [compatibility](../../design/workshop/builder/COMPATIBILITY.md)
§§2, 4, 6. Use [batch skills](README.md#execution-contract) with Python,
admission and warm-cache checks.

Today the staged entry rejects an entire store if it cannot support a
writer. The joint entry can accept explicitly permitted inline output for
that same store. Also, the staged writer branch checks inputs and nodes
without requiring the returned plan to have the requested writer placement.

## Acceptance

- [x] For an eligible single prefix fixture, retain a rejected writer
  alternative when the chosen store supports inline only. Use the same
  supported fixture boundaries and cost units as joint selection.
  With OKX vec-binary, allow explicitly permitted inline, refuse
  writer-only, and refuse both when nonwaiting is mandatory. A preference
  cannot make a rejected alternative eligible.
- [x] For Bybit recovery prefix BTree, admit one writer/four lines and
  20,000 slots. Check local and executable ceilings independently.
  Require exact concrete specification, admissible status, common inputs
  and canonical evidence on the selected writer. Substitute a fully
  formed inline plan with the same nodes or alter typed node evidence.
  Refuse on fresh selection and warm construction before any build.
- [x] Compare direct, staged and joint assessments on the existing
  writer fixture and on the inline-only store. Preserve native book
  ownership, legacy accepted decisions and unsupported nonfixture
  refusals. No new output type, queue or computational worker.
- [x] Run affected `workshop/builder/test_{placement,joint,recovery_writer}.py`
  controls, including unsupported combinations, stricter output ceilings
  and obsolete evidence. Supply C.
