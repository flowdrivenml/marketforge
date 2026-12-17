# 06 — O01.2 Reopen a pinned study definition

## Objective and dependencies

Compare a requested study change in a fresh process without keeping
the original notebook session alive. O01.1 supplies canonical export,
digest and directional comparison. R01 and R02 provide the current
project and experiment root. This work needs no trial backend or result
registration.

## References

- [Optimization studies](../../design/optimization/STUDIES.md#10-reopening-an-offline-declaration)
  §§1–2, 4–6, 8–10 and [Lab optimization](../../design/lab/OPTIMIZATION.md) §§4–6.
- [Projects](../../design/lab/PROJECTS.md) §§1, 8–9.1 and
  [storage](../../design/workspace/STORAGE.md) §§3–9, 12.

## Skills and ownership

Use the [batch skills](README.md#skills) with Python, restart, exact
identity and filesystem lifecycle checks. Own [Lab optimization](../../../forge/lab/optimization/__init__.py),
study tests and the research notebooks guide. Reuse existing
[publication primitives](../../../forge/lab/tracking/files.py) without
changing tracking or importing an optimizer.

## Requirements

Provide explicit Python creation, reopening and digest-pinned preflight
per §10. Keep the existing pure comparison usable independently.
Document how to retain a trusted digest and check a requested change
after restart. Exclude discovery indexes, updates, trial databases,
objective execution, continuation and automatic registration.

## Acceptance criteria

- [ ] Execute the guide in a disposable project. Round-trip canonical
  bytes and digest in another process after relocation. Preserve exact
  nanoseconds, objective order and all §9 outcomes. An increased ceiling
  changes no stored bytes. A changed partition remains incompatible.
- [ ] Verify identical retry, changed revision or budget under an
  occupied key, foreign identity, stale or ambiguous project, simultaneous
  writers and interruption before commit. No partial baseline is readable,
  and existing or unknown destinations survive.
- [ ] Refuse missing, linked, oversized, malformed or replaced files,
  including a different valid export under the original UUIDs and digest
  expectation. Confirm reads never create directories or mutate the
  experiment tree. Repeat without scientific extras, registry or optimizer.
