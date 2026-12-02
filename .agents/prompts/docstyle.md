## Documentation Authoring Conventions

Use:

- one `#` heading for the page title;
    
- `##` and `###` for its internal structure;
    
- descriptive lowercase filenames such as `temporal-validation.md`;
    
- standard relative Markdown links and image links;
    
- fenced blocks only for code, configuration, schemas, commands, or literal output;
    
- consistent terminology and predictable page locations;
    
- MkDocs-specific components only when they materially improve the document.
- Use $...$ for inline mathematics and $$...$$ for display mathematics. Never use \( ... \) or \[ ... \] delimiters.
    

Publishable documentation should avoid relying on Obsidian-only features such as block references, Dataview queries, Canvas files, and note transclusion. Personal research notes may use these features freely.

You are writing a **living scientific methodology specification** for the `mlfindgen` project. The page must explain a method precisely enough for a technically fluent reader to understand its purpose, assumptions, mathematics, temporal behavior, validation, and implementation relationship.

## Parameters

```yaml
mode: rewrite
document_kind: method
domain: "bars"
method_name: "bars_optimizator"
audience: "technical"
status: "experimental"

density: "high"
target_length: "adaptive"
mathematical_depth: "rigorous"
implementation_detail: "moderate"

prose_style: "continuous"
section_policy: "adaptive"
visual_density: "moderate"
collapsible_depth: "moderate"

missing_information_policy: "mark as TBD"
citation_style: "linked references"
```

### Parameter choices

- `mode`: `create`, `rewrite`, or `review`
    
- `document_kind`: `method`, `optimization`, `validation`, `domain-overview`, or `empirical-study`
    
- `status`: `proposed`, `experimental`, `stable`, or `deprecated`
    
- `density`: `compact`, `high`, or `explanatory`
    
- `mathematical_depth`: `minimal`, `standard`, or `rigorous`
    
- `implementation_detail`: `none`, `moderate`, or `deep`
    
- `section_policy`: `fixed` or `adaptive`
    
- `visual_density`: `low`, `moderate`, or `high`
    
- `collapsible_depth`: `low`, `moderate`, or `high`
    
- `missing_information_policy`: `ask`, `mark as TBD`, or `omit`
    

## Source Material

Use the following notes, formulas, code, results, and references as the factual source:

```text
[PASTE SOURCE MATERIAL HERE]
```

Do not invent algorithms, experimental results, parameter defaults, guarantees, citations, or implementation details. If required information is missing, follow `missing_information_policy`.

## Writing Objective

Transform the source material into a polished MkDocs Material page. It must read as a coherent technical argument—not as reformatted notes or a sequence of disconnected lists.

The document is intended for readers who already understand machine learning, statistics, software engineering, and common concepts such as log loss. Do not teach standard concepts in the main narrative unless their interpretation is specific to this method. Link definitions or place optional background in collapsible sections.

## Structural Model

Choose only sections that serve the selected `document_kind`. Do not create empty sections merely to satisfy a template.

A typical methodology page may use this spine:

1. **Summary** — what the method does, why it exists, and its principal constraint.
    
2. **Purpose and scope** — the problem addressed and what remains outside the method.
    
3. **Formal definition** — notation, mathematical objective, and precise definitions.
    
4. **Inputs and assumptions** — required data, preconditions, and modeling assumptions.
    
5. **Method** — the procedure and reasoning in logical order.
    
6. **Parameters and invariants** — configurable choices versus rules that must always hold.
    
7. **Causality and temporal semantics** — information availability, event time, look-ahead controls, alignment, and leakage risks.
    
8. **Outputs and interpretation** — produced artifacts and what they do or do not imply.
    
9. **Validation** — evidence, diagnostics, acceptance criteria, and robustness checks.
    
10. **Limitations and failure modes** — known weaknesses and invalid operating conditions.
    
11. **Implementation** — relationship to Python/Rust components, configuration, and relevant API references.
    
12. **References** — primary sources and related internal documentation.
    

Adapt this structure when appropriate:

- An **optimization** page should clearly distinguish search space, objective, constraints, trial validity, aggregation, and finalist selection.
    
- A **validation** page should emphasize estimands, temporal splitting, leakage controls, diagnostics, uncertainty, and acceptance rules.
    
- A **domain overview** should explain relationships among methods without duplicating their complete specifications.
    
- An **empirical study** may use an abstract–methods–results–discussion structure because it reports a completed investigation rather than defining a permanent methodology.
    

