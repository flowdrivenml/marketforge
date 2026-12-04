# Task <ID> — Execution Evidence

**Template:** `.agents/templates/TASK_EVIDENCE.md`

This document records the implementation, verification, architectural decisions, and completion status of an individual MarketForge task.

Evidence must allow the user, coordinator, or an independent reviewer to evaluate the task without access to the original agent conversation.

Follow the mandatory evidence requirements defined in `.agents/standards/tasks.md`.

Replace placeholders with actual execution results. Remove irrelevant optional sections, but never omit failures, limitations, or incomplete requirements.

---

## 1. Task Identity

| Field | Value |
|---|---|
| **Task ID** | `<task ID>` |
| **Batch** | `<batch ID and title>` |
| **Task Specification** | `<relative path>` |
| **Execution Mode** | Independent / Coordinated |
| **Agent Role** | Worker / Reviewer / Independent |
| **Final Status** | Verified / Integrated / Blocked / Failed / Cancelled |
| **Started At** | `<UTC timestamp>` |
| **Completed At** | `<UTC timestamp>` |
| **Execution Duration** | `<actual duration, if available>` |

### Evidence Identity

| Field | Value |
|---|---|
| **Evidence Revision** | `<revision or attempt identifier>` |
| **Previous Evidence** | `<path or None>` |
| **Starting Commit** | `<Git SHA>` |
| **Tested Implementation Commit** | `<Git SHA>` |
| **Task Branch** | `<branch name>` |
| **Worktree** | `<assigned location>` |

Evidence must identify the exact implementation that was evaluated.

Do not reuse verification results from an earlier implementation revision without establishing their continued applicability.

---

## 2. Executive Summary

<Provide a concise factual summary of the task outcome.>

Include:

- What was implemented or investigated.
- Whether the objective was achieved.
- Whether mandatory acceptance criteria were satisfied.
- Significant architectural decisions.
- Important limitations.
- Current integration status.

Distinguish completed functionality from proposed or incomplete functionality.

---

## 3. Authorized Scope

### Assigned Responsibilities

Summarize the responsibilities established by the original task specification.

| Responsibility | Status | Notes |
|---|---|---|
| `<authorized responsibility>` | Complete / Partial / Not Implemented | `<notes>` |
| `<authorized responsibility>` | Complete / Partial / Not Implemented | `<notes>` |

### Scope Compliance

- [ ] Implementation remained within the authorized scope.
- [ ] Assigned ownership boundaries were respected.
- [ ] Unrelated functionality was not modified.
- [ ] Deferred functionality was not introduced.
- [ ] Required supporting changes are documented.

### Deviations

List any deviations from the assigned scope.

If none occurred, state **None**.

| Deviation | Reason | Authorization | Impact |
|---|---|---|---|
| `<change>` | `<reason>` | `<authorization reference>` | `<impact>` |

Do not silently reinterpret task requirements to accommodate the implementation.

---

## 4. References & Skills Used

### Mandatory Standards

Record the mandatory repository standards actually consulted.

- `<standard path>`

### Assigned Architectural References

| Reference | Application |
|---|---|
| `<authorized document path>` | `<how it informed implementation>` |

### Specialized Skills

| Skill | Application |
|---|---|
| `<explicitly assigned skill>` | `<actual usage>` |

If no specialized skills were assigned, state **None**.

### Reference Conflicts

Record missing, outdated, or contradictory requirements encountered in assigned materials.

If none were identified, state **None**.

---

## 5. Dependency Verification

Identify the dependencies available during execution.

| Dependency | Required Condition | Observed State | Result |
|---|---|---|---|
| `<task or interface>` | `<requirement>` | `<actual state or revision>` | PASS / FAIL / BLOCKED |
| `<artifact or environment>` | `<requirement>` | `<actual availability>` | PASS / FAIL / BLOCKED |

Record relevant dependency commit identifiers, artifact versions, or configuration revisions.

