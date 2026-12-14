# Task Execution

## 1. Purpose

Execute authorized development assignments with minimal user intervention.

Automatically manage dependencies, delegation, implementation, verification,
local integration, and completion reporting.

Follow mandatory coding, testing, and Git standards.

## 2. Establish the Assignment

Before implementation:

- Resolve the specified task directory, if supplied.
- Read its `README.md` and explicitly assigned task specifications, or
  establish the assignment directly from the user request.
- Establish the authorized scope and acceptance criteria.
- Resolve applicable architectural context according to `architecture.md`.
- Load only explicitly selected specialized skills.
- Inspect the repository state and required dependencies.
- Record the original implementation baseline.

A directly supplied implementation assignment does not require a
pre-existing task directory. Create a minimal task specification where
required for execution tracking and artifacts.

Do not execute tasks merely because their specifications exist.

An explicit instruction to execute a batch authorizes the tasks listed
in its README, not subsequent batches.

## 3. Execution Planning

Determine automatically:

- Task dependencies.
- Independent implementation opportunities.
- Modification ownership.
- Shared interfaces and integration points.
- Required verification.
- Appropriate concurrency.

Keep the execution plan lightweight.

Do not create additional planning documents unless necessary.

## 4. Parallel Execution

Use subagents when independent work can benefit from parallel execution.

| Setting | Behavior |
|---|---|
| `parallelism: auto` | Determine appropriate concurrency automatically |
| `parallelism: sequential` | Execute tasks sequentially |
| `parallelism: N` | Use at most N concurrent implementation workers |

The specified worker limit must respect available agent and system resources.

Tasks become executable when their dependencies are satisfied.

Do not wait for an entire group of tasks to finish if another task
can safely begin.

Keep tightly coupled changes together.

Use sequential execution when parallelism would introduce unnecessary
coordination, conflicting modifications, or resource contention.

## 5. Coordinator Responsibilities

For coordinated assignments, the primary agent acts as coordinator.

The coordinator must:

1. Establish the implementation baseline.
2. Identify dependencies, modification boundaries, and shared and
   task-specific architectural context.
3. Delegate independently executable tasks.
4. Establish isolated branches and worktrees.
5. Coordinate shared-file modifications.
6. Collect worker results.
7. Integrate verified implementations locally.
8. Execute combined verification.
9. Resolve authorized implementation and integration defects.
10. Generate final results and implementation attachments.

The coordinator remains responsible for the complete integrated outcome.

For small assignments, the primary agent may perform implementation
directly without creating subagents.

## 6. Worker Assignments

Provide each worker with:

- Exact task specification.
- Applicable architectural references, relevant sections, and explicitly
  authorized skills.
- Starting revision and required dependencies.
- Assigned branch and working directory.
- Modification boundaries.
- Expected implementation and verification outcome.

Workers must not independently expand the assigned scope.

Workers return:

- Completed functionality.
- Implementation commit identifiers.
- Actual verification results.
- Acceptance criteria status.
- Significant decisions and limitations.
- Required integration actions.

Do not require workers to generate extensive individual evidence reports
unless explicitly requested.


### Agent Selection

Select specialized Codex agents according to the assigned responsibility.

| Agent | Responsibility |
|---|---|
| `architect` | Architectural analysis and contract consistency. |
| `implementer` | Authorized implementation and verification. |
| `reviewer` | Independent implementation review. |
| `performance` | Performance investigation and optimization. |
| `conformance` | Contract verification and evidence evaluation. |
| `researcher` | External technical research. |

Delegate only where specialization, independence or parallel execution
provides concrete benefits.

Do not instantiate every agent for every assignment.

Reuse available built-in agents when specialized roles are unnecessary
or unavailable.

Agent selection does not authorize additional functionality,
architectural changes or specialized skill activation.

The coordinator retains responsibility for task decomposition,
dependency management, integration and final verification.

## 7. Isolation & Shared Resources

Concurrent modifying workers must use isolated working directories.

Follow the mandatory Git standard for branch and worktree safety.

Coordinate modifications to shared:

- Package manifests and lockfiles.
- Public interfaces and schemas.
- Configuration files.
- Test infrastructure.
- Application registration and integration points.

Coordinate resource-intensive operations, including compilation,
database access, network requests, fixtures, and benchmarks.

Do not allow concurrent workloads to invalidate performance measurements
or interfere with existing user processes.

If safe isolation cannot be established, reduce concurrency.

## 8. Implementation

Implement the smallest coherent solution satisfying the assignment.

