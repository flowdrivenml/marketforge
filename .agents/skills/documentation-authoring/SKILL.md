---
name: documentation-authoring
description: >
  Create, rewrite, structure, and review MarketForge technical
  documentation. Use when writing or updating Zensical pages,
  research methodologies, scientific specifications, architecture
  documentation, workflows, concepts, references, or examples.
  Selects the appropriate writing style, mathematical depth,
  presentation elements, and document structure based on content.
---

# Documentation Authoring

## Purpose

This skill governs how MarketForge documentation is written.

Its responsibility is to transform technical information into
accurate, coherent, structured, and maintainable documentation.

The skill determines:

- Appropriate documentation style.
- Document structure and section organization.
- Technical depth.
- Mathematical presentation.
- Use of prose, tables, diagrams, and code.
- Presentation of assumptions and limitations.
- Treatment of scientific evidence.
- Relationships to other documentation.
- Appropriate Zensical presentation features.

The objective is not merely to format Markdown.

Documentation must communicate a coherent technical explanation,
preserve precise meaning, and remain useful as the project evolves.

This skill manages document authoring.

It does not replace project-wide development standards.

---

## 1. Mandatory Standards

Before authoring documentation, read:

- `.agents/standards/documentation.md`
- `.agents/standards/documentation-style.md`
- `.agents/standards/documentation-structure.md`

For validation and publication, follow:

- `.agents/standards/documentation-publishing.md`

For internal Spectra feature specifications, additionally read:

- `.agents/prompts/feature_documentation_style.md`

Document-specific requirements take precedence over general
stylistic preferences when they conflict.

Do not duplicate the contents of these standards.

---

## 2. Authoring Modes

The skill supports three operating modes.

### Create

Create documentation from source material.

Responsibilities:

1. Identify the document's purpose and audience.
2. Select the appropriate documentation category.
3. Examine related documentation.
4. Verify the source material.
5. Establish the document structure.
6. Write the document using the selected style.
7. Validate accuracy, consistency, and presentation.

Do not invent missing technical information.

### Rewrite

Improve an existing document.

Responsibilities:

1. Read the existing document.
2. Identify its authoritative information.
3. Preserve correct technical meaning.
4. Improve organization and explanation.
5. Remove unnecessary repetition.
6. Correct inconsistent terminology.
7. Improve mathematical clarity where applicable.
8. Preserve important assumptions and limitations.
9. Update references and links where necessary.

Rewriting must not silently change the described methodology,
interface, or implementation contract.

### Review

Evaluate documentation without automatically rewriting it.

Review:

- Technical accuracy.
- Document organization.
- Mathematical correctness.
- Terminology.
- Clarity and readability.
- Internal consistency.
- Completeness.
- References.
- Compatibility with the documentation renderer.

Identify actionable improvements.

For review-only tasks, do not modify documentation unless requested.

---

## 3. Authoring Parameters

The skill may accept explicit authoring parameters.

When parameters are not supplied, infer appropriate values from
the documentation task and existing project conventions.

Do not require the user to configure every parameter.

### Parameter Model

```yaml
mode: create

document_kind: method
domain: research
audience: technical
status: experimental

density: high
mathematical_depth: rigorous
implementation_detail: moderate

prose_style: continuous
section_policy: adaptive

visual_density: moderate
collapsible_depth: moderate

missing_information_policy: mark as TBD
citation_style: linked references
```

### Supported Values

| Parameter | Values |
| --- | --- |
| `mode` | `create`, `rewrite`, `review` |
| `document_kind` | `workflow`, `concept`, `reference`, `architecture`, `method`, `optimization`, `validation`, `domain-overview`, `empirical-study` |
| `audience` | `user`, `developer`, `technical` |
| `status` | `proposed`, `experimental`, `stable`, `deprecated` |
| `density` | `compact`, `high`, `explanatory` |
| `mathematical_depth` | `minimal`, `standard`, `rigorous` |
| `implementation_detail` | `none`, `moderate`, `deep` |
| `prose_style` | `continuous`, `procedural`, `reference` |
| `section_policy` | `fixed`, `adaptive` |
| `visual_density` | `low`, `moderate`, `high` |
| `collapsible_depth` | `low`, `moderate`, `high` |
| `missing_information_policy` | `ask`, `mark as TBD`, `omit` |
| `citation_style` | `linked references` |

Parameters control presentation, not factual content.

Never invent technical details to satisfy a selected writing style.

### Adaptive Defaults