Do not claim dependency availability based solely on another agent's completion report.

---

## 6. Implementation Summary

Describe the implemented functionality and its relationship to the assigned objective.

### Completed Functionality

- `<implemented capability>`
- `<implemented capability>`
- `<implemented capability>`

### Implementation Architecture

Describe the relevant structure and interactions.

Include diagrams where they improve independent review.

~~~text
<Component or subsystem>
           |
           v
<Implemented functionality>
           |
           v
<Result>
~~~

### Reused Functionality

| Existing Implementation | Reuse |
|---|---|
| `<existing source path or symbol>` | `<reused behavior>` |

Identify existing implementations reused rather than duplicated.

### Incomplete Functionality

| Requirement | Remaining Work | Reason |
|---|---|---|
| `<requirement>` | `<remaining work>` | `<reason>` |

If all authorized functionality was completed, state **None**.

---

## 7. Source Changes

Record meaningful implementation changes.

### Modified Files

| Path | Change Type | Responsibility |
|---|---|---|
| `<path>` | Added / Modified / Removed / Renamed | `<purpose>` |

For large tasks, a grouped subsystem summary may accompany the complete Git change inventory.

### Important Source References

| Requirement | Source Path | Symbol or Relevant Location |
|---|---|---|
| FR-01 | `<path>` | `<function, type, module, or line range>` |
| AR-01 | `<path>` | `<relevant implementation>` |

Source references must correspond to the tested implementation revision.

Prefer stable symbol names alongside line references where available.

### Public Interface Changes

| Interface | Previous Behavior | New Behavior | Compatibility |
|---|---|---|---|
| `<interface>` | `<previous>` | `<new>` | Compatible / Breaking |

If no public interfaces changed, state **None**.

### Dependency Changes

| Dependency | Change | Justification |
|---|---|---|
| `<dependency>` | Added / Updated / Removed | `<reason>` |

If no dependencies changed, state **None**.

### Configuration Changes

| Configuration | Change | Compatibility |
|---|---|---|
| `<configuration path>` | `<change>` | `<impact>` |

---

## 8. Architectural Decisions

Record significant decisions made during implementation, particularly decisions that were not explicitly prescribed by the user or task specification.

Ordinary implementation details do not require individual decision records.

### Decision AD-01 — <Title>

| Field | Value |
|---|---|
| **Decision** | `<selected approach>` |
| **Context** | `<problem requiring a decision>` |
| **Explicitly Prescribed** | Yes / No |
| **Reason** | `<technical justification>` |
| **Alternatives** | `<reasonable alternatives considered>` |
| **Trade-offs** | `<costs or limitations>` |
| **Affected Areas** | `<subsystems and interfaces>` |
| **Evidence** | `<source references, tests, or measurements>` |

Repeat for additional significant decisions.

### Pending Architectural Decisions

| Decision | Why It Remains Open | Required Action |
|---|---|---|
| `<decision>` | `<reason>` | `<review or follow-up>` |

Do not present unresolved architectural questions as finalized decisions.

---

## 9. Requirements Traceability

Map the original technical requirements to their implementation and verification evidence.

| Requirement ID | Requirement Summary | Implementation Reference | Verification Reference | Result |
|---|---|---|---|---|
| FR-01 | `<requirement>` | `<source>` | `<verification ID>` | PASS / FAIL / BLOCKED / NOT RUN |
| AR-01 | `<requirement>` | `<source>` | `<verification ID>` | PASS / FAIL / BLOCKED / NOT RUN |
| OR-01 | `<requirement>` | `<source>` | `<verification ID>` | PASS / FAIL / BLOCKED / NOT RUN |
| PR-01 | `<requirement>` | `<source>` | `<benchmark ID>` | PASS / FAIL / BLOCKED / NOT RUN |

Use requirement identifiers from the original task specification.

Do not create replacement requirements to conceal incomplete implementation.

---

## 10. Acceptance Criteria

Evaluate every acceptance criterion from the assigned task.

