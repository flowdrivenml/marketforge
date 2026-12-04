# Batch <ID> — Execution & Integration Evidence

**Template:** `.agents/templates/BATCH_EVIDENCE.md`

This document records the execution, delegation, integration, verification, and completion status of an entire MarketForge development batch.

The coordinator is responsible for producing this evidence.

Individual task verification does not establish combined implementation correctness. Batch evidence must independently establish whether the authorized tasks were correctly coordinated, integrated, verified, and published.

Follow the mandatory requirements defined in `.agents/standards/tasks.md`.

Replace placeholders with actual execution results. Remove irrelevant optional sections, but never omit failures, limitations, or incomplete requirements.

---

## 1. Batch Identity

| Field | Value |
|---|---|
| **Batch ID** | `<batch ID>` |
| **Title** | `<batch title>` |
| **Batch Specification** | `<relative path to README.md>` |
| **Execution Mode** | Independent / Coordinated |
| **Coordinator** | `<agent identifier or role>` |
| **Final Status** | Verified / Integrated / Blocked / Failed / Cancelled |
| **Started At** | `<UTC timestamp>` |
| **Completed At** | `<UTC timestamp>` |
| **Execution Duration** | `<actual duration, if available>` |

### Evidence Identity

| Field | Value |
|---|---|
| **Evidence Revision** | `<attempt or revision identifier>` |
| **Previous Evidence** | `<path or None>` |
| **Starting Commit** | `<Git SHA>` |
| **Integration Branch** | `<branch name>` |
| **Tested Integrated Revision** | `<Git SHA>` |
| **Integration Target** | `origin/main` |
| **Observed Remote Revision** | `<Git SHA, when verified>` |

Evidence must identify the exact integrated implementation evaluated.

Do not present verification performed against individual worker branches as verification of the final integrated implementation.

---

## 2. Executive Summary

<Provide a concise factual summary of the batch outcome.>

Include:

- Overall objective.
- Completed functionality.
- Number of authorized and completed tasks.
- Actual parallel execution.
- Integration outcome.
- Combined verification outcome.
- Significant architectural decisions.
- Important blockers and limitations.
- Final remote integration status.

Distinguish verified outcomes from incomplete requirements and future recommendations.

---

## 3. Authorized Batch Scope

### Batch Objectives

| Objective | Result | Supporting Evidence |
|---|---|---|
| `<authorized objective>` | Complete / Partial / Not Achieved | `<reference>` |
| `<authorized objective>` | Complete / Partial / Not Achieved | `<reference>` |

### Scope Compliance

- [ ] Only explicitly authorized tasks were executed.
- [ ] Assigned architectural references were respected.
- [ ] Only explicitly selected specialized skills were used.
- [ ] Task ownership boundaries were respected.
- [ ] Deferred functionality was not introduced.
- [ ] Subsequent batches were not executed.
- [ ] Unrelated changes were preserved.

### Scope Deviations

| Deviation | Reason | Authorization | Impact |
|---|---|---|---|
| `<deviation>` | `<reason>` | `<authorization reference>` | `<impact>` |

If no deviations occurred, state **None**.

Do not treat architectural discoveries or worker recommendations as authorization for additional implementation.

---

## 4. Authorized Task Inventory

Record every task enumerated in the assigned batch specification.

| Task ID | Title | Assigned Worker | Task Status | Integration Status | Evidence |
|---|---|---|---|---|---|
| `<batch>-01` | `<title>` | `<worker>` | VERIFIED | Integrated | `<path>` |
| `<batch>-02` | `<title>` | `<worker>` | VERIFIED | Integrated | `<path>` |
| `<batch>-03` | `<title>` | `<worker>` | BLOCKED | Not Integrated | `<path>` |

### Task Status Summary

| Status | Count |
|---|---:|
| Authorized | `<count>` |
| Verified | `<count>` |
| Integrated | `<count>` |
| Blocked | `<count>` |
| Failed | `<count>` |
| Cancelled | `<count>` |
| Not Started | `<count>` |

Verified and integrated counts may overlap.

Every authorized task must remain visible in the final inventory, including tasks that failed or were never started.

Every executed task must have persistent evidence.

Tasks that were not executed must have an explicit explanation.

---

## 5. References & Skills

### Coordinator References

| Reference | Application |
|---|---|
| `<explicitly assigned document>` | `<coordination or integration purpose>` |

### Specialized Skills