Choose sensible defaults based on document purpose.

For example:

**Workflow documentation**

- Procedural prose.
- Moderate detail.
- Limited mathematics.
- Verified examples.
- Explicit prerequisites and expected results.

**Architecture documentation**

- High technical density.
- Continuous explanatory prose.
- Moderate implementation detail.
- Diagrams when relationships are complex.
- Explicit component responsibilities.

**Scientific methodology**

- High technical density.
- Continuous technical prose.
- Rigorous mathematics.
- Explicit assumptions.
- Explicit temporal semantics.
- Detailed interpretation and validation.

**Reference documentation**

- Precise definitions.
- Structured tables.
- Minimal explanatory repetition.
- Exact types, defaults, and constraints.

Preserve established local conventions when extending an existing page.

---

## 4. Document Type Selection

Determine the document type before selecting its structure.

### Workflow

Explains how to perform an operation.

Emphasize:

- Purpose.
- Prerequisites.
- Configuration.
- Execution.
- Expected results.
- Verification.
- Troubleshooting.

Prefer clear procedures and reproducible commands.

### Concept

Explains an underlying technical idea or system guarantee.

Emphasize:

- Definitions.
- Motivation.
- Relationships.
- Semantics.
- Invariants.
- Interpretation.
- Limitations.

Prefer continuous explanatory prose.

### Reference

Defines exact interfaces and contracts.

Emphasize:

- Signatures.
- Parameters.
- Data types.
- Defaults.
- Constraints.
- Schemas.
- Compatibility.
- Error conditions.

Prefer precise descriptions and structured tables.

### Architecture

Explains the organization and behavior of a system.

Emphasize:

- Component responsibilities.
- Ownership.
- Dependencies.
- Data flow.
- Lifecycle.
- Concurrency.
- Failure boundaries.
- Design decisions.

Use diagrams where they improve understanding.

### Scientific Method

Defines a technical or mathematical methodology.

Emphasize:

- Motivation.
- Formal definition.
- Assumptions.
- Mathematical transformations.
- Temporal behavior.
- Parameters.
- Outputs.
- Validation.
- Limitations.

Use rigorous mathematics and continuous technical reasoning.

### Optimization

Defines an optimization problem and its solution methodology.

Distinguish:

- Search space.
- Objective.
- Constraints.
- Feasibility.
- Trial validity.
- Optimization procedure.
- Selection criteria.
- Validation.
- Robustness.

Do not confuse optimization objectives with evaluation metrics.

### Validation

Defines how a model, method, or system is evaluated.

Emphasize:

- Target quantity or estimand.
- Evaluation design.
- Temporal splitting.
- Information availability.
- Leakage controls.
- Metrics.
- Diagnostics.
- Uncertainty.
- Acceptance criteria.

### Domain Overview

Explains relationships among methods or concepts.

Prefer a coherent conceptual explanation.

Link to individual specifications rather than duplicating their
complete mathematical definitions.

### Empirical Study

Documents a completed investigation.

An appropriate structure may include:

- Abstract.
- Research question.
- Data.
- Methodology.
- Experimental design.
- Results.
- Discussion.
- Limitations.
- Conclusions.

Do not present hypothetical results as completed experiments.

---

## 5. Structural Model

Use an adaptive document structure unless a specialized standard
requires fixed sections.

Do not create empty sections merely to satisfy a template.

### Scientific Methodology Structure

A methodology document may use the following structure.

#### Summary

Explain:

- What the method does.
- Why it exists.
- Its principal constraint.
- Its intended interpretation.

#### Purpose and Scope

Define the problem and its boundaries.

Explain what the method does not attempt to solve.

#### Formal Definition

Provide:

- Mathematical notation.
- Formal objectives.
- Definitions.
- Mathematical relationships.

#### Inputs and Assumptions

Identify:

- Required information.
- Data structures.
- Preconditions.
- Modeling assumptions.
- Relevant limitations.

#### Method

Explain the algorithm or methodology in logical order.

Connect each transformation to its purpose.

#### Parameters and Invariants

Distinguish:

- Configurable parameters.
- Derived quantities.
- Fixed methodological requirements.
- Numerical constraints.
- Invariants.

#### Causality and Temporal Semantics

Where relevant, explain:

- Event time.
- Observation time.
- Processing time.
- Information availability.
- Temporal alignment.
- Look-ahead restrictions.
- Leakage risks.
- Warmup requirements.

#### Outputs and Interpretation

Explain:

- Produced values.
- Resulting state.
- Output structures.
- Interpretation.
- What the results do not imply.

#### Validation

Describe:

- Verification methods.
- Expected invariants.
- Evaluation metrics.
- Diagnostic checks.
- Robustness tests.
- Acceptance criteria.

#### Limitations and Failure Modes

Describe known weaknesses and conditions under which the
method is invalid or unreliable.

#### Implementation

Explain the relationship between the methodology and its
implementation.

Reference relevant:

- Python components.
- Rust components.
- Configuration.
- Public interfaces.
- Tests.

#### References

Link to authoritative scientific and technical sources.

Use only sections relevant to the document.

---

## 6. Composition Rules

Documentation must read as a coherent technical explanation.

Do not transform source notes into disconnected lists.

### Prose First

Continuous prose should carry the reasoning.

Use paragraphs to explain:

- Why a decision exists.
- How one concept leads to another.
- Why a mathematical transformation is necessary.
- What a result means.
- What trade-off is accepted.
- What conclusion follows from the evidence.

Prefer the reasoning pattern:

**Claim → Explanation → Consequence**

Each important statement should contribute to the document's
technical argument.

### Structural Elements

Use each Markdown element for its appropriate purpose.

| Element | Primary Purpose |
| --- | --- |
| Prose | Reasoning, interpretation, transitions, trade-offs |
| Equations | Exact definitions, transformations, and constraints |
| Tables | Parameters, schemas, contracts, comparisons |
| Diagrams | Architecture, data flow, temporal relationships |
| Lists | Short collections of parallel information |
| Code blocks | Executable code, configuration, schemas, literal output |
| Admonitions | Important warnings and constraints |
| Collapsible sections | Optional derivations, examples, and background |
| Links | Shared definitions and authoritative references |

Avoid:

- Decorative diagrams.
- One-row tables without a reason.
- Excessively long lists.
- Code fences containing ordinary prose.
- Consecutive tables without explanatory context.
- Equations without interpretation.
- Diagrams that merely repeat a paragraph.

### Narrative Continuity

Introduce important structural elements through prose.

After a complex equation, table, or diagram, explain its
operational significance.

The document should remain understandable even if optional
visual elements are temporarily removed.

---

## 7. Technical Writing Style

Write precise, restrained technical English.

Requirements:

- Prefer meaningful paragraphs.
- Keep paragraphs focused but not artificially short.
- Use descriptive headings.
- Avoid academic filler.
- Avoid marketing language.
- Avoid unsupported claims.
- Distinguish requirements from recommendations.
- Distinguish assumptions from observations.
- Distinguish configurable parameters from invariants.
- Preserve uncertainty.
- Introduce abbreviations before using them.
- Use consistent terminology.
- Avoid repeating shared definitions.

Assume the reader understands the technical prerequisites
appropriate to the document's audience.

Do not teach standard concepts unnecessarily.

For scientific methodology documentation, assume familiarity
with programming, statistics, and machine learning unless
the task specifies otherwise.

Explain standard concepts only when they have a special
interpretation within the documented methodology.

---

## 8. Mathematical Writing

Mathematical documentation is governed by:

`references/mathematics.md`

### Mandatory Reference Loading

Whenever a documentation task involves:

- Mathematical formulas.
- Statistical methods.
- Financial calculations.
- Scientific methodologies.
- Algorithms and transformations.
- Mathematical optimization.
- Numerical procedures.
- Recursive state.
- Mathematical feature definitions.

The agent MUST read `references/mathematics.md` in full before
creating, rewriting, or reviewing mathematical content.

This reference is authoritative for mathematical writing.

### Scope

The mathematical reference governs:

- Mathematical formatting.
- Symbol definitions.
- Units and dimensions.
- Constants and parameters.
- Equation presentation.
- Mathematical transformations.
- Recursive state.
- Initialization.
- Decay and smoothing.
- Numerical guards.
- Temporal and causal semantics.
- Mathematical outputs.
- Mathematical consistency.

The reference does not govern:

- Feature naming.
- Namespaces.
- Architectural layers.
- Document placement.
- Fixed section ordering.
- Subsystem-specific naming conventions.

These concerns are handled separately by the relevant
project standards.

### Mathematical Formatting

Use the mathematical delimiters defined in
`references/mathematics.md`.

Specifically:

- Inline mathematics: `\(...\)`
- Display mathematics: `\[...\]`
- Never use dollar-sign mathematical delimiters.
- Do not use LaTeX environments.