| ID | Acceptance Criterion | Result | Supporting Evidence |
|---|---|---|---|
| AC-01 | `<original criterion>` | PASS / FAIL / BLOCKED / NOT RUN | `<evidence reference>` |
| AC-02 | `<original criterion>` | PASS / FAIL / BLOCKED / NOT RUN | `<evidence reference>` |
| AC-03 | `<original criterion>` | PASS / FAIL / BLOCKED / NOT RUN | `<evidence reference>` |

### Result Definitions

| Result | Meaning |
|---|---|
| **PASS** | Sufficient evidence establishes the requirement |
| **FAIL** | Requirement was evaluated and is not satisfied |
| **BLOCKED** | Verification depends on an unavailable requirement |
| **NOT RUN** | Required verification was not performed |
| **NOT APPLICABLE** | Requirement does not apply, with explicit justification |

### Acceptance Summary

| Result | Count |
|---|---:|
| PASS | `<count>` |
| FAIL | `<count>` |
| BLOCKED | `<count>` |
| NOT RUN | `<count>` |
| NOT APPLICABLE | `<count>` |
| **Total** | `<count>` |

A task must not be marked verified when mandatory acceptance criteria remain failed, blocked, or unverified.

---

## 11. Verification Environment

Record the environment relevant to the executed checks.

| Property | Value |
|---|---|
| Tested implementation revision | `<Git SHA>` |
| Operating system | `<OS and version>` |
| Architecture | `<architecture>` |
| Rust toolchain | `<version, if applicable>` |
| Cargo version | `<version, if applicable>` |
| Python version | `<version, if applicable>` |
| Enabled Cargo features | `<features>` |
| Build profile | `<profile>` |
| Test configuration | `<configuration reference>` |
| Fixture inventory | `<fixture references>` |
| Database environment | `<sanitized environment description>` |
| External network access | Enabled / Disabled / Not Required |

Include additional hardware or environment details when relevant to the task.

Do not record credentials or sensitive configuration.

---

## 12. Verification Summary

Record all applicable verification categories.

| Verification | Result | Evidence |
|---|---|---|
| Compilation | PASS / FAIL / NOT RUN / N/A | `<reference>` |
| Formatting | PASS / FAIL / NOT RUN / N/A | `<reference>` |
| Static analysis | PASS / FAIL / NOT RUN / N/A | `<reference>` |
| Unit tests | PASS / FAIL / NOT RUN / N/A | `<reference>` |
| Integration tests | PASS / FAIL / NOT RUN / N/A | `<reference>` |
| Regression tests | PASS / FAIL / NOT RUN / N/A | `<reference>` |
| Conformance tests | PASS / FAIL / NOT RUN / N/A | `<reference>` |
| Replay tests | PASS / FAIL / NOT RUN / N/A | `<reference>` |
| Failure scenarios | PASS / FAIL / NOT RUN / N/A | `<reference>` |
| Network tests | PASS / FAIL / NOT RUN / N/A | `<reference>` |
| Documentation | PASS / FAIL / NOT RUN / N/A | `<reference>` |
| Performance | PASS / FAIL / NOT RUN / N/A | `<reference>` |

Explain every relevant `NOT RUN` or `NOT APPLICABLE` result.

Do not imply that omitted verification succeeded.

---

## 13. Verification Command Evidence

Retain actual verification output in:

~~~text
verification.txt
~~~

For each significant verification command, establish a corresponding evidence entry.

### VER-01 — <Verification Name>

| Field | Value |
|---|---|
| **Purpose** | `<requirement being verified>` |
| **Working Directory** | `<relative path>` |
| **Implementation Revision** | `<Git SHA>` |
| **Started At** | `<timestamp>` |
| **Duration** | `<actual duration>` |
| **Exit Status** | `<actual process exit code>` |
| **Result** | PASS / FAIL / BLOCKED |
| **Output Reference** | `verification.txt`, `<section or line range>` |

#### Executed Command