| Skill | Assigned To | Actual Application |
|---|---|---|
| `<skill>` | `<coordinator or worker>` | `<usage>` |

If no specialized skills were assigned, state **None**.

### Reference Conflicts

| Conflict | Affected Tasks | Resolution |
|---|---|---|
| `<conflicting requirement>` | `<task IDs>` | `<resolution or blocker>` |

Record any missing, outdated, or contradictory assigned architectural requirements.

Do not independently expand the set of architectural references.

---

## 6. Starting Repository Baseline

Record the repository state before batch execution.

| Property | Observed State |
|---|---|
| Starting reference | `<reference>` |
| Starting commit | `<Git SHA>` |
| Working tree | Clean / Modified |
| Existing user changes | `<description or None>` |
| Existing agent changes | `<description or None>` |
| Relevant feature configurations | `<configuration>` |
| Required fixtures | `<inventory or reference>` |
| Required environments | `<availability>` |

### Baseline Verification

| Verification | Result | Evidence |
|---|---|---|
| `<baseline check>` | PASS / FAIL / NOT RUN | `<reference>` |

### Existing Limitations

Identify failures or limitations that existed before implementation.

Distinguish:

- Pre-existing defects.
- Missing fixtures or environments.
- Unsupported functionality.
- Known compatibility restrictions.
- Existing verification failures.

Do not attribute pre-existing problems to the new implementation without evidence.

Likewise, do not classify newly introduced regressions as pre-existing failures without confirming the baseline.

---

## 7. Dependency Resolution

Record how external and internal task dependencies were satisfied.

### External Dependencies

| Dependency | Required Condition | Observed State | Result |
|---|---|---|---|
| `<previous batch>` | `<requirement>` | `<revision or status>` | PASS / FAIL / BLOCKED |
| `<interface or artifact>` | `<requirement>` | `<observed availability>` | PASS / FAIL / BLOCKED |

### Internal Dependencies

| Dependent Task | Required Task | Available Revision | Dependency Result |
|---|---|---|---|
| `<batch>-02` | `<batch>-01` | `<Git SHA>` | PASS / BLOCKED |
| `<batch>-03` | `<batch>-01` | `<Git SHA>` | PASS / BLOCKED |

Record how required implementation revisions became available to dependent workers.

Do not rely exclusively on conversational completion reports.

### Unresolved Dependencies

| Dependency | Affected Tasks | Impact | Required Action |
|---|---|---|---|
| `<dependency>` | `<task IDs>` | `<impact>` | `<resolution>` |

If no unresolved dependencies remain, state **None**.

---

## 8. Delegation & Agent Assignment

Record the actual delegation arrangement.

| Agent | Role | Assigned Task | Working Directory | Branch |
|---|---|---|---|---|
| `<agent>` | Coordinator | Batch integration | `<path>` | `<branch>` |
| `<agent>` | Worker | `<task ID>` | `<worktree>` | `<branch>` |
| `<agent>` | Reviewer | `<review scope>` | `<path>` | Read-only |

### Assignment Verification

Confirm that workers received:

- Exact task specifications.
- Authorized architectural references.
- Explicit ownership boundaries.
- Required dependencies.
- Assigned working environments.
- Evidence requirements.
- Integration restrictions.

### Agent Availability

Record any limitations affecting delegation:

- Subagents unavailable.
- Session concurrency limits.
- Worker execution failures.
- Cancelled assignments.
- Resource constraints.
- Tasks unsuitable for independent execution.

Do not claim agents were spawned or assignments completed when they were not.

---

## 9. Actual Execution History

Record the execution arrangement that actually occurred, rather than merely repeating the proposed batch schedule.

### Execution Timeline

| Task | Started At | Completed At | Duration | Outcome |
|---|---|---|---|---|
| `<batch>-01` | `<UTC>` | `<UTC>` | `<duration>` | VERIFIED |
| `<batch>-02` | `<UTC>` | `<UTC>` | `<duration>` | VERIFIED |
| `<batch>-03` | `<UTC>` | `<UTC>` | `<duration>` | BLOCKED |

Use actual timestamps where available.

Do not fabricate execution durations.

### Actual Execution Waves

| Wave | Tasks | Execution Mode | Outcome |
|---|---|---|---|
| 1 | `<task IDs>` | Sequential | `<result>` |
| 2 | `<task IDs>` | Parallel | `<result>` |
| 3 | `<task IDs>` | Parallel | `<result>` |
| 4 | Integration | Coordinator | `<result>` |