Do not mix mathematical formatting conventions.

### Mathematical Quality

For every important equation:

1. Introduce the mathematical concept.
2. Explain why the equation is needed.
3. Define all relevant symbols.
4. State units and assumptions.
5. Present the mathematical definition.
6. Explain its interpretation.
7. Document relevant boundary conditions.

Do not introduce implicit state, hidden parameters,
undocumented smoothing, or unexplained numerical guards.

### Scientific Accuracy

Mathematical documentation must remain consistent with
the intended methodology and verified implementation.

Do not invent:

- Equations.
- Parameters.
- Defaults.
- Mathematical guarantees.
- Scientific conclusions.
- Experimental results.

If mathematical information is incomplete, preserve
the uncertainty and identify unresolved requirements.

### Renderer Compatibility

Before publishing mathematical documentation:

1. Inspect the existing Zensical configuration.
2. Verify mathematical rendering support.
3. Validate the documentation build.
4. Inspect the rendered equations when possible.
5. Resolve mathematical formatting errors.

Do not assume successful Markdown compilation guarantees
correct mathematical rendering.

### Relationship to Other Standards

The mathematical reference controls mathematical presentation
and mathematical specification completeness.

The documentation-authoring skill controls overall composition.

The documentation standards control organization, consistency,
validation, and publishing.

Avoid duplicating mathematical rules across these files.

When mathematical writing requirements change, update
`references/mathematics.md` as the authoritative source.

---

## 9. Causality and Temporal Semantics

Scientific and financial documentation must explicitly address
temporal correctness when relevant.

Distinguish:

- When an event occurred.
- When the event was observed.
- When information became available.
- When a calculation was performed.
- When an output could have been consumed.

For historical simulations and model validation, examine:

- Look-ahead bias.
- Information leakage.
- Temporal alignment.
- Training and validation boundaries.
- Feature warmup.
- Parameter estimation periods.
- State carried between intervals.
- Publication and processing order.

Do not describe a transformation as causal without verifying
its information dependencies.

When temporal behavior cannot be established, mark the relevant
assumption as unresolved.

---

## 10. Scientific Evidence

Separate methodology from empirical evidence.

### Methodology

Defines what a procedure does and how it should behave.

### Hypothesis

Describes an expected relationship that has not yet been established.

### Experiment

Defines a procedure intended to test a hypothesis.

### Result

Describes an observation obtained from an actual experiment.

### Conclusion

Explains what the available evidence supports.

Do not confuse these categories.

Never invent:

- Experimental results.
- Benchmark measurements.
- Statistical significance.
- Parameter defaults.
- Performance guarantees.
- Scientific references.
- Implementation details.

Do not present a plausible hypothesis as a verified result.

### Uncertainty

Preserve uncertainty when the source material is incomplete.

If a required technical decision is unresolved, follow the
selected missing-information policy.

Use `TBD` for unresolved definitions when appropriate.

Do not silently choose parameters or mathematical definitions
without supporting evidence.

---

## 11. Zensical Presentation Features

Use the project's existing Zensical configuration.

Do not introduce unsupported Markdown syntax.

### Headings

Use:

- One `#` heading for the document title.
- `##` for primary sections.
- `###` for subsections.

Avoid unnecessary heading depth.

### Filenames

Use descriptive lowercase filenames.

Prefer hyphen-separated names consistent with neighboring pages.

### Links

Use standard relative Markdown links for internal documentation.

Use descriptive link text.

Avoid unnecessary duplication of shared information.

### Admonitions

Use visible admonitions for important information such as:

- Safety requirements.
- Critical invariants.
- Temporal leakage.
- Unsupported behavior.
- Rejection conditions.
- Important implementation hazards.

Use collapsible admonitions for optional information such as:

- Detailed derivations.
- Background explanations.
- Extended examples.
- Alternative methodologies.
- Secondary implementation details.

The required Zensical extensions must be enabled before using
admonition or collapsible syntax.

Do not assume these features are enabled by default.

### Information Visibility

Keep the following visible:

- Main methodology.
- Important mathematical objectives.
- Validity constraints.
- Required assumptions.
- Temporal and causal restrictions.
- Rejection conditions.
- Material limitations.

Do not hide essential information inside collapsible sections.

### Mermaid

Use Mermaid when relationships are more understandable
visually than through prose.

Appropriate uses include:

- Component architecture.
- Processing stages.
- State transitions.
- Temporal relationships.
- Complex data dependencies.

