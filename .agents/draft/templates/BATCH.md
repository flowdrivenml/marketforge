# Batch <ID> — <Title>

**Template:** `.agents/templates/BATCH.md`

This template defines a coordinated MarketForge development batch containing one or more explicitly authorized tasks.

The main agent acts as the coordinator and delegates independent tasks to subagents whenever dependencies, ownership boundaries, and available resources permit.

Execution is governed by `AGENTS.md` and the mandatory standards under `.agents/standards/`, particularly `tasks.md`.

Replace placeholders with batch-specific requirements. Remove optional sections that are not applicable.

---

## 1. Batch Metadata

| Field | Value |
|---|---|
| **Batch ID** | `<number>` |
| **Title** | `<batch title>` |
| **Initiative** | `<development initiative>` |
| **Status** | Draft / Ready |
| **Execution Mode** | Independent / Coordinated |
| **Dependencies** | None / Previous batch or task IDs |
| **Coordinator** | Main agent |
| **Integration Owner** | Coordinator |
| **Base Reference** | `origin/main` |
| **Integration Target** | `origin/main` |

Batch numbering establishes identity and organization.

Dependencies determine execution order.

Completing this batch does not authorize execution of subsequent batches.

## 2. Objective

<Describe the overall outcome expected from this batch.>

The objective must establish a coherent implementation milestone with independently verifiable completion conditions.

## 3. Context

<Provide the minimum architectural and implementation background required to coordinate this batch.>

Include where applicable:

- Existing functionality.
- Current limitations.
- Approved architectural decisions.
- Previously completed tasks.
- Shared interfaces.
- Motivation for the batch.
- Expected integration outcome.

Do not assume agents have access to previous conversations.

## 4. Required Reading

### Mandatory Standards

Follow `AGENTS.md` and all applicable mandatory repository standards.

### Coordinator References

Explicitly list additional documents authorized for the coordinator.

- `<path/to/architecture.md>`
- `<path/to/specification.md>`

If no additional references are required, specify **None**.

### Worker References

Each worker reads the architectural materials explicitly assigned in its individual task specification.

Batch-level references should be supplied to workers only when explicitly designated as shared requirements.

Do not independently discover or read additional architectural materials, research notes, roadmaps, or implementation plans.

References contained within assigned documents do not automatically authorize further reading.

Relevant source code, tests, configurations, dependencies, and public technical documentation may be inspected as necessary.

## 5. Specialized Skills

List any specialized skills explicitly authorized for the coordinator or particular tasks.

| Skill | Assigned To | Application |
|---|---|---|
| `<skill identifier>` | `<coordinator or task ID>` | `<specific purpose>` |

If no specialized skills are required, specify **None**.

Individual task specifications may contain additional explicitly assigned skills.

Do not independently activate additional skills.

## 6. Authorized Task Inventory

Only the tasks explicitly listed below are authorized for execution.

| Task ID | Specification | Responsibility | Dependencies |
|---|---|---|---|
| `<batch>-01` | `01-<task-name>.md` | `<responsibility>` | None |
| `<batch>-02` | `02-<task-name>.md` | `<responsibility>` | `<batch>-01` |
| `<batch>-03` | `03-<task-name>.md` | `<responsibility>` | `<batch>-01` |
| `<batch>-04` | `04-<task-name>.md` | `<responsibility>` | `<batch>-02`, `<batch>-03` |

Task specifications are authoritative for their respective implementation requirements.

The presence of additional files in the batch directory does not authorize their execution.

The coordinator must not independently add new implementation tasks outside the approved batch scope.

Corrections required to satisfy existing acceptance criteria may be delegated within the authorized scope.

## 7. Batch Dependencies

Identify requirements that must be satisfied before the batch begins.

| Dependency | Required Condition |
|---|---|
| `<previous batch>` | `<required integration status>` |
| `<shared interface>` | `<required compatibility>` |
| `<artifact or environment>` | `<required availability>` |