~~~bash
<exact command actually executed>
~~~

#### Relevant Output

~~~text
<actual relevant command output>
~~~

#### Interpretation

<Explain what the result establishes and what it does not establish.>

Repeat for additional verification commands.

### Verification Integrity

- Record commands exactly as executed.
- Preserve the original process exit status.
- Retain relevant standard output and standard error.
- Do not fabricate or reconstruct missing output.
- Identify interrupted or timed-out operations.
- Identify whether verification was executed before or after subsequent corrections.
- Do not treat successful compilation as proof of behavioral correctness.

A successful command that executes no relevant tests does not establish correctness.

---

## 14. Test Results

### Executed Test Suites

| Suite | Passed | Failed | Ignored | Skipped | Result |
|---|---:|---:|---:|---:|---|
| `<suite>` | `<count>` | `<count>` | `<count>` | `<count>` | PASS / FAIL |
| `<suite>` | `<count>` | `<count>` | `<count>` | `<count>` | PASS / FAIL |

### Test Selection

Explain which test configurations, feature combinations, filters, and environments were selected.

Identify any tests excluded by configuration or unavailable dependencies.

Do not invent counts that the test framework does not provide.

Do not double-count tests executed repeatedly across overlapping suites.

### Failed Tests

| Test | Failure | Investigation | Resolution |
|---|---|---|---|
| `<test name>` | `<observed failure>` | `<findings>` | `<resolution or blocker>` |

Retain meaningful failures even if subsequent corrections resolved them.

### Skipped & Unavailable Tests

| Test or Suite | Reason | Effect on Acceptance |
|---|---|---|
| `<test>` | `<reason>` | `<impact>` |

Distinguish intentionally ignored tests from tests that could not be executed.

### Added or Updated Tests

| Test | Behavior Verified | Source Reference |
|---|---|---|
| `<test name>` | `<verified requirement>` | `<path and symbol>` |

---

## 15. Regression & Compatibility Evidence

Document the effect of the implementation on existing functionality.

| Existing Capability | Verification Method | Result | Evidence |
|---|---|---|---|
| `<capability>` | `<test or observed behavior>` | PASS / FAIL / NOT RUN | `<reference>` |

Where applicable, include:

- Existing public API compatibility.
- Existing CLI/TUI behavior.
- Historical workflow preservation.
- Financial semantic compatibility.
- Configuration compatibility.
- File format compatibility.
- Build configuration compatibility.
- Existing operational behavior.

### Before/After Comparison

| Property | Baseline | New Implementation | Assessment |
|---|---|---|---|
| `<property>` | `<observed baseline>` | `<observed result>` | `<assessment>` |

Only report baseline values that were actually established.

Identify limitations in comparisons where baseline measurements are unavailable.

---

## 16. Failure & Recovery Verification

Include when applicable.

| Scenario | Expected Behavior | Observed Behavior | Result |
|---|---|---|---|
| `<invalid input>` | `<expected>` | `<observed>` | PASS / FAIL |
| `<interrupted operation>` | `<expected>` | `<observed>` | PASS / FAIL |
| `<missing dependency>` | `<expected>` | `<observed>` | PASS / FAIL |

Potential scenarios include:

- Invalid configuration.
- Malformed input.
- Missing files.
- Duplicate identifiers.
- Resource exhaustion.
- Interrupted writes.
- Connection loss.
- Invalid component state.
- Failed registration.
- Failed compilation.
- Recovery failure.

Verify that failures do not silently produce invalid state, corrupted artifacts, or misleading success reports.

---

## 17. Performance Evidence

Include only when performance requirements or claims are applicable.

Detailed measurements may be maintained in:

~~~text
benchmarks.md
~~~

### Benchmark Identity

