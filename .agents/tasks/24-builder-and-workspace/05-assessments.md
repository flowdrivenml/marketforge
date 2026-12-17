# 05 — T06.1 Read historical Builder assessments

## Objective and dependencies

Project existing C05/C06 records into typed local inventory and detail
results for [06](06-builds.md). Own a new `forge/tui/build_inventory.py`
and dedicated service tests only. No shell, Textual or checkout imports
are needed for the reader. Start against the existing format in parallel
with 01–04. Apply the [batch boundaries](README.md#shared-exclusions).

## References

- [Workspace TUI](../../design/workspace/TUI.md#162-local-assessment-inventory)
  §§7, 11, 14, 16.2 and [Builder](../../design/workshop/builder/DESIGN.md)
  §§10.2–10.8 and 11.10.
- Follow the [publisher](../../../workshop/builder/artifact.py) and
  [canonical serialization](../../../workshop/conformance/evidence.py).

## Skills

Use the [batch skills](README.md#references-and-skills) with Python
filesystem boundaries, malformed records and publisher compatibility cases.

## Requirements

Provide bounded, deterministically ordered pages and detail lookup by
store kind and full receipt digest under the selected project root.
Expose explicit incomplete, unavailable and per-record error states.
Recheck references on detail retrieval. Validate the assessment envelope
(`selection`, `plan`, `artifact`, `compiled`, `composition`) and linked
manifest under §16.2. Project only fields needed by 06. Tolerate absent
later optional settings without inferring their values.

Ignore staging trees, intermediates, failure logs and unreferenced
artifacts. Never write, lock, open executables or resolve current plans.
Keep fixtures independent of Cargo, optional Lab support and a database.

## Acceptance criteria

- [ ] Match historical trade and depth examples with independently known
  digests. Preserve distinct assessments sharing an artifact and distinct
  recipes sharing a selection. Check page limits and stable keys.
- [ ] Exercise missing stores, partial scans, duplicate keys, invalid
  hashes and types, oversized files, symlinks, path escapes, replacement
  and removal. Retain unaffected rows and reject mismatched recipes.
- [ ] Verify read-only operation with no Workshop package installed.
  Supply fixtures and the typed result contract to 06.