### Execution Structure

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

Replace this diagram with the actual execution arrangement where useful.

### Parallelism Assessment

| Property | Observed Result |
|---|---|
| Configured concurrency limit | `<limit>` |
| Maximum concurrent workers observed | `<count>` |
| Tasks executed concurrently | `<task IDs>` |
| Tasks executed sequentially | `<task IDs>` |
| Parallel review performed | Yes / No |
| Execution arrangement changed | Yes / No |

### Scheduling Deviations

Explain why the actual execution arrangement differed from the proposed arrangement.

Examples:

- Dependency discovered during implementation.
- Shared interface required stabilization.
- Ownership conflict.
- Resource contention.
- Worker failure.
- Reduced subagent availability.

Only report measured execution-time improvements when a valid comparison exists.

Parallel execution alone does not establish a quantified productivity improvement.

---

## 10. Ownership & Isolation Evidence

### Ownership Compliance

| Task | Assigned Ownership | Observed Modifications | Result |
|---|---|---|---|
| `<task ID>` | `<paths>` | `<paths or diff reference>` | PASS / FAIL |

### Shared Integration Points

| File or Subsystem | Assigned Owner | Modification | Resolution |
|---|---|---|---|
| `Cargo.toml` | Coordinator | `<change>` | `<resolution>` |
| `Cargo.lock` | Coordinator | `<change>` | `<resolution>` |
| `<shared interface>` | `<owner>` | `<change>` | `<resolution>` |

### Isolation Verification

- [ ] Concurrent modifying workers used isolated working directories.
- [ ] Worker branches were independently identifiable.
- [ ] Workers did not switch or overwrite shared checkouts.
- [ ] Existing user and agent changes were preserved.
- [ ] Workers did not independently integrate into `origin/main`.
- [ ] Shared-file modifications were coordinated.

Explain non-applicable items.

### Ownership Violations

| Violation | Affected Task | Impact | Resolution |
|---|---|---|---|
| `<violation>` | `<task ID>` | `<impact>` | `<resolution>` |

If no ownership violations were identified, state **None identified**.

---

## 11. Shared Resource Coordination

Record significant resource-management decisions affecting execution or verification.

| Resource | Coordination Applied | Observed Outcome |
|---|---|---|
| CPU | `<policy>` | `<outcome>` |
| Memory | `<policy>` | `<outcome>` |
| Cargo compilation | `<policy>` | `<outcome>` |
| Database | `<isolation>` | `<outcome>` |
| Fixtures | `<access policy>` | `<outcome>` |
| Network | `<coordination>` | `<outcome>` |
| Benchmarks | `<isolation>` | `<outcome>` |

Remove irrelevant resource categories.

### Resource-Related Issues

Record:

- Compilation contention.
- Resource exhaustion.
- Shared database conflicts.
- Fixture availability problems.
- Network or exchange rate-limit issues.
- Benchmark interference.
- Other operational constraints.

Do not claim benchmark comparability when concurrent workloads materially affected measurements.

---

## 12. Individual Task Evidence

The coordinator must inspect the evidence produced by every executed task.

| Task | Report | Acceptance Criteria | Verification | Revision Confirmed |
|---|---|---|---|---|
| `<batch>-01` | `<report path>` | PASS | PASS | Yes |
| `<batch>-02` | `<report path>` | PASS | PASS | Yes |
| `<batch>-03` | `<report path>` | BLOCKED | NOT RUN | Yes / No |

### Evidence Review

For each completed task, verify:

- Evidence corresponds to the assigned task.
- Implementation revision is identifiable.
- Acceptance criteria were evaluated individually.
- Verification commands were actually executed.
- Relevant outputs and exit statuses are retained.
- Test counts are credible.
- Significant decisions were disclosed.
- Known limitations are documented.
- Integration requirements are explicit.

### Evidence Deficiencies

| Task | Deficiency | Required Correction | Resolution |
|---|---|---|---|
| `<task ID>` | `<missing or insufficient evidence>` | `<action>` | `<result>` |

A worker's reported `VERIFIED` status is not sufficient when its evidence does not establish mandatory acceptance criteria.

---

## 13. Integrated Implementation Summary

Describe the combined functionality produced by the batch.

### Completed Functionality

- `<integrated capability>`
- `<integrated capability>`
- `<integrated capability>`