If no external dependencies exist, specify **None**.

### Dependency Rules

- Verify dependencies against the actual repository baseline.
- Do not assume previous implementations are complete.
- Do not independently implement unfinished dependencies.
- Report unavailable or incompatible requirements.
- Stop affected work when a required dependency is missing.
- Continue unaffected authorized tasks where practical.

Within the batch, a dependency is satisfied only when the required implementation has been verified and made available in the dependent task's working baseline.

## 8. Execution Strategy

The coordinator must actively identify opportunities for parallel execution.

Independent tasks should be delegated to separate subagents rather than executed sequentially without justification.

### Dependency Structure

~~~text
                  Task 01
                     |
             +-------+-------+
             |               |
             v               v
          Task 02         Task 03
             |               |
             +-------+-------+
                     |
                     v
                  Task 04
                     |
                     v
           Combined Verification
~~~

Replace this diagram with the actual batch dependencies.

### Proposed Execution Waves

| Wave | Tasks | Execution |
|---|---|---|
| 1 | `<task IDs>` | Sequential / Parallel |
| 2 | `<task IDs>` | Parallel |
| 3 | `<task IDs>` | Sequential / Parallel |
| 4 | Integration | Coordinator |
| 5 | Verification and review | Coordinator / Reviewers |

Execution waves are coordination aids rather than mandatory scheduling barriers.

The coordinator may start a newly ready task before an entire wave finishes when dependencies, ownership, and resources permit.

Changes to the proposed execution arrangement must be recorded in batch evidence.

Do not change authoritative task dependencies merely to increase parallelism.

## 9. Delegation Policy

### Coordinator Responsibilities

The coordinator must:

1. Read the assigned batch specification.
2. Establish the authorized task inventory.
3. Inspect each assigned task specification.
4. Verify the starting repository state.
5. Resolve task dependencies.
6. Identify independent execution opportunities.
7. Establish ownership boundaries.
8. Prepare isolated working environments.
9. Assign tasks to subagents.
10. Monitor execution and collect results.
11. Coordinate shared modifications.
12. Resolve ordinary integration issues.
13. Review task evidence.
14. Integrate verified implementations.
15. Execute combined verification.
16. Produce persistent batch evidence.
17. Complete authorized remote integration.

The coordinator remains responsible for the complete batch outcome.

### Worker Assignment

Every worker assignment must identify:

- Exact task specification path.
- Authorized task scope.
- Required dependencies.
- Assigned branch and working directory.
- Modification boundaries.
- Shared integration restrictions.
- Required evidence location.
- Expected return information.

Workers must follow their assigned task rather than independently exploring the complete development roadmap.

### Reviewer Assignment

Reviewers may be assigned to independently inspect:

- Architectural consistency.
- Implementation correctness.
- Financial semantics.
- Test coverage.
- Performance evidence.
- Integration compatibility.

Reviewers are read-only unless explicitly authorized to perform corrective implementation.

## 10. Subagent Execution

Use available Codex subagents for independent tasks when practical.

### Concurrency Configuration

| Property | Value |
|---|---|
| Maximum concurrent workers | `<number or available session limit>` |
| Maximum concurrent reviewers | `<number or available session limit>` |
| Nested delegation | Disabled unless explicitly authorized |
| Resource-intensive operations | Coordinated |
| Shared-file modifications | Coordinated |

Configured concurrency limits establish an upper bound, not a requirement to use every available agent.

### Parallel Execution Requirements

- Respect task dependencies.
- Respect modification ownership.
- Establish actual filesystem isolation.
- Avoid conflicting modifications.
- Coordinate shared resources.
- Collect persistent evidence from every worker.
- Avoid duplicate implementation work.
- Avoid unnecessary agent creation.

If subagents are unavailable or parallel execution is unsafe, use a reduced-concurrency or sequential arrangement.

Record the reason in batch evidence.

Do not claim that parallel execution occurred when it did not.

## 11. Ownership & Shared Integration Points