| Field | Value |
|---|---|
| Benchmark ID | `<identifier>` |
| Implementation Revision | `<Git SHA>` |
| Reference Implementation | `<baseline and revision>` |
| Workload | `<representative input>` |
| Input Identity | `<dataset, fixture, or digest>` |
| Hardware | `<CPU, memory, relevant hardware>` |
| Build Configuration | `<profile and compiler options>` |
| Measurement Procedure | `<method>` |
| Warmup | `<procedure>` |
| Sample Count | `<actual count>` |
| Repetitions | `<actual count>` |
| Resource Isolation | `<execution conditions>` |

### Results

| Metric | Baseline | Implementation | Change |
|---|---:|---:|---:|
| p50 latency | `<value>` | `<value>` | `<difference>` |
| p99 latency | `<value>` | `<value>` | `<difference>` |
| p99.9 latency | `<value>` | `<value>` | `<difference>` |
| Throughput | `<value>` | `<value>` | `<difference>` |
| Allocations | `<value>` | `<value>` | `<difference>` |
| Peak memory | `<value>` | `<value>` | `<difference>` |
| CPU consumption | `<value>` | `<value>` | `<difference>` |

Include only metrics that were actually measured.

Specify units for every measurement.

### Correctness Before Comparison

Identify the conformance evidence establishing that the compared implementations perform equivalent work.

Do not compare implementations as interchangeable if they produce materially different outputs or guarantees.

### Performance Interpretation

Describe:

- Observed improvements.
- Observed regressions.
- Measurement variability.
- Relevant trade-offs.
- Conditions limiting the conclusions.

Do not generalize benchmark results beyond the measured workloads and environments.

Do not claim performance improvements without measured evidence.

---

## 18. Task-Specific Artifacts

Record additional evidence explicitly required by the task.

Examples:

- Repository structure before and after migration.
- Generated Rust source.
- Cargo dependency graph.
- Resolved component metadata.
- Build manifests.
- Configuration schemas.
- Financial conformance results.
- Compatibility matrices.
- Recovery traces.
- Benchmark reports.
- Executable artifacts.

| Artifact ID | Description | Location | Content Digest | Related Requirements |
|---|---|---|---|---|
| ART-01 | `<description>` | `<path>` | `<checksum>` | `<requirement IDs>` |
| ART-02 | `<description>` | `<path>` | `<checksum>` | `<requirement IDs>` |

For externally retained artifacts, additionally record:

- Storage location.
- Artifact size.
- Availability.
- Retention limitations.
- Procedure for independent inspection or reproduction.

Do not retain sensitive information or unnecessary large artifacts in Git.

---

## 19. Documentation Evidence

| Document | Change | Reason | Verification |
|---|---|---|---|
| `<path>` | Added / Updated / Removed | `<purpose>` | `<result>` |

### Documentation Impact Review

Confirm that relevant documentation was evaluated.

- [ ] Public functionality is accurately documented.
- [ ] Public interfaces are synchronized.
- [ ] Configuration changes are documented.
- [ ] Examples remain accurate.
- [ ] Known limitations are documented.
- [ ] Planned functionality is distinguished from implemented functionality.
- [ ] Applicable documentation verification was executed.

For non-applicable items, record the reason.

### Documentation Publishing

| Property | Result |
|---|---|
| Publishing required | Yes / No |
| Publishing responsibility | Worker / Coordinator / Independent agent |
| Publishing status | Verified / Pending / Failed / Not Applicable |
| Evidence | `<workflow or deployment reference>` |

During coordinated execution, publication may remain the coordinator's responsibility.

Do not claim successful documentation publishing before verification.

---

## 20. Independent Review

Include when review was performed.

Detailed findings may be stored in:

~~~text
review.md
~~~

### Review Metadata

| Field | Value |
|---|---|
| Reviewer | `<reviewer role or identifier>` |
| Reviewed Revision | `<Git SHA>` |
| Review Scope | `<assigned scope>` |
| Review Status | Complete / Partial / Not Performed |

### Review Findings

| ID | Classification | Finding | Source Reference | Resolution |
|---|---|---|---|---|
| REV-01 | Blocking / Required Correction / Recommendation / Observation | `<finding>` | `<source>` | Open / Resolved / Deferred |