### Combined Architecture

~~~text
<Existing subsystem>
          |
          v
<Integrated component A>
          |
          v
<Integrated component B>
          |
          v
<Completed workflow>
~~~

Include diagrams where useful.

### Main Architectural Changes

| Area | Previous State | Integrated State |
|---|---|---|
| `<subsystem>` | `<previous behavior>` | `<new behavior>` |

### Reused Functionality

| Existing Implementation | Reuse Within Batch |
|---|---|
| `<source path or symbol>` | `<reused behavior>` |

### Incomplete Functionality

| Requirement | Remaining Work | Reason |
|---|---|---|
| `<requirement>` | `<remaining work>` | `<reason>` |

Do not describe planned or partially implemented functionality as completed.

---

## 14. Git Integration History

Record the exact task revisions and integration sequence.

### Task Commits

| Task | Branch | Implementation Commit(s) | Tested Revision |
|---|---|---|---|
| `<batch>-01` | `<branch>` | `<Git SHAs>` | `<Git SHA>` |
| `<batch>-02` | `<branch>` | `<Git SHAs>` | `<Git SHA>` |

### Integration Sequence

| Order | Task or Correction | Source Revision | Resulting Revision | Method |
|---:|---|---|---|---|
| 1 | `<task ID>` | `<SHA>` | `<SHA>` | Merge / Cherry-pick / Rebase / Other |
| 2 | `<task ID>` | `<SHA>` | `<SHA>` | `<method>` |
| 3 | `<integration correction>` | `<SHA>` | `<SHA>` | `<method>` |

### Integration Conflicts

| Conflict | Affected Files | Cause | Resolution | Reverification |
|---|---|---|---|---|
| `<conflict>` | `<paths>` | `<cause>` | `<resolution>` | `<evidence reference>` |

If no conflicts occurred, state **None**.

### Integration Corrections

| Correction | Affected Tasks | Reason | Commit |
|---|---|---|---|
| `<correction>` | `<task IDs>` | `<reason>` | `<SHA>` |

Distinguish ordinary integration corrections from architectural changes requiring additional authorization.

### Combined Change Inventory

Retain the actual Git diff summary.

~~~text
<actual integrated diff summary>
~~~

Identify significant changes to:

- Repository structure.
- Package manifests.
- Shared interfaces.
- Dependencies.
- Configuration.
- Public APIs.
- Documentation.
- Test infrastructure.

---

## 15. Architectural & Integration Decisions

Record significant decisions made during coordination or integration.

### Decision BD-01 — <Title>

| Field | Value |
|---|---|
| **Decision** | `<selected approach>` |
| **Context** | `<problem requiring resolution>` |
| **Explicitly Prescribed** | Yes / No |
| **Decision Owner** | `<coordinator or authorized agent>` |
| **Reason** | `<technical justification>` |
| **Alternatives** | `<alternatives considered>` |
| **Trade-offs** | `<costs or limitations>` |
| **Affected Tasks** | `<task IDs>` |
| **Authorization** | `<reference, where required>` |
| **Evidence** | `<source or verification reference>` |

Repeat for significant decisions.

Individual worker decisions may be referenced through their task evidence rather than duplicated.

### Pending Decisions

| Decision | Affected Areas | Reason Unresolved | Required Action |
|---|---|---|---|
| `<decision>` | `<subsystems>` | `<reason>` | `<action>` |

The coordinator must explicitly disclose decisions made without direct user guidance.

---

## 16. Batch Acceptance Criteria

Evaluate every original batch acceptance criterion.

| ID | Acceptance Criterion | Related Tasks | Result | Supporting Evidence |
|---|---|---|---|---|
| BAC-01 | `<original criterion>` | `<task IDs>` | PASS / FAIL / BLOCKED / NOT RUN | `<reference>` |
| BAC-02 | `<original criterion>` | `<task IDs>` | PASS / FAIL / BLOCKED / NOT RUN | `<reference>` |
| BAC-03 | `<original criterion>` | `<task IDs>` | PASS / FAIL / BLOCKED / NOT RUN | `<reference>` |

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

Acceptance criteria must be evaluated against the actual integrated implementation.

Do not weaken, replace, or omit criteria to accommodate incomplete work.

---

## 17. Combined Verification Environment

