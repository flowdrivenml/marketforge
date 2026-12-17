# Task Review

## 1. Purpose

Evaluate implemented tasks against their authorized requirements,
architectural constraints, correctness guarantees, and verification evidence.

Produce actionable findings suitable for a subsequent revision.

Review does not independently authorize implementation changes.

## 2. Review Inputs

Inspect the available:

- Original task specifications.
- Applicable architectural references, including those established
  during planning and execution.
- Approved task amendments.
- `RESULT.md`.
- `CHANGES.diff`.
- `REVISION.diff`, when reviewing subsequent corrections.
- Actual implementation, relevant tests, and supporting source code.

Establish the baseline and implementation revision being reviewed.

Do not assume that an implementation summary accurately describes
the code.

Resolve additional directly relevant architectural context according to
`architecture.md` when necessary to evaluate correctness or architectural
consistency. Preserve the original architectural baseline and approved
amendments; report subsequent design changes separately.

Select applicable review skills under `AGENTS.md` §4. Keep architectural
discovery within the review scope.

## 3. Review Scope

Review the complete authorized implementation or explicitly selected
parts of it.

| Scope | Responsibility |
|---|---|
| Requirements | Determine whether the assignment was satisfied |
| Architecture | Evaluate boundaries, ownership, and design consistency |
| Correctness | Identify behavioral, numerical, and state-management defects |
| Maintainability | Identify unnecessary complexity, duplication, and coupling |
| Performance | Evaluate computational and resource costs |
| Testing | Evaluate verification quality and coverage |
| Integration | Evaluate compatibility with existing functionality |
| Safety | Evaluate failure handling, persistent data, and resource integrity |

Select applicable review dimensions according to the task.

Do not introduce unrelated requirements merely because an alternative
implementation is possible.

## 4. Review Independence

Prefer an independent reviewer for substantial or architecturally
significant implementations.

The reviewer should evaluate the actual implementation rather than
accept the implementing agent's conclusions.

When parallel reviewers are used, assign distinct review scopes.

For example:

- Architecture and component contracts.
- Implementation correctness and state transitions.
- Performance and resource behavior.
- Testing and integration coverage.

Consolidate overlapping findings.

If independent agents are unavailable, perform a direct review and
report the limitation.

Do not describe self-review as independent review.

## 5. Requirements & Scope

Compare the implementation with the original assignment and approved
amendments.

Check:

- Required functionality is present.
- Acceptance criteria are satisfied.
- Authorized architectural decisions are preserved.
- Dependencies and interfaces remain compatible.
- Deferred functionality was not introduced.
- Unrelated modifications were avoided.

Identify missing requirements and unauthorized scope expansion.

Distinguish incomplete implementation from a newly proposed requirement.

## 6. Architecture & Maintainability

Evaluate applicable:

- Component responsibilities and dependency direction.
- Authoritative state ownership.
- Interface clarity and compatibility.
- Reuse of existing functionality.
- Unnecessary abstractions and duplicated mechanisms.
- Configuration and dependency complexity.
- Lifecycle and resource ownership.
- Consistency with approved architecture.

Identify concrete architectural problems and explain their consequences.

Do not recommend broad restructuring solely because another design
appears cleaner.

Prefer corrections that preserve established contracts and reduce
unnecessary complexity.

## 7. Correctness & Safety

Evaluate relevant:

- Input validation and error propagation.
- Numerical precision and financial semantics.
- Event ordering and temporal dependencies.
- State transitions and invalidation.
- Initialization, warmup, reset, and recovery.
- Concurrency and synchronization.
- Capacity exhaustion and backpressure.
- Persistent data integrity.
- Failure atomicity and cleanup.

Trace important behavior through the actual implementation.

Identify edge cases not adequately covered by existing tests.

Distinguish confirmed defects from plausible risks requiring
additional verification.

## 8. Performance

Review relevant execution costs:

- Allocations and copying.
- Data representation and memory access.
- Redundant computation.
- Dynamic dispatch and unnecessary abstraction.
- Synchronization and thread boundaries.
- Blocking operations.
- Instrumentation overhead.
- Resource growth.
- Worst-case and amortized complexity.

Do not assume an optimization is beneficial without evidence.

Distinguish:

- Confirmed performance regressions.
- Measured optimization opportunities.
- Theoretical concerns requiring measurement.
- Deliberate and justified trade-offs.

