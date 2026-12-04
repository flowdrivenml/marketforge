# Task Artifacts

## 1. Purpose

Automatically generate concise execution reports and reviewable code
attachments from actual implementation and verification results.

Artifacts enable independent review without requiring remote publication
or manual reproduction of source code.

Git remains the authority for implementation history.

## 2. Artifact Policies

| Policy | Generated Artifacts |
|---|---|
| `none` | Concise conversational report |
| `standard` | Result report, cumulative diff, applicable revision diff |
| `extended` | Standard artifacts and relevant supporting evidence |

Use `standard` by default.

Generate only artifacts applicable to the requested operation.

## 3. Artifact Organization

Store artifacts alongside the original task specifications.

~~~text
.agents/tasks/<batch>/
├── README.md
├── 01-<task>.md
├── 02-<task>.md
├── RESULT.md
├── CHANGES.diff
├── REVIEW.md
├── REVISION.diff
├── AMENDMENTS.md
└── evidence/
~~~

| Artifact | Responsibility |
|---|---|
| `RESULT.md` | Current implementation and verification summary |
| `CHANGES.diff` | Complete task-specific implementation changes |
| `REVIEW.md` | Independent review findings |
| `REVISION.diff` | Changes introduced by the latest revision |
| `AMENDMENTS.md` | Explicitly approved requirement changes |
| `evidence/` | Additional verification and benchmark evidence |

Create optional files only when applicable.

Do not generate empty reports or unnecessary directory structures.

## 4. Revision Identity

Establish the relevant Git revisions before generating artifacts.

| Revision | Meaning |
|---|---|
| Original baseline | Repository state before task implementation |
| Previous implementation | Implementation state before the latest revision |
| Current implementation | Current task-specific implementation |
| Tested revision | Exact implementation evaluated during verification |
| Integrated revision | Result of local integration, where applicable |

These revisions may differ.

Preserve their exact commit identifiers in `RESULT.md`.

Do not use `origin/main` as the task baseline unless it actually
represents the starting implementation state.

Preserve the original baseline across subsequent revisions.

## 5. Task-Specific Changes

Implementation attachments must contain authorized task changes rather
than every modification present in the repository.

Prefer generating diffs from an isolated task or integration branch
containing the relevant implementation history.

Before generating attachments:

- Confirm the original baseline.
- Identify task-specific implementation commits.
- Inspect unrelated user and agent changes.
- Confirm the current implementation revision.
- Establish whether integration introduced additional changes.
- Preserve the relationship between the diff and tested implementation.

If unrelated commits entered the working branch, use an appropriate
task-specific comparison.

Do not blindly compare the current branch against `origin/main`.

Do not exclude unrelated changes solely by filtering filenames when
authorized and unauthorized modifications affect the same files.

If a complete task-specific comparison cannot be established safely,
report the limitation instead of generating a misleading attachment.

## 6. Cumulative Implementation Diff

Generate `CHANGES.diff` mechanically using Git.

The cumulative comparison represents:

~~~text
Original task baseline
          |
          v
Current task implementation
~~~

Illustrative command:

~~~bash
git diff \
    --no-color \
    --no-ext-diff \
    --no-textconv \
    --find-renames \
    --full-index \
    --unified=5 \
    "$BASE_COMMIT" \
    "$IMPLEMENTATION_COMMIT" \
    > "$TASK_DIR/CHANGES.diff.tmp"
~~~

The agent resolves the actual variables.

Inspect and validate the generated attachment before replacing
`CHANGES.diff`.

Preserve the previous valid attachment if generation fails.

The diff should include applicable:

- Added source files.
- Removed source files.
- Modified implementations.
- Renamed and moved files.
- Added and modified tests.
- Configuration changes.
- Dependency and build-system changes.
- Relevant documentation changes when authorized.

Include sufficient surrounding code context for independent review.

Do not manually reconstruct, summarize, or rewrite the Git diff.

## 7. Incremental Revision Diff

For subsequent revisions, generate `REVISION.diff`.

The comparison represents:

~~~text
Previous task implementation
              |
              v
Revised task implementation
~~~

Use the same generation principles as the cumulative diff.

~~~bash
git diff \
    --no-color \
    --no-ext-diff \
    --no-textconv \
    --find-renames \
    --full-index \
    --unified=5 \
    "$PREVIOUS_COMMIT" \
    "$IMPLEMENTATION_COMMIT" \
    > "$TASK_DIR/REVISION.diff.tmp"
~~~

Regenerate the cumulative `CHANGES.diff` after every implementation
revision.

The incremental attachment must represent the latest corrections,
while the cumulative attachment represents the complete task outcome.

Do not replace the original task baseline with the previous revision.

## 8. Attachment Integrity

Generated attachments must correspond to identifiable implementation
revisions.

- Preserve actual Git diff output.
- Include additions and deletions.
- Preserve rename and file-mode information.
- Do not silently truncate large changes.
- Do not recursively include previously generated artifacts.
- Exclude unrelated repository changes.
- Report omitted binary or generated artifacts.

A textual diff may identify binary changes without containing their
complete binary contents.

Generate binary patches or additional source attachments only when
explicitly required.

If a diff is unusually large, retain the complete local attachment
and optionally generate smaller subsystem-specific attachments.