| Property | Value |
|---|---|
| Tested Integrated Revision | `<Git SHA>` |
| Operating System | `<OS and version>` |
| Architecture | `<architecture>` |
| Rust Toolchain | `<version>` |
| Cargo Version | `<version>` |
| Python Version | `<version>` |
| Cargo Features | `<feature combinations>` |
| Build Profiles | `<profiles>` |
| Test Configuration | `<configuration references>` |
| Fixture Inventory | `<fixture references>` |
| Database Environment | `<sanitized description>` |
| External Network | Enabled / Disabled / Not Required |

Include only applicable properties.

Record any material differences between worker verification environments and combined verification environments.

Do not include credentials or sensitive configuration.

---

## 18. Combined Verification Summary

Combined verification must be performed against the actual integrated implementation.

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

Explain every relevant failed, unavailable, or non-applicable verification category.

Individual worker results may supplement combined verification but must not replace required integrated checks.

---

## 19. Verification Command Evidence

Retain actual combined verification output in:

~~~text
verification.txt
~~~

### BVER-01 — <Verification Name>

| Field | Value |
|---|---|
| **Purpose** | `<requirement being verified>` |
| **Tested Revision** | `<Git SHA>` |
| **Working Directory** | `<relative path>` |
| **Started At** | `<UTC timestamp>` |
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
<actual relevant output>
~~~

#### Interpretation

<Describe what the result establishes and any remaining limitations.>

Repeat for additional verification commands.

### Verification Integrity

- Record actual commands and results.
- Preserve original process exit statuses.
- Retain relevant standard output and standard error.
- Identify interrupted or timed-out operations.
- Distinguish initial failures from subsequent successful verification.
- Reverify affected functionality after integration corrections.
- Do not reconstruct missing logs from assumptions.

A successful command selecting zero relevant tests does not establish verification.

---

## 20. Combined Test Results

### Executed Suites

| Suite | Passed | Failed | Ignored | Skipped | Result |
|---|---:|---:|---:|---:|---|
| `<suite>` | `<count>` | `<count>` | `<count>` | `<count>` | PASS / FAIL |

### Feature & Configuration Matrix

| Configuration | Compilation | Tests | Static Checks |
|---|---|---|---|
| `<configuration>` | PASS / FAIL / NOT RUN | PASS / FAIL / NOT RUN | PASS / FAIL / NOT RUN |

### Test Selection

Describe:

- Selected test suites.
- Feature combinations.
- Test filters.
- Required environments.
- Tests excluded from execution.
- Reasons for skipped or unavailable checks.

Keep worker-level test totals separate from combined test totals.

Do not calculate misleading aggregate counts by summing overlapping or repeated test executions.

### Integration Failures

| Test or Check | Failure | Root Cause | Resolution |
|---|---|---|---|
| `<check>` | `<observed failure>` | `<cause>` | `<resolution or blocker>` |

### Skipped & Unavailable Verification

| Check | Reason | Effect on Acceptance |
|---|---|---|
| `<check>` | `<reason>` | `<impact>` |

---

## 21. Regression & Compatibility Evidence

Verify that the integrated batch preserves existing required functionality.

| Existing Capability | Baseline | Integrated Result | Evidence |
|---|---|---|---|
| `<capability>` | `<observed state>` | PASS / FAIL / NOT RUN | `<reference>` |

Relevant areas may include:

- Existing historical workflows.
- Legacy Live functionality.
- Public Rust interfaces.
- Python APIs.
- CLI/TUI workflows.
- Configuration compatibility.
- Dataset and storage compatibility.
- Build targets.
- Installation procedures.
- Financial semantics.
- Operational behavior.

### Before/After Comparison

| Property | Before Batch | After Batch | Assessment |
|---|---|---|---|
| `<property>` | `<observed baseline>` | `<observed result>` | `<assessment>` |

Only report comparisons supported by actual inspection or verification.

---

## 22. Independent Review

Record independent reviews performed against the integrated implementation.

Detailed review evidence may be retained in:

~~~text
review.md
~~~

### Review Inventory

| Reviewer | Scope | Reviewed Revision | Status |
|---|---|---|---|
| `<reviewer>` | Architecture | `<SHA>` | Complete / Partial / Not Performed |
| `<reviewer>` | Correctness | `<SHA>` | Complete / Partial / Not Performed |
| `<reviewer>` | Testing | `<SHA>` | Complete / Partial / Not Performed |
| `<reviewer>` | Performance | `<SHA>` | Complete / Partial / Not Applicable |

