# Task <ID> — <Title>

**Template:** `.agents/templates/TASK.md`

This template defines an individual MarketForge development task.

Execution is governed by `AGENTS.md` and the mandatory standards under `.agents/standards/`, particularly `tasks.md`.

Replace placeholders with task-specific requirements. Remove optional sections that are not applicable.

---

## 1. Task Metadata

| Field | Value |
|---|---|
| **Task ID** | `<batch-id>-<task-id>` |
| **Batch** | `<batch name>` |
| **Type** | Implementation / Refactoring / Research / Review / Maintenance |
| **Status** | Draft / Ready |
| **Execution Mode** | Independent / Coordinated |
| **Dependencies** | None / Task IDs |
| **Assigned Agent** | Optional |

## 2. Objective

<Describe the expected outcome and why this task is necessary.>

The objective must establish a clear, independently verifiable result.

## 3. Context

<Provide the minimum background necessary to understand the assignment.>

Include relevant existing functionality, limitations, architectural decisions, and implementation dependencies.

Do not assume access to previous conversations.

## 4. Required Reading

### Mandatory Standards

Follow `AGENTS.md` and all applicable mandatory repository standards.

### Assigned References

List the exact additional documents authorized for this task.

- `<path/to/architecture.md>`
- `<path/to/specification.md>`

If no additional references are required, specify **None**.

Do not independently discover or read additional architectural materials, research notes, roadmaps, or implementation plans.

References contained within assigned documents do not automatically authorize further reading.

Relevant source code, tests, configurations, dependencies, and public technical documentation may be inspected as necessary.

## 5. Specialized Skills

| Skill | Application |
|---|---|
| `<skill identifier or path>` | `<specific purpose>` |

If no specialized skills are required, specify **None**.

Only explicitly assigned skills may be used.

## 6. Dependencies

| Dependency | Required Condition |
|---|---|
| `<task ID, interface, artifact, or decision>` | `<condition required before execution>` |

If no dependencies exist, specify **None**.

Verify that required dependencies are available in the assigned working baseline.

Do not independently implement unfinished dependencies.

Report blocking dependencies to the coordinator or user.

## 7. Authorized Scope

The agent is authorized to:

- [ ] `<Implementation responsibility>`
- [ ] `<Implementation responsibility>`
- [ ] `<Required supporting changes>`
- [ ] `<Required verification>`

Supporting changes genuinely necessary for the assigned implementation are permitted within established ownership boundaries.

## 8. Out of Scope

The following must not be implemented:

- `<Excluded functionality>`
- `<Deferred architectural decision>`
- `<Unrelated subsystem>`
- `<Prohibited modification>`

Architectural references do not expand the authorized scope.

Additional requirements discovered during implementation must be reported separately.

## 9. Ownership & Modification Boundaries

Required for coordinated development.

### Primary Ownership

Files and directories assigned exclusively to this task:

~~~text
<path/>
<path/to/file>
~~~

### Permitted Supporting Changes

Additional files that may be modified where necessary:

~~~text
<path/>
~~~

### Shared Integration Points

Files requiring coordination with the integration owner:

~~~text
Cargo.toml
Cargo.lock
<shared interface>
<shared configuration>
~~~

### Restricted Areas

Files or subsystems that must not be modified:

~~~text
<path/>
~~~

### Ownership Rules

- Preserve unrelated user and agent changes.
- Modify only authorized implementation areas.
- Coordinate shared-file modifications.
- Report required changes outside assigned ownership.
- Relevant read-only source inspection remains permitted.

For independent tasks, ownership boundaries may be expressed at the subsystem level.

## 10. Technical Requirements

### 10.1 Functional Requirements

| ID | Requirement |
|---|---|
| FR-01 | `<Required behavior>` |
| FR-02 | `<Required behavior>` |
| FR-03 | `<Required behavior>` |

### 10.2 Architectural Requirements

| ID | Requirement |
|---|---|
| AR-01 | `<Required architectural property>` |
| AR-02 | `<Required integration boundary>` |
| AR-03 | `<Required compatibility guarantee>` |

