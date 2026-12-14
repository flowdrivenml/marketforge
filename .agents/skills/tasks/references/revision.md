# Task Revision

## 1. Purpose

Improve an existing implementation through authorized corrections,
review findings, and approved task amendments.

Preserve implementation history, repeat affected verification, and
regenerate code attachments for subsequent review.

Revision is an iterative continuation of an existing task.

## 2. Revision Inputs

Inspect the available:

- Original task specifications.
- Current `RESULT.md`.
- Current `REVIEW.md`.
- Existing implementation and relevant tests.
- Explicitly approved amendments.
- Applicable architectural references and explicitly authorized skills.

Establish:

- Original task baseline.
- Previously tested implementation revision.
- Current repository state.
- Authorized correction scope.

Do not assume the current implementation matches the reviewed revision.

## 3. Revision Authorization

Accept revision requirements through:

- Explicitly selected review findings.
- User-provided correction instructions.
- Approved task amendments.

For example:

~~~text
Revise 01-workshop-foundation using REVIEW.md.
~~~

Or:

~~~text
Revise 01-workshop-foundation.

Apply REV-01 and REV-03.
Defer REV-02.
~~~

When the user requests revision using the complete review, address
blocking findings and required corrections.

Optional recommendations require explicit inclusion unless they are
ordinary supporting changes necessary for an authorized correction.

Do not automatically implement every improvement suggested during review.

## 4. Finding Validation

Before applying a correction:

1. Identify the reviewed implementation revision.
2. Locate the affected source and relevant tests.
3. Confirm that the reported problem remains present.
4. Determine whether subsequent changes affect the finding.
5. Establish the smallest appropriate correction.

If a finding is obsolete, incorrect, or already resolved, record
the actual condition rather than implementing an unnecessary change.

Review findings are evidence-based proposals, not infallible
implementation instructions.

## 5. Corrections vs Amendments

Distinguish revision categories.

| Category | Meaning |
|---|---|
| Correction | Restore compliance with existing requirements |
| Improvement | Refine implementation while preserving its contract |
| Amendment | Introduce or modify an authorized requirement |
| New task | Implement functionality outside the original assignment |

Corrections and authorized improvements remain within the existing task.

Amendments require explicit user authorization and must be recorded
without silently rewriting the original requirements.

Substantial new functionality should normally become a separate task.

## 6. Amendment Record

When approved requirements change, retain a concise amendment record:

~~~text
.agents/tasks/<batch>/AMENDMENTS.md
~~~

Example structure:

~~~markdown
# Task Amendments

## AMD-01 — <Title>

- Authorization: <User-approved instruction>
- Affected requirements: <Original requirements>
- Change: <Approved modification>
- Acceptance criteria: <Added or modified conditions>
~~~

Create this file only when requirements actually change.

Do not create amendments for ordinary bug corrections or implementation
decisions that preserve the original contract.

## 7. Revision Planning

Reassess affected architectural requirements according to `architecture.md`.
Preserve the original architectural baseline and explicitly approved amendments.

Determine automatically:

- Affected components and interfaces.
- Dependencies between corrections.
- Independent revision opportunities.
- Required regression coverage.
- Integration consequences.

Use parallel workers when corrections are sufficiently independent
and the selected execution policy permits it.

Keep related corrections together when separating them would increase
coordination or introduce inconsistent intermediate states.

Follow the assigned execution reference for delegation and integration.

## 8. Implementation

Apply the authorized corrections.

- Preserve valid existing functionality.
- Reuse established implementation mechanisms.
- Address the underlying defect rather than suppressing its symptoms.
- Update or add relevant regression tests.
- Avoid unrelated refactoring.
- Preserve existing financial, architectural, and execution contracts.
- Record significant decisions and remaining limitations.

Do not modify tests merely to accommodate incorrect implementation.

Do not weaken acceptance criteria to make a revision appear successful.

## 9. Reverification

Repeat verification affected by the corrections.

Select applicable:

- Regression tests for identified defects.
- Original acceptance criteria.
- Affected component tests.
- Shared interface and integration checks.
- Relevant feature configurations.
- Numerical and temporal correctness checks.
- Performance measurements.

Previously successful verification may remain applicable only when
the revision does not affect its assumptions or evaluated behavior.

Record actual commands, exit statuses, test counts, and limitations.

Do not present stale verification results as evidence for changed code.

## 10. Finding Resolution

Track the outcome of each reviewed finding.

| Status | Meaning |
|---|---|
| RESOLVED | Correction implemented and verified |
| PARTIAL | Correction remains incomplete |
| BLOCKED | Required resolution depends on unavailable prerequisites |
| DEFERRED | Finding intentionally excluded from this revision |
| OBSOLETE | Subsequent changes made the finding inapplicable |
| DISPUTED | Inspection did not substantiate the finding |

Record supporting evidence for resolved, obsolete, and disputed findings.

Do not mark a finding resolved solely because code was modified.

Preserve original findings and their resolution history.

## 11. Git & Implementation History

Create coherent local revision commits.

Retain:

- Original task baseline.
- Previous implementation revision.
- Revision implementation commits.
- Current tested implementation revision.

Do not rewrite previous commits merely to conceal defects or produce
a cleaner development history.

Preserve unrelated user and agent changes.

If unrelated changes have entered the working branch, isolate the
revision and establish its actual task-specific commit range.

Follow mandatory Git safety requirements.

## 12. Implementation Attachments

Regenerate implementation attachments according to `artifacts.md`.

| Artifact | Comparison |
|---|---|
| `CHANGES.diff` | Original task baseline to current task implementation |
| `REVISION.diff` | Previous task implementation to current task implementation |
| `RESULT.md` | Current cumulative implementation and verification summary |

The cumulative diff must continue to represent the complete task outcome.

The revision diff must contain the latest authorized corrections,
not unrelated repository changes.

Generate attachments mechanically from Git.

Exclude generated review artifacts and sensitive information.

Do not recursively include previous diff files.

## 13. Result Update

Update `RESULT.md` with the current implementation outcome.

Include a concise revision entry:

~~~markdown
## Latest Revision

- Previous implementation:
- Current implementation:
- Approved findings:
- Resolved findings:
- Deferred or unresolved findings:
- Verification:
- Significant decisions:
- Limitations:
~~~

Retain meaningful previous revision identifiers and unresolved issues.

Git history remains the authority for previous implementations.

Do not accumulate redundant copies of complete result reports.

## 14. Subsequent Review

A completed revision does not automatically establish review acceptance.

Perform another independent review when required by the selected
review policy or explicitly requested by the user.

Review the incremental changes together with affected surrounding code.

Reassess the complete implementation when corrections affect shared
contracts, architecture, or fundamental correctness assumptions.

Do not repeatedly initiate revision and review cycles without
authorization.

## 15. Completion

Report concisely:

- Revision scope.
- Findings resolved, deferred, or remaining.
- Implementation changes.
- Verification results.
- Previous and current implementation revisions.
- Updated artifact locations.
- Significant decisions and limitations.

Keep changes local.

Do not automatically publish the revised implementation or begin
subsequent tasks.

## Core Principle

Improve existing implementations through controlled, traceable
iterations.

Preserve the original objective, correct actual defects, verify
affected behavior, and provide both cumulative and incremental
changes for independent review.