Individual tasks define their primary modification boundaries.

The coordinator establishes batch-level ownership and resolves overlaps before delegation.

### Ownership Matrix

| Task | Primary Ownership | Permitted Supporting Changes |
|---|---|---|
| `<batch>-01` | `<directory or subsystem>` | `<paths>` |
| `<batch>-02` | `<directory or subsystem>` | `<paths>` |
| `<batch>-03` | `<directory or subsystem>` | `<paths>` |

### Shared Integration Points

| File or Subsystem | Modification Owner |
|---|---|
| `Cargo.toml` | Coordinator |
| `Cargo.lock` | Coordinator |
| `forge/pyproject.toml` | `<owner>` |
| `forge/cli/main.py` | `<owner>` |
| `docs/zensical.toml` | `<owner>` |
| `<shared interface>` | `<owner>` |

The table is illustrative. Include only relevant integration points.

### Rules

- Concurrent workers must not independently modify conflicting shared files.
- Shared interface changes require coordination.
- Supporting changes outside assigned ownership must be reported.
- Ownership restrictions do not prohibit relevant read-only inspection.
- Existing user and agent changes must be preserved.
- Unrelated refactoring is prohibited.

The coordinator may handle shared integration changes directly or assign them through an explicit task.

## 12. Git & Filesystem Isolation

Concurrent modifying workers must operate in isolated working directories.

Follow `.agents/standards/git.md` and `.agents/standards/tasks.md`.

### Git Configuration

| Property | Value |
|---|---|
| Starting reference | `origin/main` |
| Starting commit | Resolved before execution |
| Integration branch | `<coordinator-managed branch>` |
| Worker branches | `<coordinator-managed naming convention>` |
| Worker worktrees | `<coordinator-managed locations>` |
| Final integration target | `origin/main` |

### Example Arrangement

~~~text
Coordinator
    Integration branch

Worker 01
    Task branch 01
    Isolated worktree 01

Worker 02
    Task branch 02
    Isolated worktree 02

Worker 03
    Task branch 03
    Isolated worktree 03
~~~

Subagent creation alone does not establish filesystem isolation.

The coordinator must verify actual working directories and branch ownership before concurrent modifications begin.

### Worker Git Policy

Workers must:

- Commit verified task-related changes.
- Retain identifiable implementation revisions.
- Report exact commit SHAs.
- Preserve other agents' changes.
- Avoid independently integrating into `origin/main`.

Worker task branches may be pushed when explicitly permitted.

### Coordinator Git Policy

Only the coordinator or designated integration owner may integrate the coordinated batch into `origin/main`.

Do not force-push, discard unrelated changes, or bypass branch protection.

Preserve task commits and evidence until integration is complete.

## 13. Shared Resource Constraints

Identify relevant computational and operational constraints.

| Resource | Coordination Policy |
|---|---|
| CPU | `<concurrency policy>` |
| Memory | `<resource constraints>` |
| Cargo compilation | `<parallel build policy>` |
| GPU | `<allocation policy, if applicable>` |
| Database | `<isolation requirements>` |
| Fixtures | `<read-only or isolated access>` |
| Network | `<permitted external access>` |
| Exchange quotas | `<request coordination>` |
| Benchmarks | `<isolation requirements>` |

Remove irrelevant resource categories.

The coordinator must avoid excessive parallelism when it would reduce performance, invalidate measurements, exhaust resources, or interfere with existing workloads.

Performance benchmarks should not execute concurrently when resource contention could distort results.

## 14. Batch Scope

### Authorized Outcomes

- [ ] `<Required batch outcome>`
- [ ] `<Required integrated functionality>`
- [ ] `<Required compatibility outcome>`
- [ ] `<Required verification outcome>`

The authorized scope consists of the individual task specifications and explicitly defined batch integration requirements.

### Out of Scope

- `<Excluded functionality>`
- `<Deferred architectural decision>`
- `<Subsequent implementation batch>`
- `<Unrelated subsystem>`