### Review Findings

| ID | Classification | Finding | Source Reference | Status |
|---|---|---|---|---|
| BREV-01 | Blocking | `<finding>` | `<path and symbol>` | Open / Resolved |
| BREV-02 | Required Correction | `<finding>` | `<reference>` | Open / Resolved |
| BREV-03 | Recommendation | `<finding>` | `<reference>` | Deferred / Resolved |
| BREV-04 | Observation | `<finding>` | `<reference>` | Recorded |

### Correction Evidence

| Finding | Correction | Corrected Revision | Reverification |
|---|---|---|---|
| BREV-01 | `<correction>` | `<SHA>` | `<verification reference>` |

Preserve resolved findings as part of the development history.

Blocking findings and required corrections must be resolved before successful batch integration.

### Final Review Assessment

<Describe the outcome of independent review and any remaining recommendations.>

If no independent review was performed, explicitly state this and explain why.

---

## 23. Performance Evidence

Include only when performance requirements or claims are applicable.

Detailed measurements may be maintained in:

~~~text
benchmarks.md
~~~

### Benchmark Context

| Property | Value |
|---|---|
| Baseline Revision | `<Git SHA>` |
| Integrated Revision | `<Git SHA>` |
| Workload | `<representative workload>` |
| Input Identity | `<dataset or fixture digest>` |
| Hardware | `<hardware>` |
| Build Configuration | `<profile and compiler settings>` |
| Execution Topology | `<topology>` |
| Sample Count | `<actual count>` |
| Repetitions | `<actual count>` |
| Resource Isolation | `<conditions>` |

### Combined Performance Results

| Metric | Baseline | Integrated Implementation | Change |
|---|---:|---:|---:|
| p50 latency | `<value>` | `<value>` | `<difference>` |
| p99 latency | `<value>` | `<value>` | `<difference>` |
| p99.9 latency | `<value>` | `<value>` | `<difference>` |
| Throughput | `<value>` | `<value>` | `<difference>` |
| Allocations | `<value>` | `<value>` | `<difference>` |
| Peak memory | `<value>` | `<value>` | `<difference>` |
| CPU consumption | `<value>` | `<value>` | `<difference>` |

Include only measured metrics.

Specify units and relevant measurement conditions.

### Interpretation

Describe:

- Measured improvements.
- Measured regressions.
- Variability.
- Trade-offs.
- Measurement limitations.
- Correctness and semantic equivalence evidence.

Individual component benchmarks do not establish end-to-end pipeline improvements.

Do not claim that parallel development reduced implementation time by a particular amount without an appropriate comparison.

---

## 24. Batch-Specific Artifacts

Record additional evidence required by the batch specification.

Examples:

- Before/after repository structure.
- Dependency graphs.
- Generated source code.
- Configuration manifests.
- Financial conformance comparisons.
- Compatibility matrices.
- Build artifacts.
- Recovery traces.
- Benchmark datasets.
- Profiling reports.

| Artifact ID | Description | Location | Content Digest | Related Criteria |
|---|---|---|---|---|
| BART-01 | `<description>` | `<path>` | `<checksum>` | `<BAC IDs>` |
| BART-02 | `<description>` | `<path>` | `<checksum>` | `<BAC IDs>` |

For externally retained artifacts, record:

- Exact storage location.
- Artifact size.
- Content checksum.
- Related implementation revision.
- Availability and retention limitations.
- Independent inspection or reproduction procedure.

Do not commit unnecessary large artifacts or sensitive information.

---

## 25. Documentation Evidence

### Documentation Changes

| Document | Responsible Task | Change | Verification |
|---|---|---|---|
| `<path>` | `<task ID>` | Added / Updated / Removed | `<result>` |

### Combined Documentation Review

- [ ] Public documentation describes the actual integrated functionality.
- [ ] Shared documentation changes are consistent.
- [ ] Documentation navigation remains valid.
- [ ] CLI and configuration references are synchronized.
- [ ] Examples remain accurate.
- [ ] Migration requirements are documented.
- [ ] Known limitations are disclosed.
- [ ] Planned functionality is distinguished from implemented functionality.
- [ ] Applicable documentation verification passed.

Explain non-applicable items.

### Documentation Publishing

| Property | Result |
|---|---|
| Publishing Required | Yes / No |
| Publishing Revision | `<Git SHA>` |
| Publishing Status | Verified / Pending / Failed / Not Applicable |
| Publishing Evidence | `<workflow or deployment reference>` |

