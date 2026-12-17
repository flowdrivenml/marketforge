# Architectural Context Resolution

## 1. Purpose

Automatically establish the architectural context required by an authorized task without requiring the user to enumerate design documents or reproduce established requirements.

Minimize context consumption while preserving architectural correctness.

## 2. Discovery

Identify the subsystems, capabilities, interfaces and dependencies affected by the assignment.

Discover relevant architectural materials under `.agents/design/`.

Prefer subsystem `README.md` files as navigation entry points.

Use their documentation tables and section references to locate applicable:

- `DESIGN.md` sections.
- `IMPLEMENTATION.md` sections.
- Specialized design documents.
- Dependent subsystem specifications.

Where navigation documents are unavailable, inspect relevant filenames and section headings.

Do not recursively load entire design directories.

## 3. Selective Loading

Read only architectural material directly relevant to the authorized task.

Expand reading scope when necessary to establish affected contracts, dependencies, invariants or implementation boundaries.

Use section-level navigation and targeted file reads where practical.

Do not load unrelated architecture merely because it belongs to the same subsystem.

Explicit user restrictions on architectural references take precedence over automatic discovery. Report resulting limitations.

Mandatory repository standards remain applicable independently of architectural reference selection.

## 4. Interpretation

Distinguish:

- Established architectural decisions.
- Proposed implementation mechanisms.
- Illustrative examples.
- Experimental alternatives.
- Deferred functionality.
- Unresolved requirements.

Verify architectural assumptions against existing source code, interfaces, configurations and tests.

Identify conflicts, obsolete specifications and missing architectural decisions.

Do not silently reconcile conflicting requirements or treat provisional examples as finalized interfaces.

Resolve ordinary implementation decisions autonomously within established architectural constraints.

## 5. Task Integration

During planning, derive applicable architectural constraints and dependencies from relevant design materials.

Reference source documents and section identifiers in task specifications instead of reproducing their contents.

During execution, establish applicable architectural context before modifying affected functionality.

During review, evaluate the implementation against the original requirements and applicable architectural constraints.

During revision, preserve established architectural constraints and reassess affected references.

Record relevant document paths and sections in task specifications or result reports. Record their source revision where necessary for reproducibility.

## 6. Delegation

The coordinator identifies shared architectural constraints and task-specific references.

Provide each worker with only the references and architectural requirements relevant to its assignment.

Workers may discover additional directly relevant materials when required to understand affected interfaces or dependencies.

Do not require every worker to consume the complete architectural context of the batch.

## 7. Authorization

Architectural discovery is automatic when relevant to the assigned task.

Discovery does not authorize implementation of additional architectural functionality.

The user's assignment defines implementation scope. Design documents constrain its implementation.

Do not automatically:

- Implement deferred or unrelated functionality.
- Execute subsequent roadmap tasks.
- Modify architectural decisions.
- Expand skill selection merely because a design note mentions another capability.

Select skills for the authorized work under `AGENTS.md` §4.

## Core Principle

Discover architecture automatically, load context selectively, preserve established constraints and execute only authorized work.