Use `rust-performance` for a concrete Rust performance investigation
under `AGENTS.md` §4. Respect explicit reference limits.

## 9. Verification Quality

Inspect the actual tests and reported verification results.

Determine whether:

- Tests exercise the required behavior.
- Assertions establish meaningful guarantees.
- Failure and boundary conditions are covered.
- Regression checks address affected consumers.
- Relevant feature configurations were verified.
- Performance comparisons preserve equivalent behavior.
- Verification corresponds to the reviewed implementation revision.

Identify tests that pass without establishing their intended property.

Do not equate test quantity with verification quality.

Execute focused read-only verification when useful and permitted.

Record unavailable, skipped, or failed verification accurately.

## 10. Finding Classification

| Classification | Meaning |
|---|---|
| Blocking | Confirmed defect preventing safe or correct acceptance |
| Required correction | Existing requirement or important engineering guarantee is not satisfied |
| Recommendation | Beneficial improvement not required for current acceptance |
| Observation | Relevant trade-off, uncertainty, or contextual finding |

Classify findings according to actual consequences.

A stylistic preference is not a blocking defect.

An unverified concern must not be presented as a confirmed failure.

## 11. Finding Structure

Each actionable finding should identify:

- Stable finding identifier.
- Classification.
- Affected source location.
- Actual problem.
- Technical consequence.
- Recommended correction.
- Required verification.

Example:

~~~markdown
### REV-01 — Duplicated metadata validation

Classification: Required correction

Location: `workshop/src/registry.rs`, `register_component`

Problem:
Registration independently implements validation already owned by
the metadata validator.

Consequence:
The two validation paths may diverge and accept different contracts.

Recommended correction:
Reuse the authoritative metadata validation mechanism.

Verification:
Confirm that registry registration rejects the same invalid metadata
as direct metadata validation.
~~~

This example is illustrative, not a claim about implemented
MarketForge functionality.

Prefer source paths and stable symbol names over line numbers alone.

Keep findings concrete and independently actionable.

## 12. Review Artifacts

Return findings inline for read-only reviews. For authorized review
reports, the assigned owner writes the following file.

~~~text
.agents/tasks/<batch>/REVIEW.md
~~~

Use the following concise structure:

~~~markdown
# Implementation Review

## Reviewed Revision

- Task:
- Original baseline:
- Implementation revision:
- Review scope:

## Assessment

<Concise overall technical assessment.>

## Findings

### REV-01 — <Title>

Classification:
Location:
Problem:
Consequence:
Recommended correction:
Verification:

## Acceptance Criteria

| Criterion | Result | Notes |
|---|---|---|

## Verification Performed

<Actual checks and results.>

## Recommendations

<Optional improvements outside required corrections.>

## Limitations

<Unavailable evidence, unresolved concerns, or review restrictions.>

## Review Outcome

ACCEPTABLE / CORRECTIONS REQUIRED / INCONCLUSIVE
~~~

Omit empty optional sections.

Do not generate artificial findings merely to populate the report.

## 13. Review Outcomes

| Outcome | Meaning |
|---|---|
| ACCEPTABLE | No unresolved blocking defects or required corrections were identified |
| CORRECTIONS REQUIRED | Identified defects must be addressed before acceptance |
| INCONCLUSIVE | Available implementation or evidence is insufficient to establish acceptance |

An acceptable review does not prove that no defects exist.

Report the actual review scope and remaining limitations.

Recommendations do not automatically prevent acceptance.

## 14. Revision Handoff

Review findings are proposed correction requirements, not automatic
implementation authorization.

When revision is requested:

- Identify the approved findings.
- Preserve the original task requirements.
- Apply corrections within the authorized scope.
- Repeat affected verification.
- Regenerate implementation attachments.

New functionality or changed architectural contracts require explicit
task amendments.

During an already authorized execution workflow, the coordinator may
resolve confirmed defects within the original task scope.

A standalone review must not modify implementation code.

## 15. Completion

Report concisely:

- Reviewed implementation revision.
- Overall review outcome.
- Blocking defects and required corrections.
- Significant recommendations.
- Verification performed.
- Review limitations.
- Location of `REVIEW.md` when written.

Do not automatically publish findings or implementation changes.

## Core Principle

Review the implementation, not merely the agent's description of it.

Identify concrete problems, explain their consequences, and produce
precise corrections that can be implemented and independently verified.