Do not claim successful publishing without confirming the actual result.

---

## 26. Remote Integration Evidence

Record the final integration status.

| Property | Value |
|---|---|
| Integration Target | `origin/main` |
| Starting Remote Revision | `<Git SHA>` |
| Tested Integrated Revision | `<Git SHA>` |
| Final Published Revision | `<Git SHA>` |
| Observed Remote Revision | `<Git SHA>` |
| Push Status | PASS / FAIL / NOT RUN |
| Remote Verification | PASS / FAIL / NOT RUN |
| Working Tree Status | Clean / Modified |
| Integration Status | Integrated / Blocked / Pending / Not Applicable |

### Integration Verification

Record the actual commands used to establish remote integration.

~~~bash
<actual remote verification command>
~~~

~~~text
<actual relevant output>
~~~

### Revision Consistency

Confirm that the published implementation corresponds to the verified integrated implementation.

If the remote revision differs because of subsequent changes:

- Verify that the required task commits remain present.
- Identify changes occurring after combined verification.
- Determine whether those changes affect verification validity.
- Perform additional verification where required.

Do not claim that an observed remote revision contains the batch without establishing the relevant commit relationships.

### Evidence-Only Commits

Distinguish:

- Worker implementation commits.
- Integration commits.
- Tested implementation revisions.
- Evidence-only commits.
- Final published revisions.

Do not attempt to record a commit's own final SHA within that same commit.

Final push and remote verification information may be recorded in subsequent evidence or the coordinator's final report.

---

## 27. Blockers, Failures & Limitations

This section is mandatory.

### Blocked Tasks

| Task | Blocker | Affected Dependencies | Required Resolution |
|---|---|---|---|
| `<task ID>` | `<blocker>` | `<task IDs>` | `<resolution>` |

### Failed Tasks

| Task | Observed Failure | Investigation | Current Status |
|---|---|---|---|
| `<task ID>` | `<failure>` | `<findings>` | `<status>` |

### Known Limitations

| Limitation | Affected Area | Consequence |
|---|---|---|
| `<limitation>` | `<subsystem>` | `<impact>` |

### Unverified Behavior

| Behavior | Reason Not Verified | Remaining Risk |
|---|---|---|
| `<behavior>` | `<reason>` | `<risk>` |

### Incomplete Integration

| Task or Requirement | Reason | Required Action |
|---|---|---|
| `<item>` | `<reason>` | `<action>` |

If no blockers, failures, or limitations remain, explicitly state **None identified**.

Do not interpret the absence of identified defects as proof that no defects exist.

---

## 28. Follow-Up & Deferred Work

| Item | Origin | Reason | Priority |
|---|---|---|---|
| `<follow-up>` | `<task or review finding>` | `<reason>` | Required / Recommended / Optional |

Distinguish:

- Incomplete current requirements.
- Required integration corrections.
- Recommended future improvements.
- Explicitly deferred functionality.
- New architectural decisions requiring review.

The presence of a follow-up item does not authorize implementation.

Do not begin subsequent batches automatically.

---

## 29. Final Batch Completion Assessment

### Completion Checklist

- [ ] All authorized tasks are accounted for.
- [ ] Required task dependencies were satisfied.
- [ ] Independent tasks were parallelized where practical.
- [ ] Concurrent modifications were properly isolated.
- [ ] Ownership boundaries were respected.
- [ ] Individual task evidence is complete.
- [ ] Required task acceptance criteria passed.
- [ ] Verified implementations were integrated.
- [ ] Integration conflicts were resolved.
- [ ] Required batch acceptance criteria passed.
- [ ] Combined verification succeeded.
- [ ] Required independent reviews were completed.
- [ ] Blocking review findings were resolved.
- [ ] Required documentation was synchronized.
- [ ] Required artifacts were retained.
- [ ] Significant architectural decisions were disclosed.
- [ ] Blockers and limitations were disclosed.
- [ ] Tested integrated revision is identifiable.
- [ ] Batch evidence is complete.
- [ ] Authorized changes were committed.
- [ ] Remote integration was verified.
- [ ] Documentation publishing was verified where applicable.

Unchecked items must be explained.

### Final Status

`VERIFIED` / `INTEGRATED` / `BLOCKED` / `FAILED` / `CANCELLED`

### Final Assessment

