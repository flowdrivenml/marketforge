# Reference — Documentation Profile

## Purpose

Provide precise, authoritative descriptions of MarketForge interfaces,
configuration parameters, schemas, protocols, and technical contracts.

Reference documentation prioritizes information density, exact definitions,
predictable organization, and efficient lookup.

## Default Authoring Parameters

~~~yaml
document_kind: reference
audience: technical

density: high
mathematical_depth: standard
implementation_detail: moderate

prose_style: reference
section_policy: adaptive

visual_density: low
collapsible_depth: low

missing_information_policy: mark as TBD
citation_style: linked references
~~~

Explicit user parameters override these defaults.

Infer operation mode and documentation status from the task.
Increase mathematical depth when exact formal definitions are required.

## Document Categories

| Category | Purpose |
|---|---|
| CLI reference | Commands, arguments, options, outputs, exit behavior |
| API reference | Signatures, inputs, outputs, exceptions, compatibility |
| Configuration reference | Parameters, types, defaults, constraints, precedence |
| Schema reference | Fields, representations, units, validation, versioning |
| Protocol reference | Message formats, sequencing, lifecycle, guarantees |
| Component reference | Interfaces, metadata, contracts, dependencies |
| Artifact reference | Physical layouts, manifests, provenance, required files |

## Recommended Structure

1. Purpose and scope.
2. Interface or contract overview.
3. Exact definitions.
4. Constraints and validation.
5. Behavioral semantics.
6. Compatibility and versioning.
7. Representative examples.
8. Related references.

Adapt the structure to the documented interface.

Do not introduce sections that provide no additional information.

## Composition

- Lead with the exact interface, schema, or configuration contract.
- Prefer concise technical definitions over extended explanations.
- Group related parameters and operations by responsibility.
- Use tables for structured information.
- Use prose to explain interactions, constraints, and non-obvious behavior.
- Define shared behavior once and reference it from applicable entries.
- Preserve exact identifiers, types, units, and accepted values.
- Keep examples focused on the documented contract.
- Link conceptual explanations and operational procedures instead of duplicating them.

Reference documentation should support both direct lookup and complete
technical understanding of the interface.

## Configuration & Parameter References

Use structured tables where practical.

| Field | Type | Default | Constraints and behavior |
|---|---|---|---|
| `<parameter>` | `<type>` | `<default>` | `<definition>` |

Establish applicable:

- Exact configuration path and accepted type.
- Required, optional, or conditional presence.
- Default and effective values.
- Valid range, units, and accepted enumerations.
- Validation and rejection conditions.
- Dependencies and interactions with other parameters.
- Configuration precedence.
- Activation conditions.
- Runtime or compile-time applicability.

Distinguish configured, default, derived, and effective values.

Do not repeat shared constraints in every parameter description.
Define the common contract once.

## CLI & API References

For commands, establish:

- Exact command syntax.
- Arguments, options, and defaults.
- Required environment and prerequisites.
- Operation effects and persistent mutations.
- Output contracts and exit behavior.
- Failure conditions and compatibility restrictions.

For APIs, establish:

- Public signatures and accepted types.
- Input and output semantics.
- Error conditions.
- State and ownership behavior.
- Relevant lifecycle, concurrency, and compatibility guarantees.

Use literal signatures and concise examples.

Avoid turning reference pages into complete operational tutorials.

## Schemas & Protocols

Document applicable:

- Schema or protocol version.
- Field names, types, units, and nullability.
- Required and conditional fields.
- Serialization and representation.
- Identity and ordering semantics.
- Validation constraints.
- Compatibility and migration requirements.
- Unknown or unsupported values.
- Integrity and failure behavior.

For financial data, preserve distinctions between native and canonical
representations, quantities, timestamp domains, and observation semantics.

Use exact mathematical definitions when prose cannot establish sufficient
precision.

## Artifact & Storage References

Describe physical layouts through directory trees and structured tables.

~~~text
<artifact>/
├── manifest.json
├── metadata.json
└── data/
    └── part-000000.parquet
~~~

| Artifact | Responsibility | Presence condition |
|---|---|---|
| `<file>` | `<purpose>` | `<required or conditional>` |

Distinguish:

- Logical identity from physical location.
- Required files from optional evidence.
- Staging output from committed artifacts.
- Publication from registration.
- Current formats from supported legacy layouts.
- Recorded integrity evidence from verified guarantees.

Do not create a separate subsection or code block for every filename
when a single table communicates the contract.

## Presentation

| Element | Usage |
|---|---|
| Tables | Parameters, fields, commands, schemas, compatibility |
| Prose | Constraints, interactions, and semantic explanations |
| Code blocks | Signatures, commands, configuration, serialized structures |
| Equations | Exact transformations and formal constraints |
| Directory trees | Physical layouts and artifact membership |
| Admonitions | Critical restrictions and compatibility warnings |
| Collapsible sections | Extended examples and supplementary details |
| Footnotes | Implementation references and supporting evidence |

Keep essential definitions, constraints, and defaults visible.

Avoid decorative diagrams and unnecessary visual complexity.

## Generated References

Prefer generated reference material when an authoritative machine-readable
schema or interface definition already exists.

- Preserve existing generators and generation workflows.
- Do not manually edit generated sections unless explicitly supported.
- Keep generated content synchronized with its authoritative source.
- Preserve stable anchors required by CLI, TUI, and configuration explorers.
- Distinguish generated field definitions from manually authored explanations.

Do not introduce a new documentation generator without a concrete requirement.

## Organization & Scalability

For substantial reference subjects:

- Separate independently meaningful contracts into dedicated pages.
- Group parameters by subsystem or responsibility.
- Maintain stable anchors for individual fields and interfaces.
- Provide concise overview pages where several references are related.
- Avoid excessive fragmentation into trivial pages.
- Preserve existing navigation and incoming references.

Do not refactor existing large reference pages merely to satisfy this profile.

Apply improved conventions to new pages and substantially rewritten sections.

## Verification

Verify technical descriptions against authoritative implementations,
schemas, configurations, and tests.

Check applicable:

- Command and API signatures.
- Parameter names, types, defaults, and constraints.
- Accepted and rejected values.
- Configuration precedence.
- Output structures and artifact membership.
- Protocol and schema compatibility.
- Generated content consistency.
- Field anchors and cross-references.

Distinguish loader defaults from repository-configured values and effective
runtime behavior.

Never infer an implementation guarantee solely from a field name,
configuration example, or external specification.

## Anti-Patterns

Avoid:

- Conversational question-and-answer headings for ordinary field definitions.
- Fragmented one-sentence paragraphs.
- Individual code fences containing only filenames or identifiers.
- Repeating the same constraints across multiple entries.
- Exhaustive operational tutorials inside reference pages.
- Describing every internal implementation detail.
- Inventing undocumented defaults or unsupported options.
- Manually rewriting generated references.
- Breaking existing field anchors or navigation.
- Hiding mandatory constraints inside collapsible sections.

## Core Principle

A reference should establish the complete technical contract with the
highest practical information density, allowing readers to locate exact
definitions without searching through redundant explanations.