Completing assigned tasks does not authorize additional roadmap work.

## 15. Integration Strategy

Task-level verification establishes individual implementation correctness.

Combined verification establishes whether the integrated batch works correctly.

### Integration Workflow

~~~text
Verified Task Implementations
              |
              v
       Inspect Evidence
              |
              v
       Verify Revisions
              |
              v
      Integrate Changes
              |
              v
      Resolve Conflicts
              |
              v
    Inspect Combined Diff
              |
              v
    Combined Verification
              |
              v
     Independent Review
              |
              v
     Resolve Findings
              |
              v
     Final Verification
              |
              v
      Batch Evidence
              |
              v
       Remote Integration
~~~

### Integration Order

| Order | Task | Required Condition |
|---:|---|---|
| 1 | `<task ID>` | `<condition>` |
| 2 | `<task ID>` | `<condition>` |
| 3 | `<task ID>` | `<condition>` |

Integration may occur progressively within the coordinator's working branch to satisfy dependent tasks.

Progressive local integration does not independently authorize publication to `origin/main`.

### Integration Constraints

- Verify each task's implementation revision.
- Preserve valid changes from every worker.
- Resolve conflicts without silently changing architectural requirements.
- Reverify affected functionality after conflict resolution.
- Do not treat individual test results as combined verification.
- Do not integrate known regressions.

Partial publication of an incomplete batch requires explicit authorization.

## 16. Batch Acceptance Criteria

Batch-level acceptance criteria evaluate the combined implementation.

| ID | Acceptance Criterion | Related Tasks |
|---|---|---|
| BAC-01 | `<Required integrated outcome>` | `<task IDs>` |
| BAC-02 | `<Required architectural property>` | `<task IDs>` |
| BAC-03 | `<Required compatibility guarantee>` | `<task IDs>` |
| BAC-04 | `<Required regression outcome>` | `<task IDs>` |
| BAC-05 | `<Required performance outcome, if applicable>` | `<task IDs>` |

### Mandatory Completion Conditions

- [ ] All required tasks are verified.
- [ ] Task-specific acceptance criteria are satisfied.
- [ ] Required implementations are integrated.
- [ ] Combined acceptance criteria are satisfied.
- [ ] Combined verification passes.
- [ ] Blocking review findings are resolved.
- [ ] Required documentation is synchronized.
- [ ] Individual task evidence is complete.
- [ ] Batch evidence is complete.
- [ ] Authorized remote integration is verified.
- [ ] Documentation publishing is verified where applicable.

The coordinator must evaluate batch acceptance criteria individually.

Agents must not weaken or modify acceptance criteria to accommodate incomplete implementations.

## 17. Combined Verification

Follow `.agents/standards/testing.md`.

Individual tasks retain responsibility for their own verification.

The coordinator must additionally verify the integrated implementation.

### Compilation & Static Checks

- `<Required build configurations>`
- `<Required formatting checks>`
- `<Required static analysis>`

### Integration Verification

- `<Cross-task integration scenario>`
- `<Shared interface compatibility>`
- `<Complete workflow verification>`

### Regression Verification

- `<Existing functionality that must remain operational>`
- `<Required compatibility checks>`
- `<Previously supported workflows>`

### Failure Scenarios

- `<Integration failure scenario>`
- `<Invalid configuration scenario>`
- `<Resource or dependency failure scenario>`

### Performance Verification

Include only when applicable.

| Property | Requirement |
|---|---|
| Workload | `<Representative workload>` |
| Baseline | `<Reference implementation>` |
| Environment | `<Execution conditions>` |
| Measurements | `<Required metrics>` |
| Acceptance | `<Required result>` |

### Required Commands

Provide exact commands where appropriate.

~~~bash
<combined verification command>
<regression verification command>
<documentation verification command>
~~~

The coordinator must record:

- Exact revision tested.
- Commands executed.
- Command exit statuses.
- Test selection.
- Tests passed.
- Tests failed.
- Tests ignored or skipped.
- Verification limitations.