Avoid decorative diagrams.

Verify that diagrams render correctly.

### Obsidian Compatibility

Published documentation must not depend on Obsidian-only features.

Avoid:

- Dataview queries.
- Obsidian Canvas references.
- Note transclusion.
- Obsidian-only block references.
- Plugin-specific syntax.

Internal research notes may use additional features when they
are not intended for Zensical publication.

---

## 12. Documentation Source Verification

Before writing, identify the available sources of truth.

Potential sources include:

- Existing implementation.
- Configuration schemas.
- Tests.
- Existing documentation.
- Scientific papers.
- Verified experimental results.
- Research specifications.
- User-provided notes.

For descriptions of implemented functionality, verify against
the actual implementation and relevant contracts.

For proposed methodology, preserve the proposed or experimental
status.

Do not turn design notes into implementation guarantees.

When source material is incomplete, use the configured
missing-information policy.

When source materials disagree, identify the conflict rather
than silently inventing a resolution.

---

## 13. Internal Consistency Review

Before finalizing documentation, check:

### Technical

- The described behavior agrees with the implementation.
- Important inputs and outputs are defined.
- Parameters agree with their documented constraints.
- Implementation references are correct.
- Data types and units are consistent.

### Mathematical

- The objective agrees with the optimization direction.
- Symbols are defined consistently.
- Recursive state is initialized.
- Temporal alignment is explicit.
- Numerical assumptions are documented.
- Relevant constraints are defined.

### Scientific

- Assumptions are distinguished from evidence.
- Validation avoids unavailable future information.
- Empirical claims are supported.
- Conclusions do not exceed the evidence.
- Unresolved questions remain visible.

### Structural

- The document has a clear purpose.
- Sections follow a coherent argument.
- Tables and diagrams serve identifiable purposes.
- Unnecessary repetition is removed.
- Cross-references are accurate.
- No required explanation is missing.

### Presentation

- Markdown follows project conventions.
- Mathematical rendering is supported.
- Diagrams render correctly.
- Admonitions use configured extensions.
- Navigation remains consistent.

Resolve inconsistencies only when the authoritative material
clearly determines the correction.

Otherwise, preserve the uncertainty.

---

## 14. Authoring Workflow

When creating or updating documentation:

### Step 1 — Determine Context

Identify:

- Document type.
- Intended audience.
- Documentation status.
- Required technical depth.
- Available source material.
- Relevant existing documentation.

### Step 2 — Select Style

Choose appropriate:

- Section structure.
- Prose density.
- Mathematical depth.
- Code examples.
- Tables.
- Diagrams.
- Optional expandable content.

Do not apply the same structure to every document.

### Step 3 — Gather Evidence

Inspect relevant:

- Implementation.
- Tests.
- Configuration.
- Existing documentation.
- Research specifications.
- External references when necessary.

### Step 4 — Compose

Write the document as a coherent technical explanation.

Preserve the selected structural and stylistic conventions.

### Step 5 — Review

Check:

- Technical correctness.
- Mathematical correctness.
- Internal consistency.
- Causality.
- Readability.
- References.
- Completeness.

### Step 6 — Integrate

Place documentation in the appropriate project location.

Update navigation and related documentation where necessary.

### Step 7 — Validate

Follow:

`.agents/standards/documentation-publishing.md`

Run the required Zensical validation and link checks.

Inspect rendered documentation where appropriate.

### Step 8 — Complete

For repository modification tasks, follow the established Git
and publishing requirements.

For draft-only or review-only requests, respect the requested
scope and do not perform unrelated repository modifications.

Report unresolved information or verification limitations.

---

## 15. Output Requirements

### Create Mode

Produce complete documentation in the selected structure.

Do not include editorial commentary inside the document.

Do not include the authoring parameters unless they are meaningful
documentation metadata.

### Rewrite Mode

Produce the complete revised document.

Preserve its authoritative technical content.

Do not add an unrelated explanation of the editing process
inside the document.

### Review Mode

Report findings according to severity and impact.

Identify:

- The affected section.
- The problem.
- Why it matters.
- The recommended correction.

Do not rewrite the document unless requested.

### General Requirements

The final documentation must remain understandable without
requiring access to the authoring skill.

The document should communicate its principal reasoning through
visible prose, even when optional tables, diagrams, or collapsible
sections are removed.

Documentation quality is determined by technical accuracy,
clarity, consistency, and usefulness—not by length or the number
of formatting elements.