<Explain why the selected status is justified by the retained evidence.>

### Outstanding Requirements

<Identify anything preventing complete verification or integration.>

A batch must not be marked `INTEGRATED` merely because every worker individually completed its assigned task.

---

# Batch Evidence Directory Structure

Batch evidence is maintained under:

~~~text
.agents/tasks/<batch>/
│
├── README.md
├── 01-<task-name>.md
├── 02-<task-name>.md
├── 03-<task-name>.md
│
└── evidence/
    │
    ├── 01-<task-name>/
    │   ├── report.md
    │   ├── verification.txt
    │   ├── review.md
    │   ├── benchmarks.md
    │   └── artifacts/
    │
    ├── 02-<task-name>/
    │   ├── report.md
    │   └── verification.txt
    │
    ├── 03-<task-name>/
    │   ├── report.md
    │   └── verification.txt
    │
    └── batch/
        ├── report.md
        ├── verification.txt
        ├── review.md
        ├── benchmarks.md
        └── artifacts/
~~~

## Evidence Requirements

| File | Requirement |
|---|---|
| `batch/report.md` | Mandatory |
| `batch/verification.txt` | Mandatory when combined verification was executed |
| `batch/review.md` | Required when independent batch review is performed |
| `batch/benchmarks.md` | Required when detailed performance evidence is applicable |
| `batch/artifacts/` | Optional supporting artifacts |
| Individual task reports | Mandatory for every executed task |

Create only applicable supporting files.

## Verification Log Format

~~~text
============================================================
BVER-01 — <Combined Verification Name>
============================================================

Tested Revision:
    <Git SHA>

Working Directory:
    <directory>

Started:
    <UTC timestamp>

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

Repeat for each significant combined verification command.

Preserve meaningful failed attempts and subsequent successful verification.

Identify sanitized or shortened output explicitly.

---

# Coordinator Final Report

The conversational report should remain concise.

Use the persistent batch report for detailed evidence.

## Batch

- Batch ID:
- Objective:
- Final status:

## Task Outcomes

| Task | Status | Integration |
|---|---|---|
| `<task ID>` | `<status>` | `<status>` |

## Parallel Execution

- Workers used:
- Maximum concurrent workers:
- Tasks executed concurrently:
- Significant scheduling limitations:

## Combined Verification

- Compilation:
- Tests:
- Static checks:
- Documentation:
- Independent review:
- Performance verification, if applicable:

## Architectural Decisions

- Significant decisions made without explicit guidance.
- Deviations and integration corrections.

## Git

- Starting revision:
- Tested integrated revision:
- Final published revision:
- Remote verification:

## Evidence

~~~text
.agents/tasks/<batch>/evidence/batch/report.md
~~~

## Outstanding Items

- Blockers:
- Limitations:
- Unverified behavior:
- Required follow-up:

---

# Evidence Retention Rules

1. Retain evidence for successful and unsuccessful batches.
2. Preserve individual worker reports.
3. Preserve actual combined verification results.
4. Maintain traceability to exact implementation revisions.
5. Preserve significant integration conflicts and their resolutions.
6. Retain independent review findings, including resolved findings.
7. Commit concise, sanitized evidence.
8. Store large artifacts separately where appropriate.
9. Record external artifact locations and checksums.
10. Preserve meaningful previous verification attempts.
11. Never present stale evidence as verification of changed implementations.
12. Never include credentials or sensitive runtime configuration.
13. Never fabricate missing execution history, test results, or performance measurements.

---

# Fundamental Principles

1. **Every executed task must produce independently inspectable evidence.**
2. **Every executed batch must establish its combined implementation outcome.**
3. Individual worker success does not establish integration correctness.
4. Actual execution history must distinguish parallel and sequential work.
5. Dependencies and implementation ownership must remain traceable.
6. Integration corrections must be documented and reverified.
7. Acceptance criteria must be evaluated against the integrated implementation.
8. Significant architectural decisions must be disclosed.
9. Performance claims require measured, comparable evidence.
10. Failed and blocked tasks must remain visible.
11. Remote integration must be independently confirmed.
12. Completion must be supported by evidence rather than agent assertions.
13. Reports should remain concise without sacrificing traceability.
14. Subsequent implementation requires explicit authorization.

**Final principle:** A batch is complete only when its authorized tasks, integrated implementation, combined verification, and required publication are supported by persistent, independently inspectable evidence.