### Correction Evidence

| Finding | Correction | Corrected Revision | Reverification |
|---|---|---|---|
| REV-01 | `<change>` | `<Git SHA>` | `<verification reference>` |

Review findings must distinguish confirmed defects from recommendations.

Do not remove findings merely because they were resolved.

### Remaining Review Concerns

Record unresolved recommendations, risks, and limitations.

If no independent review was performed, explicitly state this rather than implying review completion.

---

## 21. Git & Integration Evidence

### Task Git Information

| Property | Value |
|---|---|
| Starting Commit | `<Git SHA>` |
| Task Branch | `<branch>` |
| Implementation Commit(s) | `<Git SHAs>` |
| Tested Revision | `<Git SHA>` |
| Evidence Commit(s) | `<Git SHAs, when available>` |
| Working Tree Status | Clean / Modified |
| Task Branch Push Status | Pushed / Not Pushed / Not Authorized |
| Integration Status | Pending / Integrated / Blocked / Not Applicable |

### Change Inventory

Record the actual Git diff summary.

~~~text
<actual diff summary>
~~~

### Integration Information

For independently integrated tasks:

| Property | Value |
|---|---|
| Integration Target | `origin/main` |
| Integrated Revision | `<Git SHA>` |
| Remote Verification | PASS / FAIL / NOT RUN |
| Remote Revision | `<observed Git SHA>` |

For coordinated worker tasks, record:

- Exact task implementation commit.
- Evidence location.
- Required integration dependencies.
- Shared-file modifications awaiting integration.
- Known integration risks.

The coordinator establishes final integration evidence separately.

### Commit Identity Rules

Verification evidence must identify the implementation revision actually tested.

When evidence is committed separately, distinguish implementation commits from evidence-only commits.

Do not attempt to record a commit's own final SHA within that same commit.

Any final commit identifier unavailable when writing the evidence file should be reported after the commit is created or recorded in subsequent coordinator evidence.

---

## 22. Blockers, Failures & Limitations

This section is mandatory.

### Blockers

| Blocker | Affected Requirement | Impact | Required Resolution |
|---|---|---|---|
| `<blocker>` | `<requirement>` | `<impact>` | `<resolution>` |

### Known Limitations

| Limitation | Scope | Consequence |
|---|---|---|
| `<limitation>` | `<affected area>` | `<practical consequence>` |

### Unverified Behavior

| Behavior | Reason Not Verified | Remaining Risk |
|---|---|---|
| `<behavior>` | `<reason>` | `<risk>` |

### Failed Attempts

Document meaningful failed implementation or verification attempts.

| Attempt | Observed Failure | Resolution |
|---|---|---|
| `<attempt>` | `<failure>` | `<resolution or remaining blocker>` |

If no blockers, failures, or limitations remain, explicitly state **None identified**.

Do not claim that no defects exist merely because none were identified during verification.

---

## 23. Integration Handoff

Required for coordinated workers.

### Completed Work

- `<verified functionality>`
- `<available implementation>`
- `<available evidence>`

### Integration Requirements

- `<required dependency>`
- `<required shared-file modification>`
- `<required integration order>`
- `<required combined verification>`

### Integration Risks

- `<known risk>`
- `<compatibility consideration>`

### Coordinator Actions

| Action | Required | Reason |
|---|---|---|
| `<action>` | Yes / No | `<reason>` |

Provide sufficient information for the coordinator to integrate the task without reconstructing the original agent conversation.

Do not independently execute additional batch tasks.

---

## 24. Follow-Up & Deferred Work

Identify necessary follow-up work without automatically authorizing it.

| Item | Reason | Priority |
|---|---|---|
| `<follow-up task>` | `<reason>` | Required / Recommended / Optional |

Distinguish:

- Work necessary to satisfy incomplete current requirements.
- Work required for integration.
- Recommended future improvements.
- Explicitly deferred functionality.
- New architectural questions.

