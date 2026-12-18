# Research tracking and provenance

This page records the implemented [R03–R05 contracts](IMPLEMENTATION.md#6-r03--explicit-result-registration).
The previous content at this path was an unrelated Batch 09 task prompt
preserved in Git at `680f5798`. It supplied no tracking contract.

## 1. Local evidence

A [project](PROJECTS.md) owns its UUID, notebooks and selected source files.
The [snapshot service](../../../forge/lab/tracking/__init__.py) publishes a
run in the separate experiment tree. Retain the run UUID, manifest digest,
metric definitions and units, tagged values, inputs, source evidence and
artifact identities. Inspect the complete publication again before registration.
A published run remains local until the researcher explicitly submits it.

Study storage is independent of snapshots. A selected trial binds a specific
[definition](../optimization/STUDIES.md), backend version, trial, parameters,
objectives and constraints. The count at selection can differ from the count
observed at registration. Retain both. An uninspected count is unknown.

## 2. Registered history

[Migration 0028](../../../forge/shared/database/sql/core/0028_research.sql)
stores append-only project and result identities in PostgreSQL. The
[registration service](../../../forge/lab/tracking/registry.py) binds one
result to each project and run pair. The canonical payload is at most 8 MiB.
It contains the declared metadata and digests. The files remain in their
owning storage. Registration neither uploads artifacts nor authorizes their
execution.

A retry must present the original snapshot and matching declaration. The
winning transaction owns the registration-time observation. Reuse that
observation when checking an exact retry, even after the study advances.
Reject a different declaration for the same project and run. A failed
transaction leaves the local run available for another explicit attempt.

## 3. Inspection and comparison

On read, validate the stored digest, identity and nested result structure.
Keep missing evidence visible. Compare original input fingerprints, metric
definitions and evaluation conditions separately from trial parameters,
constraints, environment and source changes. A reproduction link names an
earlier result in the same project. It documents the researcher's intent
and supplies no independent evidence of equivalence.

The [operator workflow](../../../docs/content/research/studies.md) covers
offline continuation and registration. The [kernel regression](../../../forge/tests/integration/cli/test_handoff_kernel.py)
uses fresh kernels and a substituted publication lookup. The
[registry tests](../../../forge/tests/integration/test_research_registry.py)
use the guarded database with rollback. An installed schema on a target
registry needs a separate migration operation.