### 10.3 Performance Requirements

Include only when applicable.

| ID | Requirement |
|---|---|
| PR-01 | `<Performance requirement>` |
| PR-02 | `<Allocation or resource constraint>` |

Where numerical performance targets are specified, define the workload, environment, measurement procedure, and comparison baseline.

Do not introduce arbitrary performance targets without justification.

### 10.4 Operational Requirements

Include only when applicable.

| ID | Requirement |
|---|---|
| OR-01 | `<Error handling requirement>` |
| OR-02 | `<Recovery or cleanup requirement>` |
| OR-03 | `<Configuration or reproducibility requirement>` |

Requirement identifiers should remain stable so verification evidence can reference them directly.

## 11. Implementation Constraints

Task-specific constraints:

- `<Constraint>`
- `<Constraint>`
- `<Constraint>`

Examples:

- Preserve existing public interfaces.
- Preserve financial semantics.
- Do not introduce additional dependencies.
- Do not redesign existing computational representations.
- Do not introduce unnecessary runtime abstractions.
- Preserve compatibility with existing workflows.

These constraints supplement mandatory repository standards.

They do not replace them.

## 12. Expected Deliverables

| Deliverable | Expected Result |
|---|---|
| Implementation | `<Required functionality>` |
| Tests | `<Required test coverage>` |
| Documentation | `<Required documentation changes>` |
| Configuration | `<Required configuration changes, if applicable>` |
| Artifacts | `<Required generated artifacts, if applicable>` |
| Evidence | Persistent task evidence |
| Git | Identifiable task-specific implementation revision |

Only include deliverables relevant to the task.

## 13. Acceptance Criteria

Acceptance criteria define the conditions required for successful task verification.

| ID | Acceptance Criterion | Related Requirements |
|---|---|---|
| AC-01 | `<Objectively verifiable outcome>` | FR-01 |
| AC-02 | `<Objectively verifiable outcome>` | FR-02, AR-01 |
| AC-03 | `<Required compatibility outcome>` | AR-02 |
| AC-04 | `<Required failure-handling behavior>` | OR-01 |
| AC-05 | `<Required performance outcome, if applicable>` | PR-01 |

Additional mandatory criteria:

- [ ] All applicable repository standards are satisfied.
- [ ] Relevant existing functionality remains operational.
- [ ] Required tests and static checks pass.
- [ ] Required documentation is synchronized.
- [ ] Persistent evidence is complete.

Acceptance criteria must be evaluated individually.

Agents must not modify or weaken acceptance criteria to accommodate incomplete implementations.

## 14. Verification Requirements

Verification must follow `.agents/standards/testing.md`.

### Unit Tests

- `<Required unit test coverage>`

### Integration Tests

- `<Required integration scenario>`

### Regression Tests

- `<Existing behavior that must remain operational>`

### Failure Scenarios

- `<Invalid input scenario>`
- `<Missing dependency scenario>`
- `<Failure or interruption scenario>`

### Performance Verification

If applicable:

| Property | Requirement |
|---|---|
| Workload | `<Representative input>` |
| Baseline | `<Reference implementation>` |
| Environment | `<Required execution conditions>` |
| Measurements | `<Latency, throughput, allocations, resources>` |
| Acceptance | `<Required outcome>` |

### Required Commands

Provide exact task-specific commands where necessary.

~~~bash
<verification command>
<verification command>
~~~

The agent must additionally execute verification required by the affected functionality and mandatory repository standards.

Record actual commands, exit statuses, test counts, and relevant output.

Do not treat unavailable, skipped, or zero-test executions as successful verification.

## 15. Documentation Requirements

Identify documentation affected by the implementation.

- `<Public documentation>`
- `<CLI or configuration reference>`
- `<Developer documentation>`
- `<Examples or migration instructions>`

Documentation must accurately describe implemented functionality and known limitations.

Assigned architectural references and task specifications must not be modified unless explicitly authorized.

## 16. Execution & Integration

### Execution Mode

`Independent` / `Coordinated`

