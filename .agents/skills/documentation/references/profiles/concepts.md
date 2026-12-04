# Concepts — Documentation Profile

## Purpose

Explain the underlying concepts, semantics, relationships, and guarantees
that readers need to understand MarketForge.

Conceptual documentation establishes what something means, why it exists,
and how it relates to the wider system, independently of specific
execution procedures.

## Default Authoring Parameters

~~~yaml
document_kind: concept
audience: technical

density: compact
mathematical_depth: standard
implementation_detail: moderate

prose_style: continuous
section_policy: adaptive

visual_density: moderate
collapsible_depth: low

missing_information_policy: mark as TBD
citation_style: linked references
~~~

Explicit user parameters override these defaults.

Infer the operation mode and documentation status from the task.

## Document Categories

| Category | Purpose |
|---|---|
| Domain concepts | Explain financial and market microstructure concepts |
| Data semantics | Define observations, identities, quantities, timestamps, and ordering |
| Processing concepts | Explain normalization, reconstruction, conversion, and transformation |
| System concepts | Explain components, contracts, pipelines, ownership, and execution |
| Research concepts | Explain methodological foundations and analytical relationships |
| Guarantees | Explain validity, integrity, consistency, reproducibility, and compatibility |

## Recommended Structure

1. Definition and motivation.
2. Principal characteristics.
3. Semantics and relationships.
4. Illustrative examples.
5. Guarantees and limitations.
6. Related concepts and references.

Adapt the structure to the subject.

For simpler concepts, a few coherent paragraphs and one example may be sufficient.

## Composition

- Begin with a precise definition of the concept.
- Explain why the concept matters within MarketForge.
- Establish relationships with existing concepts.
- Use continuous prose to communicate technical reasoning.
- Distinguish closely related concepts that may otherwise be confused.
- Explain observable behavior, invariants, and interpretation.
- Introduce formal definitions when they improve precision.
- Use small worked examples to demonstrate important relationships.
- Include implementation details only when necessary to explain semantics.
- Reference authoritative definitions rather than duplicating them.

Prefer the reasoning sequence:

**Definition → Motivation → Behavior → Implications**

Conceptual documentation should establish understanding rather than
provide exhaustive execution instructions.

## Semantic Precision

Where applicable, distinguish:

- Logical identity from physical representation.
- Source-native values from canonical values.
- Events from observations and stored records.
- Requested intervals from observed coverage.
- Event time from information availability and processing time.
- State from individual state transitions.
- Configuration from effective runtime behavior.
- Computation from verification and publication.
- Mathematical guarantees from empirical observations.
- Financial interpretation from demonstrated predictive usefulness.

Define these distinctions according to their actual contracts.

Do not imply equivalence between concepts merely because they share
similar terminology or representations.

## Mathematical Presentation

Use mathematics when it expresses a concept more precisely than prose.

For example, a half-open observation interval can be defined as:

\[
\mathcal{E}_{[a,b)} = \{e_i \mid a \leq t_i < b\}
\]

Here, \(e_i\) denotes an observation with timestamp \(t_i\).
The interval includes observations at its lower boundary and excludes
observations at its upper boundary.

Follow the assigned mathematical reference for notation, symbols,
units, and temporal semantics.

Avoid unnecessary derivations and formalism when a straightforward
technical explanation is sufficient.

Detailed algorithms and reproducible mathematical methods belong
in scientific methodology documentation.

## Presentation

| Element | Usage |
|---|---|
| Prose | Definitions, reasoning, interpretation, relationships |
| Equations | Precise semantic and mathematical definitions |
| Tables | Related concepts, distinctions, guarantees, worked examples |
| Mermaid | Conceptual relationships, dataflow, and state transitions |
| Code blocks | Small illustrative representations or examples |
| Admonitions | Critical distinctions, invariants, and limitations |
| Collapsible sections | Supplementary background or extended explanations |

Use visual elements only when they materially improve understanding.

Keep essential definitions and guarantees visible.

## Examples

Prefer small, controlled examples that isolate the concept.

Suitable examples include:

- A short sequence of order-book updates.
- An observation arriving outside its expected temporal order.
- A currency conversion involving two reference instruments.
- A distinction between logical stream identity and physical storage.
- A component receiving invalid or unavailable input.

Examples must establish the relevant behavior without introducing
unnecessary configuration or implementation detail.

Clearly distinguish illustrative examples from observed empirical results.

## Guarantees & Limitations

Explain:

- What the concept establishes.
- Under which assumptions it remains valid.
- Which guarantees are unconditional or conditional.
- What the concept does not establish.
- Relevant edge cases and failure conditions.

For example, successful reconstruction from a new order-book snapshot
does not establish recovery of observations missing before that snapshot.

Avoid presenting conceptual guarantees that exceed the relevant
mathematical or implementation contracts.

## Relationships to Other Documentation

Concepts establish shared meaning.

- Workflows explain how to perform operations.
- References define exact interfaces and configuration contracts.
- Development documentation explains implementation architecture.
- Scientific methods establish reproducible mathematical procedures.
- Examples demonstrate concrete applications.

Link to these categories rather than incorporating their complete content.

## Anti-Patterns

Avoid:

- Turning conceptual explanations into command tutorials.
- Defining the same concept independently across multiple pages.
- Excessive mathematical notation without additional precision.
- Long disconnected lists replacing technical reasoning.
- Introducing implementation details that obscure stable semantics.
- Presenting hypothetical behavior as an established guarantee.
- Using inconsistent terminology for equivalent concepts.
- Creating artificial distinctions without technical significance.
- Hiding essential definitions or limitations inside collapsible sections.

## Core Principle

A conceptual document should give the reader a precise mental model
of the subject, its relationships, its meaning, and the boundaries
within which its guarantees remain valid.