The presence of a follow-up item does not authorize implementation.

---

## 25. Final Completion Assessment

### Task Completion Checklist

- [ ] Authorized objective achieved.
- [ ] Required functionality implemented.
- [ ] Ownership boundaries respected.
- [ ] Mandatory acceptance criteria passed.
- [ ] Relevant tests passed.
- [ ] Applicable static checks passed.
- [ ] Required build configurations verified.
- [ ] Required documentation synchronized.
- [ ] Required artifacts retained.
- [ ] Significant architectural decisions documented.
- [ ] Blockers and limitations disclosed.
- [ ] Tested implementation revision identified.
- [ ] Persistent evidence complete.
- [ ] Assigned Git responsibilities completed.
- [ ] Integration handoff complete, where applicable.

Unchecked items must be explained.

### Final Status

`VERIFIED` / `INTEGRATED` / `BLOCKED` / `FAILED` / `CANCELLED`

### Final Assessment

<Explain why the selected status is justified by the retained evidence.>

### Outstanding Requirements

<Identify anything that prevents complete verification or integration.>

A worker's `VERIFIED` status does not establish combined batch correctness or remote integration.

---

# Evidence Directory Structure

Individual task evidence is maintained under:

~~~text
.agents/tasks/<batch>/evidence/<task-id>/
│
├── report.md
├── verification.txt
├── review.md
├── benchmarks.md
└── artifacts/
~~~

| File | Requirement |
|---|---|
| `report.md` | Mandatory |
| `verification.txt` | Mandatory when verification was executed |
| `review.md` | Required when independent review is performed |
| `benchmarks.md` | Required when detailed performance evidence is applicable |
| `artifacts/` | Optional task-specific supporting artifacts |

Use only the files necessary for the executed task.

## Verification Log Format

The verification log should contain clearly identifiable command sections.

~~~text
============================================================
VER-01 — <Verification Name>
============================================================

Revision:
    <Git SHA>

Working Directory:
    <directory>

Started:
    <timestamp>

Command:
    <actual command>

------------------------------------------------------------
OUTPUT
------------------------------------------------------------

<actual stdout and stderr>

------------------------------------------------------------
RESULT
------------------------------------------------------------

Exit Status:
    <exit code>

Duration:
    <actual duration>

Result:
    PASS / FAIL / BLOCKED

============================================================
~~~

Repeat for each significant verification command.

Preserve meaningful failed attempts and subsequent successful verification.

If output is sanitized or shortened, explicitly identify the modification and retain sufficient evidence to support the reported result.

## Evidence Retention Rules

- Retain evidence for successful and unsuccessful tasks.
- Commit concise, sanitized reports and relevant verification output.
- Store large evidence artifacts separately when appropriate.
- Record checksums and locations for external artifacts.
- Preserve the relationship between evidence and implementation revisions.
- Do not overwrite meaningful historical evidence without retaining its history.
- Do not include secrets or sensitive runtime configuration.
- Do not fabricate missing measurements or test results.

---

# Evidence Quality Principles

1. **Evidence must support claims, not merely repeat them.**
2. Every original acceptance criterion must have an explicit result.
3. Actual verification commands and results must be retained.
4. Evidence must identify the exact implementation evaluated.
5. Significant architectural decisions must be disclosed.
6. Performance claims require comparable measurements.
7. Failed and blocked tasks require evidence.
8. Skipped verification must be reported.
9. Individual task verification does not imply integration correctness.
10. Evidence should be sufficient for an independent reviewer to reproduce or investigate the results.
11. Keep evidence concise where possible without sacrificing traceability.
12. Do not introduce administrative complexity unrelated to the task.

---

## Fundamental Principle

**A task is not verified because an agent claims it is complete. It is verified when its implementation, acceptance criteria, and actual verification results establish completion.**

Persistent evidence enables independent review, reproducibility, controlled parallel development, and reliable integration.
