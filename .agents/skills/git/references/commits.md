# Git Commit Management

## 1. Purpose

Organize implementation changes into coherent, meaningful, and
traceable commits according to the selected Git workflow.

Commit boundaries should support independent review, regression
investigation, revision, and safe integration.

## 2. Commit Policies

| Policy | Behavior |
|---|---|
| `none` | Leave implementation changes uncommitted |
| `task` | Commit each completed and verified task |
| `checkpoint` | Commit coherent implementation milestones as they become ready |
| `final` | Create one final implementation commit for the complete assignment |

Use the selected policy throughout execution.

Commit frequency is independent of publication frequency.

Creating a commit does not authorize pushing it.

## 3. Commit Granularity

A commit should represent one coherent engineering change.

Prefer boundaries based on:

- Completed functionality.
- Independently meaningful corrections.
- Architectural responsibilities.
- Stable interface changes.
- Verified implementation milestones.
- Independently reviewable refactoring.

Do not create commits based solely on elapsed time, file count,
or arbitrary implementation progress.

Include relevant tests and supporting configuration changes with
the implementation they verify.

### Task Commits

Use one or more coherent commits for each completed task.

Example:

~~~text
feat(workshop): establish component SDK
feat(workshop): implement component metadata
feat(workshop): implement filesystem registry
feat(workshop): add component scaffolding
~~~

### Checkpoint Commits

For substantial individual tasks, commit meaningful intermediate
milestones.

Example:

~~~text
feat(registry): implement component discovery
feat(registry): validate component identities
feat(registry): implement transactional promotion
fix(registry): handle interrupted promotion
~~~

A checkpoint must accurately represent its verification status.

Intermediate checkpoints need not satisfy the complete assignment,
but must not be presented as fully verified functionality.

### Final Commit

Collect the complete authorized implementation into one commit
after final verification.

During coordinated execution, workers may still require internal
commits for integration.

Preserve their implementation history when constructing the final
integration commit.

Do not rewrite existing shared history merely to enforce this policy.

## 4. Staging

Stage only changes belonging to the authorized assignment.

Before committing:

- Inspect modified and untracked files.
- Identify existing staged changes.
- Preserve unrelated modifications and their staging state.
- Inspect the selected diff.
- Confirm that no credentials or unnecessary generated artifacts
  are included.

Prefer explicit staging when the working tree contains unrelated work.

~~~bash
git add -- <task-related-paths>
git diff --cached --stat
git diff --cached
~~~

Avoid indiscriminate staging when unrelated changes are present.

If authorized and unrelated changes affect the same file, use safe
partial staging or isolate the implementation.

Do not commit pre-existing staged changes merely because they are
already present in the index.

## 5. Commit Messages

Use:

~~~text
<type>(<scope>): <description>
~~~

| Type | Purpose |
|---|---|
| `feat` | New functionality |
| `fix` | Correct defective behavior |
| `refactor` | Restructure without changing intended behavior |
| `perf` | Performance optimization |
| `test` | Testing changes |
| `docs` | Documentation changes |
| `build` | Build and dependency configuration |
| `ci` | Continuous integration |
| `chore` | Repository maintenance |
| `revert` | Reverse a previous change |

Examples:

~~~text
feat(workshop): add component metadata validation
fix(live): preserve state validity after sequence gaps
perf(parser): eliminate intermediate JSON allocations
refactor(engine): separate historical and live modules
test(registry): cover duplicate component identities
~~~

Use descriptive, concise messages explaining the actual change.

For significant changes, include a commit body describing relevant:

- Motivation.
- Architectural decisions.
- Compatibility implications.
- Important constraints.
- Task or review identifiers.

Example:

~~~text
perf(order-book): reuse depth update buffers

Retain scratch storage across accepted depth messages to avoid
repeated allocation during steady-state processing.

Preserve existing capacity and reconstruction guarantees.

Task: 03-order-book
~~~

Do not claim measured performance improvements without evidence.

## 6. Verification

Follow mandatory testing requirements.

Before accepting a commit as verified:

- Execute the relevant verification.
- Review the intended commit contents.
- Confirm that committed source corresponds to the verified state.
- Record unavailable or failed checks accurately.

For checkpoint commits, run focused verification appropriate to
the completed milestone.

For final implementation and integration, execute all required
combined verification.

Passing checkpoint tests does not establish correctness of the
complete assignment.

Repeat affected verification after subsequent corrections.

## 7. Work-in-Progress Commits

Incomplete commits are permitted when necessary to preserve work
or support an explicitly selected checkpoint workflow.

Clearly identify incomplete status.

Example:

~~~text
chore(registry): preserve incomplete promotion implementation
~~~

Do not present work-in-progress commits as verified implementations.

Do not publish incomplete checkpoints merely because a publication
policy is active.

Preserve meaningful failure information and outstanding requirements.

## 8. Task & Revision Traceability

When combined with the Tasks skill, retain identifiable:

- Original task baseline.
- Task implementation commits.
- Correction commits.
- Previous implementation revision.
- Final tested implementation revision.

Revision commits should describe the actual correction rather than
repeat the original implementation message.

Example:

~~~text
fix(registry): reuse authoritative metadata validation
~~~

A commit body may identify the corresponding review finding.

Do not amend or squash previous reviewed revisions if doing so
would invalidate required review references or implementation
attachments.

Keep generated diff attachments outside implementation commits
unless explicitly requested.

## 9. Coordinated Development

Workers commit changes within their assigned task branches.

The coordinator determines how verified worker changes enter the
local integration branch.

Preserve task-level traceability regardless of the integration method.

Workers must not independently publish their commits.

Do not create unnecessary intermediate commits solely to satisfy
an administrative workflow.

## 10. History Modification

Prefer additional correction commits once an implementation has
been reviewed or shared.

Amendment, interactive rebase, or squashing may be appropriate for
owned, unpublished commits when explicitly requested or required
by the selected integration policy.

Preserve:

- Existing user and agent work.
- Required implementation revisions.
- Active review references.
- Task dependency commits.

Never rewrite shared history or conceal meaningful verification
failures merely to produce a cleaner commit sequence.

## 11. Completion

Report concisely:

- Selected commit policy.
- Created implementation commits.
- Final tested revision.
- Outstanding uncommitted changes.
- Incomplete checkpoints.
- Significant verification limitations.

Publication is governed separately by the selected push policy.

## Core Principle

Commit coherent engineering changes at meaningful boundaries.

Preserve reviewability and implementation history without introducing
unnecessary commits, and keep local commit creation independent
from remote publication.
