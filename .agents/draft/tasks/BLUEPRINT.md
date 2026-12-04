# MarketForge — Task Specification Blueprint

**Purpose:** Establish a consistent structure for defining, assigning, implementing, verifying, and integrating development tasks.

**Location:** `.agents/tasks/`

Each task must be independently understandable by an agent without access to previous conversations or unrelated architectural materials.

Tasks define the authorized implementation scope, required references, dependencies, constraints, and acceptance criteria.

---

# Task <ID> — <Task Title>

## 1. Task Metadata

| Field | Value |
|---|---|
| **Task ID** | `<initiative>-<number>` |
| **Initiative** | `<development initiative>` |
| **Type** | Implementation / Refactoring / Research / Review / Maintenance |
| **Status** | Draft / Ready / In Progress / Blocked / Verified / Integrated |
| **Execution Mode** | Independent / Coordinated |
| **Dependencies** | None / Task IDs |
| **Assigned Agent** | Optional |
| **Integration Owner** | Optional |

Task numbering establishes identity, not necessarily execution order.

Dependencies determine execution order.

## 2. Objective

Describe the expected outcome of the task.

Clearly establish:

- What must be achieved.
- Why the task is necessary.
- Which functionality or architectural area is affected.
- What constitutes a meaningful completed result.

The objective should describe the desired outcome rather than prescribe unnecessary implementation details.

## 3. Context

Provide the background required to understand the task.

Include where relevant:

- Existing implementation.
- Current limitations.
- Previous architectural decisions.
- Relevant dependencies.
- Motivation for the change.
- Expected relationship to existing functionality.

Do not assume the agent knows previous conversations or decisions that are not included in the assigned task or its explicitly referenced materials.

## 4. Required Reading

Explicitly list the architectural documents, specifications, and reference materials the agent must read.

Example:

~~~text
.agents/workshop/Component SDK Architecture.md
.agents/workshop/Component Contracts.md
~~~

### Rules

- Mandatory repository standards remain applicable.
- Read only the explicitly assigned architectural and research materials.
- Do not independently discover or apply additional architectural proposals.
- Do not interpret references to other documents as authorization to read or implement them.
- Inspect relevant source code, tests, configurations, and dependencies as necessary.
- Report missing, outdated, or conflicting assigned references.

If no additional reading is required, specify:

**None.**

## 5. Specialized Skills

List explicitly selected skills and their applicable responsibilities.

Example:

| Skill | Application |
|---|---|
| `marketforge-preallocation` | Buffer allocation and reuse |
| `marketforge-byte-oriented-parsing` | Native message parsing |

Skills must be applied only within the authorized task scope.

Do not activate additional skills independently.

If no specialized skills are required, specify:

**None.**

## 6. Dependencies

Identify tasks, interfaces, implementations, or decisions that must exist before implementation begins.

Example:

| Dependency | Required Condition |
|---|---|
| `workshop-001` | Repository restructuring integrated |
| `workshop-002` | SDK interfaces available and verified |

### Rules

- Verify dependency availability before implementation.
- Do not assume unfinished tasks are complete.
- Do not independently implement another task to satisfy a missing dependency.
- Report blocking dependencies.
- Allow parallel execution only when required interfaces and ownership boundaries are sufficiently established.

If no dependencies exist, specify:

**None.**

## 7. Authorized Scope

Define exactly what the agent is authorized to implement or modify.

Example:

- Implement component metadata loading.
- Implement local component discovery.
- Validate implementation identities.
- Add Registry tests.
- Update affected documentation.

The agent may make supporting changes genuinely required for the authorized implementation, subject to ownership restrictions.

The agent must not expand the task into unrelated architectural or roadmap work.

## 8. Out of Scope

Explicitly identify functionality that must not be implemented.

Example:

- Remote component registries.
- Automatic implementation selection.
- Canonical financial representation changes.
- General-purpose dependency solvers.
- Unrelated Engine restructuring.

Out-of-scope functionality must not be introduced merely because it appears useful or is described in an architectural reference.

Report additional requirements separately.

## 9. Ownership & Modification Boundaries

Define which files, directories, or subsystems the task owns.

This section is particularly important during coordinated multi-agent development.

### Primary Ownership

~~~text
workshop/registry/
~~~

### Permitted Supporting Changes

~~~text
forge/cli/commands/components.py
docs/content/development/workshop/
~~~

### Shared Integration Points

~~~text
Cargo.toml
Cargo.lock
forge/pyproject.toml
forge/cli/main.py
docs/zensical.toml
~~~

### Restricted Areas

~~~text
workshop/sdk/
workshop/builder/
engine/src/live_legacy/
~~~

### Rules

- Modify task-owned files freely within the authorized scope.
- Inspect relevant external implementations when necessary.
- Coordinate modifications to shared integration points during parallel development.
- Do not overwrite or interfere with another agent's work.
- Report necessary changes outside assigned ownership.
- Do not perform unrelated refactoring.

For independent tasks, ownership restrictions may be relaxed where supporting modifications are necessary.

## 10. Technical Requirements

Define the required functional and technical behavior.