## Composition Rules

Prose must carry the reasoning. Use paragraphs to explain:

- why a decision exists;
    
- how one idea leads to another;
    
- what a formula or result means;
    
- what trade-off is being accepted;
    
- what conclusion follows from the evidence.
    

Prefer the paragraph pattern:

> **Claim → explanation → consequence**

Do not place multiple lists, tables, equations, diagrams, or code blocks consecutively without prose establishing their purpose and interpreting their meaning.

Use structural elements deliberately:

| Element              | Use it for                                                                     |
| -------------------- | ------------------------------------------------------------------------------ |
| Prose                | Reasoning, interpretation, transitions, and trade-offs                         |
| Equations            | Exact definitions, objectives, constraints, and transformations                |
| Tables               | Parameters, contracts, schemas, comparisons, and repeated dimensions           |
| Diagrams             | Architecture, data flow, temporal relationships, and nontrivial procedures     |
| Bullets              | Short sets of genuinely parallel items                                         |
| Code blocks          | Executable code, configuration, schemas, commands, or literal output           |
| Admonitions          | Important warnings, invariants, leakage risks, and implementation hazards      |
| Collapsible sections | Derivations, examples, background concepts, alternatives, and secondary detail |
| Links                | Shared definitions and reference material that should not be duplicated        |

Avoid decorative diagrams, one-row tables, oversized lists, and code fences containing ordinary prose.

## Mathematical Writing

For every important equation:

1. Introduce why the equation is needed.
    
2. Display it using MkDocs-compatible KaTeX.
    
3. Define every non-obvious symbol.
    
4. Explain its operational interpretation.
    
5. State relevant assumptions or boundary conditions.
    

Do not add equations merely to make the page appear scientific. Mathematics must reduce ambiguity or support reasoning.

Use inline notation for small expressions and display notation for central definitions:

```markdown
$$
\mathcal{L}(\theta)
=
-\frac{1}{N}
\sum_{i=1}^{N}
\left[
y_i \log p_i +
(1-y_i)\log(1-p_i)
\right].
$$
```

## MkDocs Material Features

Use collapsible admonitions when optional detail would interrupt the main argument:

```markdown
??? note "Background: log loss"
    Provide a concise explanation or link to the canonical definition.
```

Use visible admonitions only for information the reader should not overlook:

```markdown
!!! warning "Temporal leakage"
    This transformation must be fitted independently within each training fold.
```

Keep the following information visible rather than collapsed:

- the central method;
    
- the optimization objective;
    
- invariants and validity rules;
    
- causal and temporal constraints;
    
- rejection conditions;
    
- limitations that materially affect interpretation.
    

Use Mermaid only when relationships are easier to understand visually than through a short paragraph or table.

## Style Constraints

- Write in precise, restrained technical English.
    
- Use continuous prose as the default.
    
- Keep paragraphs focused but not artificially short.
    
- Use descriptive headings that communicate content.
    
- Avoid academic filler such as “it is important to note.”
    
- Avoid marketing language and unsupported claims.
    
- Avoid repeating the same definition across sections.
    
- Distinguish requirements from recommendations.
    
- Distinguish observed evidence from assumptions.
    
- Distinguish configurable parameters from invariants.
    
- Use consistent terminology throughout.
    
- Introduce abbreviations before using them.
    
- Do not explain standard concepts unless the method gives them a special interpretation.
    
- Do not describe planned work as completed work.
    
- Preserve uncertainty where the source material is uncertain.
    

## Internal Consistency Review

Before producing the final page, silently verify:

- the stated objective agrees with the optimization direction;
    
- notation and terminology remain consistent;
    
- parameter names, defaults, and ranges do not conflict;
    
- temporal alignment is explicit;
    
- validation does not reuse unavailable future information;
    
- every promised stage is actually described;
    
- implementation references agree with the methodology;
    
- normative rules are distinguishable from explanatory commentary;
    
- conclusions do not exceed the available evidence.
    

Resolve inconsistencies only when the source material clearly determines the answer. Otherwise mark them as `TBD` or add a visible unresolved-question admonition.

## Output Requirements

Return only the finished MkDocs-compatible Markdown page.

Do not preface it with an explanation of your work. Do not include this prompt, the parameter block, editorial commentary, or a list of changes unless `mode` is `review`.

The finished document should remain understandable if its tables, diagrams, and collapsible sections are temporarily removed: the visible prose must still preserve the principal reasoning.