Do not silently replace the complete diff with a summary.

## 9. Result Report

Generate `RESULT.md` using a concise structure.

~~~markdown
# Execution Result

## Identity

- Task:
- Status:
- Original baseline:
- Implementation revision:
- Tested revision:
- Integration branch:

## Implementation

- <Completed functionality>
- <Important implementation changes>
- <Relevant source locations>

## Task Outcomes

| Task | Status | Implementation Commit |
|---|---|---|

## Acceptance Criteria

| Criterion | Result | Supporting Evidence |
|---|---|---|

## Verification

| Command | Exit Status | Result |
|---|---|---|

### Test Summary

- Passed:
- Failed:
- Ignored or skipped:
- Unavailable checks:

## Significant Decisions

- <Decisions made without explicit architectural guidance>

## Review

- <Independent review outcome, when performed>
- <Required corrections and their status>

## Latest Revision

- Previous implementation:
- Current implementation:
- Resolved findings:
- Remaining findings:

## Limitations

- <Blockers, incomplete requirements, and unverified behavior>

## Git

- Local integration:
- Remote publication:

## Attachments

- `CHANGES.diff`
- `REVISION.diff`, when applicable
- Additional evidence, when applicable
~~~

Omit irrelevant sections.

For standalone tasks, a separate task outcome table is unnecessary.

Record actual verification commands, exit statuses, and reported
test counts. Do not invent unavailable counts.

Keep the report focused on information required for independent
technical review.

## 10. Extended Evidence

Generate additional evidence only when explicitly requested or
necessary to substantiate an important result.

~~~text
evidence/
├── verification.txt
├── benchmarks.md
└── artifacts/
~~~

Relevant evidence may include:

- Actual verification output.
- Benchmark measurements.
- Profiling reports.
- Compatibility matrices.
- Generated source code.
- Dependency graphs.
- Before-and-after repository inventories.
- Financial conformance results.
- Failure and recovery traces.

Preserve actual command output and process exit statuses.

Record workload, environment, and implementation revision for
performance measurements.

Store large artifacts separately when appropriate, recording their
locations, sizes, and checksums.

Do not generate extensive evidence merely to populate a template.

## 11. Failed & Incomplete Implementations

Generate applicable artifacts even when execution is blocked, fails,
or remains incomplete.

Clearly distinguish:

- Verified implementation.
- Unverified implementation.
- Work-in-progress changes.
- Failed verification.
- Unavailable dependencies.
- Unresolved requirements.

Incomplete changes may be preserved through identifiable local
work-in-progress commits.

Do not label an unverified revision as the tested implementation.

Do not discard useful changes or failure evidence merely because
acceptance criteria were not satisfied.

## 12. Security & Confidentiality

Inspect artifacts before sharing or publishing them.

Git diffs can contain sensitive information in both added and
removed lines.

Never expose:

- API keys or access tokens.
- Database credentials.
- Private runtime configuration.
- Sensitive environment variables.
- Private datasets or unnecessary market-data captures.
- Unrelated confidential information.

If sensitive material is present, prevent its disclosure.

Produce an explicitly identified sanitized attachment when necessary.
Record that content was omitted or redacted without exposing it.

A sanitized attachment must not be presented as a complete,
unmodified Git diff.

Do not claim an attachment is safe merely because it was
generated mechanically.

## 13. Storage & Git Policy

Generated implementation attachments remain local by default.

Keep generated diff files and large evidence artifacts outside
version control unless explicitly requested.

Git already retains the underlying source changes.

Use appropriate local ignore rules or authorized repository ignore
rules to prevent accidental inclusion of generated attachments.

Do not ignore the entire task directory: original task specifications,
approved amendments, and other maintained task materials may require
version control.

Preserve result and review records locally or commit them when
authorized by the task.

Generate implementation commits before generating attachments.

Do not include generated attachment files in subsequent implementation
diffs.

Do not record a commit's own final SHA within that same commit.

Retain the Git revisions required to regenerate task attachments,
including revisions referenced by previous reviews.

## 14. Revision History

After each revision:

1. Preserve the original baseline.
2. Identify the previous implementation revision.
3. Establish the current implementation revision.
4. Repeat affected verification.
5. Update `RESULT.md`.
6. Regenerate `CHANGES.diff`.
7. Generate the latest `REVISION.diff`.
8. Preserve review findings and their resolution status.

Git history retains previous source implementations.

Do not accumulate redundant complete copies of every diff by default.

Keep previous attachments separately only when explicitly requested
or necessary for an ongoing review.

## 15. Final Handoff

Report the available artifact paths and implementation revisions.

The usual independent-review package consists of:

~~~text
README.md
RESULT.md
CHANGES.diff
~~~

Include individual task specifications when the assignment is
decomposed.

For subsequent revisions, also provide:

~~~text
REVIEW.md
REVISION.diff
AMENDMENTS.md
~~~

Include only applicable files.

Do not reproduce large source diffs in the conversational response.

Do not upload, push, publish, or otherwise transfer attachments
without authorization.

## Core Principle

Generate reviewable implementation evidence mechanically rather than
asking agents to reproduce code manually.

Keep artifacts concise, accurate, local, revision-specific, and
sufficient for independent technical review.