Requirements should be specific enough to establish correctness without unnecessarily dictating internal implementation.

### Functional Requirements

- [ ] `<Required functionality>`
- [ ] `<Required functionality>`
- [ ] `<Required functionality>`

### Architectural Requirements

- [ ] Preserve applicable interfaces and contracts.
- [ ] Reuse existing infrastructure where appropriate.
- [ ] Maintain established subsystem responsibilities.
- [ ] Avoid unnecessary abstractions.
- [ ] Preserve relevant compatibility.

### Performance Requirements

Include only when applicable.

- Required latency or throughput targets.
- Allocation constraints.
- Memory bounds.
- Benchmark workloads.
- Permitted performance trade-offs.
- Required comparison baselines.

Do not introduce arbitrary performance targets without justification.

### Operational Requirements

Include only when applicable.

- Error handling.
- Resource cleanup.
- Recovery behavior.
- Configuration.
- Diagnostics.
- Failure safety.
- Reproducibility.

## 11. Implementation Constraints

Define specific restrictions that must remain valid throughout implementation.

Examples:

- Preserve existing historical workflows.
- Do not change public financial semantics.
- Do not introduce dynamic dispatch into the selected hot path.
- Do not introduce unnecessary dependencies.
- Do not modify established canonical representations.
- Do not remove existing compatibility interfaces.
- Do not introduce a new framework where existing infrastructure is sufficient.

Constraints supplement mandatory repository standards.

They do not replace them.

## 12. Expected Deliverables

Identify the concrete outputs expected from the task.

| Deliverable | Expected Result |
|---|---|
| Implementation | Completed authorized functionality |
| Tests | Relevant unit, integration, or conformance coverage |
| Documentation | Updated affected documentation |
| Configuration | Required configuration or schema changes |
| Artifacts | Required generated outputs or reports |
| Git | Verified task-specific commit |

Only include deliverables relevant to the task.

## 13. Acceptance Criteria

Define objectively verifiable completion conditions.

Example:

- [ ] Component metadata can be loaded successfully.
- [ ] Invalid metadata produces actionable diagnostics.
- [ ] Duplicate implementation identities are rejected.
- [ ] Registration does not overwrite existing implementations.
- [ ] Failed registration leaves existing state intact.
- [ ] Registered implementations can be resolved.
- [ ] Existing functionality remains operational.
- [ ] Relevant tests pass.
- [ ] Required documentation is updated.

Acceptance criteria describe what must be true when the task is complete.

Agents must not weaken or silently modify acceptance criteria to accommodate incomplete implementations.

## 14. Verification Requirements

Specify task-specific verification in addition to mandatory repository testing standards.

### Unit Tests

- `<Required unit test coverage>`

### Integration Tests

- `<Required integration scenarios>`

### Regression Tests

- `<Existing functionality that must remain operational>`

### Failure Scenarios

- `<Invalid inputs>`
- `<Missing dependencies>`
- `<Interrupted operations>`
- `<Resource or state failures>`

### Performance Verification

If applicable:

- `<Benchmark workload>`
- `<Reference implementation>`
- `<Required measurements>`
- `<Acceptance thresholds>`

### Required Commands

Provide exact verification commands where appropriate.

~~~bash
cargo test --locked --manifest-path engine/Cargo.toml
~~~

Commands must reflect the actual affected build configuration.

Agents must report:

- Commands executed.
- Tests selected.
- Tests passed.
- Tests failed.
- Tests skipped.
- Verification limitations.

Successful execution of a command that selects no relevant tests does not establish correctness.

## 15. Documentation Requirements

Identify documentation affected by the implementation.

Examples:

- Public documentation.
- CLI reference.
- Configuration reference.
- Architecture documentation.
- Developer guides.
- Relevant examples.
- Migration instructions.

Agents must distinguish implemented functionality from planned functionality.

Assigned architectural references should not be rewritten unless explicitly included in the task scope.

## 16. Execution & Integration Mode

### Independent Mode

The agent owns implementation, verification, and integration.

~~~text
Assigned Task
      |
      v
Implementation
      |
      v
Verification
      |
      v
Commit
      |
      v
Push to main
      |
      v
Verify Remote Integration
~~~

Follow mandatory Git and documentation publishing standards.

### Coordinated Mode

Multiple agents execute independently assigned tasks.

~~~text
Assigned Task
      |
      v
Isolated Branch / Worktree
      |
      v
Implementation
      |
      v
Verification
      |
      v
Task Commit
      |
      v
Integration Owner
      |
      v
Combined Verification
      |
      v
Push to main
~~~

Worker agents must not independently integrate into `main` unless explicitly authorized.

### Git Configuration

| Field | Value |
|---|---|
| Base Ref | `origin/main` or explicitly assigned reference |
| Branch | `<task branch>` |
| Worktree | `<assigned worktree>` |
| Integration Owner | `<agent or user>` |
| Push Destination | `origin/main` / Task branch |
| Integration Order | `<dependencies or explicit sequence>` |

Use only the fields applicable to the selected execution mode.

## 17. Blockers & Decision Policy

Agents should independently resolve ordinary implementation details within the authorized scope.

However, report:

- Missing dependencies.
- Contradictory requirements.
- Incompatible architectural references.
- Required changes outside authorized scope.
- Changes to established public contracts.
- Significant architectural deviations.
- Unavailable verification environments.
- Unresolved integration conflicts.

Do not silently expand the implementation scope to resolve architectural uncertainty.

When a blocking decision is required, stop the affected work and report:

1. The issue.
2. Why it prevents completion.
3. Available alternatives.
4. Recommended resolution.
5. Remaining unaffected work, if applicable.

## 18. Completion Report

The agent must provide a concise report containing applicable information.

### Task

- Task ID:
- Task title:
- Completion status:

### Implementation

- Completed functionality:
- Significant changes:
- Modified files or subsystems:

### Architectural Decisions

- Decisions made without explicit guidance:
- Reasons:
- Alternatives considered:
- Deviations from assigned requirements:

### Verification

| Check | Result | Notes |
|---|---|---|
| Compilation | PASS / FAIL / NOT RUN | |
| Unit tests | PASS / FAIL / NOT RUN | |
| Integration tests | PASS / FAIL / NOT RUN | |
| Regression tests | PASS / FAIL / NOT RUN | |
| Static checks | PASS / FAIL / NOT RUN | |
| Documentation | PASS / FAIL / NOT RUN | |
| Benchmarks | PASS / FAIL / NOT APPLICABLE | |

### Git

- Branch:
- Commit SHA:
- Push status:
- Integration status:

### Outstanding Items

- Blockers:
- Known limitations:
- Unverified behavior:
- Required follow-up tasks:
- Deferred functionality:

Distinguish verified outcomes from assumptions and recommendations.

---

# Task Organization Principles

## A. Directory Organization

~~~text
.agents/tasks/
│
├── workshop/
│   ├── 001-repository-restructuring.md
│   ├── 002-sdk-foundation.md
│   ├── 003-component-development.md
│   ├── 004-component-registry.md
│   └── 005-static-builder.md
│
├── live/
│   ├── 001-canonical-review.md
│   └── 002-native-parser.md
│
└── lab/
    └── Future tasks
~~~

Group tasks by development initiative.

Create directories and task files only when needed.

## B. Task Granularity

A task should represent a coherent, independently verifiable unit of work.

Avoid:

- Tasks covering entire development roadmaps.
- Tasks containing unrelated implementations.
- Excessively fragmented tasks.
- Tasks without measurable acceptance criteria.
- Tasks that depend on undocumented architectural assumptions.

Prefer tasks that include their own implementation, tests, documentation, and verification.

## C. Task Dependencies

~~~text
Repository Restructuring
           |
           v
     SDK Foundation
           |
     +-----+-----+
     |           |
     v           v
Scaffolding    Registry
     |           |
     +-----+-----+
           |
           v
    Builder Integration
~~~

Task dependencies determine execution order.

Independent tasks may execute concurrently when interfaces and ownership boundaries are established.

## D. Task Lifecycle

| Status | Meaning |
|---|---|
| **Draft** | Task is being prepared or reviewed |
| **Ready** | Task is approved and dependencies are satisfied |
| **In Progress** | An assigned agent is executing the task |
| **Blocked** | Completion requires an unresolved dependency or decision |
| **Verified** | Implementation and task-level verification are complete |
| **Integrated** | Changes are integrated and combined verification is complete |

Task status may be maintained manually.

No automated task-management infrastructure is required initially.

## E. Mandatory vs. Optional Sections

| Section | Requirement |
|---|---|
| Task identity | Mandatory |
| Objective | Mandatory |
| Context | When necessary |
| Required reading | Mandatory; may be None |
| Specialized skills | Mandatory; may be None |
| Dependencies | Mandatory; may be None |
| Authorized scope | Mandatory |
| Out of scope | Mandatory |
| Ownership | Required for coordinated development |
| Technical requirements | Mandatory |
| Implementation constraints | When necessary |
| Deliverables | Mandatory |
| Acceptance criteria | Mandatory |
| Verification | Mandatory |
| Documentation requirements | When applicable |
| Integration mode | Mandatory |
| Blocker policy | Inherited from repository standards unless specialized |
| Completion report | Mandatory |

Small tasks may combine sections where appropriate.

Do not introduce unnecessary administrative complexity.

---

# Fundamental Principles

1. Each task must be independently understandable.
2. The user explicitly selects architectural references and specialized skills.
3. Mandatory repository standards always remain applicable.
4. Task scope establishes implementation authorization.
5. Architecture documents provide context, not additional authorization.
6. Dependencies determine execution order.
7. Ownership boundaries prevent interference during parallel development.
8. Agents retain autonomy over ordinary implementation details.
9. Significant architectural decisions must be reported.
10. Acceptance criteria establish objective completion conditions.
11. Verification and integration are distinct during coordinated development.
12. Task specifications must not be silently rewritten by implementing agents.
13. Prefer simple Markdown task files and existing Git infrastructure.
14. Expand task-management procedures only when actual development requirements justify them.

**Final principle:** Give agents maximum practical implementation autonomy within explicitly defined architectural, technical, and ownership boundaries.