Combined verification must be performed against the actual integrated implementation.

## 18. Independent Review

### Review Assignments

| Reviewer | Scope | Required |
|---|---|---|
| Architecture reviewer | Architectural boundaries and consistency | Yes / No |
| Correctness reviewer | Implementation and behavioral correctness | Yes / No |
| Testing reviewer | Verification quality and coverage | Yes / No |
| Performance reviewer | Measurement validity | Yes / No |

Only include reviews appropriate to the batch.

Independent reviews may execute concurrently when their responsibilities are sufficiently distinct.

### Review Requirements

- Inspect the actual implementation.
- Evaluate the assigned acceptance criteria.
- Inspect relevant tests and evidence.
- Identify concrete defects and risks.
- Reference relevant files and symbols.
- Distinguish confirmed defects from recommendations.
- Record review findings persistently.

Blocking findings and required corrections must be resolved before final integration.

After corrections, repeat affected verification.

The coordinator must record unresolved recommendations and limitations.

## 19. Evidence Requirements

Every executed task and every executed batch must produce persistent evidence, regardless of outcome.

### Evidence Templates

~~~text
.agents/templates/TASK_EVIDENCE.md
.agents/templates/BATCH_EVIDENCE.md
~~~

### Evidence Location

~~~text
.agents/tasks/<batch>/
│
├── README.md
├── 01-<task-name>.md
├── 02-<task-name>.md
│
└── evidence/
    │
    ├── <task-id>/
    │   ├── report.md
    │   ├── verification.txt
    │   ├── review.md
    │   └── benchmarks.md
    │
    └── batch/
        ├── report.md
        ├── verification.txt
        ├── review.md
        └── benchmarks.md
~~~

Only create applicable supporting evidence files.

Individual task reports and the batch report are mandatory.

Retain actual verification output for checks that were executed.

### Batch-Specific Evidence

| Evidence | Required Content |
|---|---|
| Execution history | Actual task order and parallel execution |
| Delegation record | Assigned workers and responsibilities |
| Dependency resolution | Required and satisfied dependencies |
| Integration history | Task revisions and integration sequence |
| Combined verification | Actual commands, outputs, and results |
| Acceptance criteria | Individual batch-level results |
| Review findings | Findings, corrections, and unresolved concerns |
| Architectural decisions | Decisions made without explicit guidance |
| Remote integration | Confirmed remote revision |

### Additional Evidence

Specify additional artifacts required by this batch.

Examples:

- Before/after repository structure.
- Generated source code.
- Dependency graphs.
- Build manifests.
- Financial conformance results.
- Compatibility matrices.
- Benchmark comparisons.
- Recovery traces.
- Artifact checksums.

Large evidence artifacts may remain in managed storage with recorded locations, checksums, and retention limitations.

Do not retain credentials or sensitive configuration in evidence.

## 20. Documentation Requirements

Identify documentation affected by the combined implementation.

- `<Public documentation>`
- `<Architecture documentation>`
- `<CLI or configuration reference>`
- `<Migration instructions>`
- `<Examples>`

Individual workers update task-owned documentation where required.

The coordinator verifies documentation consistency across the integrated batch and resolves shared navigation or documentation conflicts.

Documentation must distinguish implemented functionality from planned functionality.

Assigned architectural references and task specifications must not be rewritten unless explicitly authorized.

## 21. Failure & Blocker Policy

Follow `.agents/standards/tasks.md`.

When a task fails or becomes blocked, the coordinator must:

1. Identify the affected task.
2. Preserve completed changes and evidence.
3. Determine which dependent tasks are affected.
4. Stop tasks whose requirements can no longer be satisfied.
5. Continue unaffected authorized tasks where practical.
6. Resolve ordinary implementation issues within the approved scope.
7. Request user decisions when required architectural or scope changes exceed existing authorization.
8. Record the resulting batch status.

