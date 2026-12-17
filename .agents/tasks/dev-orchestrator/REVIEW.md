# Development orchestrator review

## Recovery follow-up

**ACCEPTABLE.** A separate reviewer inspected the coordinator, comparison
helper, guide and tests for `2250d4d3` against `96cce48b` on local main.
The supplied patch addressed two edge cases. Regression tests
failed on the original coordinator and passed after the corrections.

- An ignored file is invisible to the clean-checkout test. Fast-forward
  now refuses to overwrite it. The collision test checks both the original
  content and unchanged main, then preserves the file and resumes.
- Two assignments may restore the starting implementation. A successful
  empty cumulative comparison now falls back to the last reviewed
  assignment. Failed Git comparisons and empty individual comparisons
  still stop without replacing the prior evidence.

The read-only review confirmed that a failed integration remains resumable
and only a successful empty batch diff triggers one fallback. No required
corrections remained. The coordinator ran the [checks](RESULT.md) with
fake providers. Dispatch policy is unchanged.

## Original review

An independent reviewer inspected the isolated implementation and tests
during development. The coordinator recorded the findings below. The
review used tasks and testing with the boundaries in
[repository structure](../../design/platform/repository-structure.md)
§§1, 2, 8 and [Workspace](../../design/workspace/README.md) §§2, 6.

## Findings and disposition

- Empty selectors could expand scope. Explicit validation now rejects them.
  Approved plans are reprojected and newly introduced dependencies stop dispatch.
  Linked Batch 14 prerequisite and design references are resolved.
- Transient rate limits no longer imply quota exhaustion. Claude workers
  receive no shell. Git and verification can be mediated by the coordinator.
- Post-review commits must preserve candidate inputs. Historical audits
  tolerate generated local diffs. The coordinator archives comparisons,
  checks attachment destinations and protects tracked evidence.
- Missing required routes now prevent the first dispatch. A configured
  reviewer that becomes unavailable leaves a resumable checkpoint.

The reviewer accepted the final two targeted corrections after rechecking
the earlier fixes. Review was read-only against worktree sources before the
final commits. The coordinator ran the [verification](RESULT.md) on the
integrated revision. No live hosted-provider review was performed.