### Git Configuration

| Field | Value |
|---|---|
| **Base Reference** | `origin/main` or coordinator-assigned revision |
| **Task Branch** | `<Assigned branch or coordinator-managed>` |
| **Worktree** | `<Assigned worktree or coordinator-managed>` |
| **Integration Owner** | `<Assigned agent or coordinator>` |
| **Push Destination** | `<origin/main or task branch>` |

Use only the fields applicable to the selected execution mode.

### Independent Execution

The assigned agent owns implementation, verification, evidence, and integration according to mandatory repository standards.

### Coordinated Execution

The worker must:

1. Operate within its assigned branch and worktree.
2. Respect ownership and dependency boundaries.
3. Complete task-level verification.
4. Produce persistent evidence.
5. Create task-specific commits.
6. Report exact implementation revisions.
7. Return completed work to the coordinator.

Workers must not independently integrate into `origin/main`.

The coordinator owns combined integration and verification.

## 17. Evidence Requirements

Every executed task must produce persistent evidence, regardless of its outcome.

Use:

`.agents/templates/TASK_EVIDENCE.md`

### Evidence Location

~~~text
.agents/tasks/<batch>/evidence/<task-id>/
~~~

### Required Evidence

~~~text
evidence/<task-id>/
├── report.md
├── verification.txt
├── review.md          # When applicable
└── benchmarks.md      # When applicable
~~~

`report.md` is mandatory.

Retain actual verification output for checks that were executed.

### Task-Specific Evidence

List additional evidence required by this assignment.

| Evidence | Expected Content |
|---|---|
| `<Evidence item>` | `<Required content>` |
| `<Evidence item>` | `<Required content>` |

Examples:

- Before/after repository structure.
- Generated source code.
- Resolved dependency graph.
- Compatibility test results.
- Financial conformance comparisons.
- Benchmark measurements.
- Build artifact checksums.
- Recorded failure and recovery behavior.

Evidence must map to the task's acceptance criteria and identify the implementation revision evaluated.

Large artifacts may remain in managed storage with recorded locations and checksums.

## 18. Blockers & Decision Policy

Follow `.agents/standards/tasks.md`.

The agent may independently resolve ordinary implementation details within the authorized scope.

Report significant decisions, conflicting requirements, missing dependencies, architectural deviations, and unavailable verification environments.

Stop affected work when an unresolved architectural decision prevents correct implementation.

Continue unaffected authorized work where possible.

## 19. Completion

The task is verified when:

- Authorized functionality is complete.
- Mandatory acceptance criteria pass.
- Applicable verification succeeds.
- Required documentation is synchronized.
- Persistent evidence is complete.
- The implementation revision is identifiable.
- Significant decisions and limitations are reported.

During coordinated execution, verification does not imply integration.

Provide the required completion report to the coordinator or user, including the evidence location, verification results, commit identifiers, and outstanding requirements.

Do not execute subsequent tasks unless explicitly assigned.

---

## Task Author Review

Complete before assigning the task.

- [ ] Objective is explicit.
- [ ] Scope is sufficiently constrained.
- [ ] Required architectural references are explicitly listed.
- [ ] Specialized skills are explicitly selected or marked None.
- [ ] Dependencies are identified.
- [ ] Ownership boundaries permit safe execution.
- [ ] Requirements are independently understandable.
- [ ] Acceptance criteria are objectively verifiable.
- [ ] Verification requirements are appropriate.
- [ ] Evidence requirements are explicit.
- [ ] Execution and integration responsibilities are established.
- [ ] Deferred functionality is excluded.

---

## Template Usage Principles

- Keep individual tasks focused on coherent, independently verifiable outcomes.
- Prefer vertical implementation tasks containing functionality, tests, and documentation.
- Avoid duplicating mandatory repository standards.
- Combine sections for smaller assignments.
- Remove irrelevant optional sections.
- Do not invent requirements merely to populate the template.
- Preserve explicit authorization, dependencies, acceptance criteria, and evidence requirements.
- Keep tasks independently understandable and suitable for delegation.