Do not silently remove failed tasks from the authorized task inventory.

Do not report an incomplete batch as successfully completed.

## 22. Expected Deliverables

| Deliverable | Expected Result |
|---|---|
| Individual implementations | All authorized task outcomes |
| Integrated implementation | Verified combined functionality |
| Tests | Task-level and combined coverage |
| Documentation | Synchronized affected documentation |
| Task evidence | Persistent evidence for every executed task |
| Batch evidence | Persistent coordination and integration evidence |
| Git history | Identifiable task and integration revisions |
| Remote integration | Verified publication to `origin/main` |

Add batch-specific deliverables where necessary.

## 23. Completion & Final Reporting

The coordinator must provide a concise final report containing:

- Batch identity and final status.
- Completed, blocked, failed, and cancelled tasks.
- Actual parallel execution arrangement.
- Integrated task revisions.
- Combined verification results.
- Batch acceptance results.
- Significant architectural decisions.
- Review findings and corrections.
- Evidence locations.
- Final commit and remote integration status.
- Documentation publishing status, where applicable.
- Outstanding requirements and limitations.

Detailed evidence belongs in:

~~~text
.agents/tasks/<batch>/evidence/batch/report.md
~~~

The conversational report summarizes the persistent evidence.

Do not execute the next batch without explicit user authorization.

---

## Batch Author Review

Complete before assigning the batch.

- [ ] Overall objective is explicit.
- [ ] Authorized task inventory is complete.
- [ ] Individual task specifications are available.
- [ ] Architectural references are explicitly selected.
- [ ] Specialized skills are explicitly selected or marked None.
- [ ] Dependencies are sufficiently established.
- [ ] Parallel execution opportunities are identified.
- [ ] Modification ownership is defined.
- [ ] Shared integration points are coordinated.
- [ ] Git isolation requirements are established.
- [ ] Resource constraints are appropriate.
- [ ] Integration policy is explicit.
- [ ] Batch acceptance criteria are objectively verifiable.
- [ ] Combined verification requirements are established.
- [ ] Evidence requirements are explicit.
- [ ] Subsequent functionality is excluded.

---

## Coordinator Execution Checklist

Complete during execution.

- [ ] Starting repository revision recorded.
- [ ] Existing working-tree changes inspected.
- [ ] Mandatory standards read.
- [ ] Assigned references read.
- [ ] Authorized task inventory established.
- [ ] Dependencies verified.
- [ ] Execution arrangement determined.
- [ ] Isolated worktrees and branches established where required.
- [ ] Independent tasks delegated in parallel where practical.
- [ ] Worker results and evidence collected.
- [ ] Task acceptance criteria inspected.
- [ ] Verified implementations integrated.
- [ ] Integration conflicts resolved.
- [ ] Combined verification executed.
- [ ] Required independent reviews completed.
- [ ] Blocking findings resolved.
- [ ] Final verification completed.
- [ ] Batch evidence produced.
- [ ] Required documentation synchronized.
- [ ] Authorized changes committed and integrated.
- [ ] Remote integration verified.
- [ ] Final report provided.

---

## Template Usage Principles

1. A batch represents one coherent implementation milestone.
2. Individual tasks remain independently understandable.
3. Only explicitly enumerated tasks are authorized.
4. Dependencies determine execution order.
5. Parallelism is preferred whenever safe and beneficial.
6. The coordinator owns integration and combined verification.
7. Workers operate within explicit modification boundaries.
8. Concurrent modifying agents require actual filesystem isolation.
9. Every executed task produces persistent evidence.
10. Every executed batch produces combined evidence.
11. Individual verification does not imply integration correctness.
12. Review findings must be traceable and independently inspectable.
13. Subsequent batches require explicit authorization.
14. Avoid unnecessary administrative complexity.
15. Expand coordination mechanisms only when actual development requirements justify them.

**Final principle:** One coordinating session, multiple independently assigned tasks, controlled parallel execution, persistent evidence, and verified integration.