- Reuse established components and infrastructure.
- Preserve existing contracts unless changes are authorized.
- Preserve applicable architectural requirements within the authorized scope.
- Add or update relevant tests.
- Resolve ordinary implementation decisions autonomously.
- Report significant architectural decisions.
- Avoid unrelated refactoring and speculative functionality.

Complete necessary task-related documentation updates under `AGENTS.md`.
Unrelated documentation work and specialized skill activation require
explicit authorization.

Do not independently activate additional specialized skills.

## 9. Task Verification

Follow `.agents/standards/testing.md`.

Select verification appropriate to the affected functionality.

Evaluate every applicable acceptance criterion.

Use the following result classifications:

| Result | Meaning |
|---|---|
| PASS | Sufficient evidence establishes the criterion |
| FAIL | The evaluated criterion is not satisfied |
| BLOCKED | A required dependency or environment is unavailable |
| NOT RUN | Verification was not performed |
| N/A | Criterion does not apply, with justification |

Record actual commands, exit statuses, test counts, and significant
failures.

A successful command executing no relevant tests does not establish
behavioral correctness.

Do not invent verification results or numerical performance claims.

## 10. Local Integration

Integrate verified task implementations into the designated local
integration branch.

- Confirm implementation revisions and required dependencies.
- Inspect worker modifications.
- Preserve unrelated existing changes.
- Resolve conflicts within the authorized scope.
- Verify shared interfaces and integration points.
- Repeat affected verification after integration.

Workers must not independently integrate into the coordinator's target.

Individual task verification does not establish combined correctness.

Execute applicable combined tests, regression checks, and acceptance
criteria against the actual integrated implementation.

Keep all changes local unless remote publication is explicitly authorized.

## 11. Independent Review

Apply the requested review policy.

| Setting | Behavior |
|---|---|
| `review: auto` | Independent review for substantial, sensitive, or architecturally significant changes |
| `review: required` | Perform independent review before final verification |
| `review: none` | Do not initiate a separate review assignment |

Use an independent reviewer where available.

The coordinator may resolve findings within the existing authorized
requirements.

Findings requiring new functionality, changed contracts, or architectural
decisions outside the approved scope require user authorization.

Repeat affected verification after corrections.

Do not claim independent review when only the implementing agent
reviewed its own work.

## 12. Failure & Blocker Handling

When implementation or verification fails:

- Preserve completed work and useful diagnostic information.
- Identify the actual failure and affected requirements.
- Determine which dependent tasks are blocked.
- Resolve ordinary defects within the authorized scope.
- Continue unaffected independent work where practical.
- Report unresolved architectural or environmental blockers.

Do not weaken acceptance criteria to accommodate incomplete work.

Do not silently remove failed tasks from the assignment.

Incomplete implementations must not be presented as verified.

## 13. Completion & Artifacts

Create coherent local implementation commits.

Establish the exact tested implementation revision.

Follow `artifacts.md` to generate the requested implementation attachments.

Default outputs:

~~~text
.agents/tasks/<batch>/
├── README.md
├── RESULT.md
└── CHANGES.diff
~~~

For revisions, also generate `REVISION.diff` where applicable.

The result report must identify:

- Original task baseline.
- Final implementation revision.
- Completed and incomplete requirements.
- Acceptance criteria results.
- Actual verification results.
- Significant decisions.
- Blockers and limitations.
- Local integration status.
- Available implementation attachments.

Generate artifacts from actual repository state.

Do not manually reproduce source changes in the result report.

## 14. Execution Status

| Status | Meaning |
|---|---|
| VERIFIED | Required implementation and verification are complete |
| PARTIAL | Some authorized functionality remains incomplete |
| BLOCKED | Required progress depends on unresolved prerequisites |
| FAILED | Required implementation or verification did not succeed |
| CANCELLED | Execution was stopped before completion |

Record local integration and remote publication separately from
implementation status.

A batch is verified only when its required tasks and combined
acceptance criteria are satisfied.

## 15. Final Report

Provide a concise conversational summary containing:

- Task or batch identity.
- Final status.
- Main implementation changes.
- Verification results.
- Significant decisions and limitations.
- Local commit and integration information.
- Paths to generated result and code attachments.

Do not reproduce the complete result report or Git diff in the
conversation unless requested.

Do not begin subsequent assignments automatically.

## Core Principle

The user defines the required outcome and approved architecture.

Agents handle routine execution planning, delegation, isolation,
implementation, verification, local integration, and artifact generation.

Automate coordination without expanding authorization or compromising
correctness.
