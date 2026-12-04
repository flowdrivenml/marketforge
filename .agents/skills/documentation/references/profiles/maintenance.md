# Maintenance — Documentation Profile

## Purpose

Explain how to diagnose, maintain, repair, and recover MarketForge
infrastructure, persistent state, datasets, and operational environments.

Maintenance documentation prioritizes operational correctness, data
integrity, predictable consequences, and safe recovery.

## Default Authoring Parameters

~~~yaml
document_kind: workflow
audience: technical

density: compact
mathematical_depth: minimal
implementation_detail: moderate

prose_style: procedural
section_policy: adaptive

visual_density: low
collapsible_depth: low

missing_information_policy: mark as TBD
citation_style: linked references
~~~

Explicit user parameters override these defaults.

Infer operation mode and documentation status from the task.

## Document Categories

| Category | Purpose |
|---|---|
| Diagnostics | Identify failures, inconsistencies, and degraded behavior |
| Troubleshooting | Investigate and resolve operational problems |
| Recovery | Restore valid state after interrupted or failed operations |
| Integrity verification | Establish physical and logical data consistency |
| Storage maintenance | Manage retained artifacts, datasets, and storage consumption |
| Registry maintenance | Inspect, reconcile, repair, or migrate registered metadata |
| Infrastructure maintenance | Maintain databases, runtime environments, and deployed services |
| Migration | Transition between supported formats, configurations, or versions |

## Recommended Structure

1. Condition requiring maintenance.
2. Symptoms and affected resources.
3. Diagnostic procedure.
4. Preconditions and safety requirements.
5. Maintenance or recovery procedure.
6. Expected consequences.
7. Verification of the resulting state.
8. Remaining limitations and escalation.

Adapt the structure to the operation.

Prefer the operational sequence:

**Condition → Diagnosis → Safe operation → Consequences → Verification**

## Composition

- Begin with the problem or condition the procedure addresses.
- Identify affected components, environments, and persistent resources.
- Explain how to establish the actual system state.
- Present read-only diagnostic operations before corrective mutations.
- Explain why the proposed operation is appropriate.
- State the consequences of each significant corrective action.
- Distinguish temporary mitigation from permanent resolution.
- Explain how to verify that the underlying problem has been resolved.
- Link exact command and configuration definitions rather than duplicating them.

Do not present maintenance procedures as unconditional solutions to
problems with several possible causes.

## Operational Semantics

Explicitly distinguish applicable operation categories.

| Operation | Meaning |
|---|---|
| Inspection | Read existing state without modifying it |
| Verification | Evaluate state against defined consistency requirements |
| Preview | Describe intended changes without applying them |
| Repair | Correct an established inconsistency |
| Reconciliation | Resolve differences between authoritative and retained state |
| Recovery | Restore supported operation following failure or interruption |
| Migration | Transform state into a different supported representation |
| Cleanup | Remove explicitly identified unnecessary resources |
| Deletion | Permanently remove selected records or physical artifacts |

These categories describe operational semantics, not necessarily
existing command names.

Do not imply that inspection, verification, or preview performs repair.

## Safety & Persistent State

For operations affecting persistent resources, establish:

- Target environment and resource identity.
- Required permissions and prerequisites.
- Scope of intended modifications.
- Dependencies and affected consumers.
- Backup or recovery requirements.
- Whether the operation is reversible.
- Expected changes to physical files and registered metadata.
- Behavior following interruption or partial failure.

Distinguish production and testing environments.

Distinguish registry removal from physical deletion, logical retirement
from reclaimed storage, and recovery from reconstruction.

Never describe an operation as safe or reversible without establishing
the conditions supporting that claim.

## Diagnostics

Document how readers can identify the underlying problem using
available evidence.

Relevant evidence may include:

- Error messages and structured failure codes.
- Runtime configuration and effective settings.
- Execution reports and retained logs.
- Resource consumption and operational limits.
- Publication manifests and checksums.
- Database and registry state.
- Component lifecycle and integrity status.
- Network or provider behavior.

Distinguish observed symptoms from confirmed causes.

For problems with multiple possible causes, prefer a concise
diagnostic table.

| Symptom | Possible cause | Diagnostic check | Corrective action |
|---|---|---|---|
| `<observed condition>` | `<supported explanation>` | `<verification>` | `<appropriate operation>` |

Do not recommend corrective mutations before establishing the
applicable failure condition.

## Recovery & Failure Handling

Where applicable, explain:

- Which state remains valid following failure.
- Which outputs are incomplete, invalid, or unavailable.
- Whether an interrupted operation can resume.
- Whether retrying is safe or idempotent.
- Required initialization or reconstruction.
- How partial artifacts are handled.
- How dependent operations are affected.
- Conditions requiring manual intervention.

Do not claim that recovery restores missing information unless the
actual recovery mechanism establishes that guarantee.

## Presentation

| Element | Usage |
|---|---|
| Prose | Failure explanation, decisions, consequences |
| Numbered steps | Diagnostic and corrective procedures |
| Code blocks | Inspection, verification, and maintenance commands |
| Tables | Symptoms, causes, operation effects, recovery options |
| Admonitions | Destructive operations, data-loss risks, prerequisites |
| Mermaid | Complex recovery lifecycles or decision paths |
| Collapsible sections | Supplementary diagnostics and uncommon alternatives |

Keep destructive-operation warnings, mandatory prerequisites,
irreversible consequences, and verification requirements visible.

## Verification

Establish how readers can determine whether maintenance succeeded.

Select relevant verification, including:

- Resource availability.
- Configuration validity.
- Registry consistency.
- Physical artifact integrity.
- Restored component readiness.
- Correct lifecycle state.
- Absence of the original failure condition.
- Preservation of unrelated data.
- Compatibility with dependent operations.

Distinguish command completion from successful recovery.

Do not claim that verification or recovery was performed unless
supported by actual evidence.

## Anti-Patterns

Avoid:

- Recommending destructive operations as the first diagnostic step.
- Presenting speculative causes as established findings.
- Using ambiguous resource identifiers or environments.
- Omitting the consequences of cleanup and deletion.
- Treating metadata repair as proof of physical data integrity.
- Treating process restart as proof of successful recovery.
- Repeating failed operations without investigating their cause.
- Hiding safety requirements inside collapsible sections.
- Inventing recovery capabilities or unsupported guarantees.
- Duplicating complete CLI and configuration references.

## Core Principle

Maintenance documentation must enable a technical reader to establish
the actual system state, select an appropriate corrective operation,
understand its consequences, and independently verify the outcome.
