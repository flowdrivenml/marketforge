# Documentation Authoring

## 1. Purpose

Produce accurate, coherent, technically rigorous documentation adapted to its purpose, audience, and subject.

This reference governs writing, composition, document structure, and presentation. Mathematical specifications are governed by `mathematics.md`; website maintenance and publication are separate concerns.

## 2. Authoring Modes

| Mode | Responsibility |
|---|---|
| `create` | Produce complete documentation from authoritative source material |
| `rewrite` | Improve structure, clarity, and presentation without changing technical meaning |
| `review` | Identify inaccuracies, inconsistencies, omissions, and presentation problems without modifying the document |

Preserve the requested mode and scope.

## 3. Authoring Parameters

Parameters are optional. Infer sensible defaults from the task and existing conventions unless explicitly supplied.

~~~yaml
mode: create
document_kind: method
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
~~~

| Parameter | Supported Values |
|---|---|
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

Parameters control presentation, not factual content or task authorization.

A fixed section policy requires an explicitly supplied structure.

## 4. Document Types

Adapt the structure and technical depth to the document's purpose.

| Type | Primary Content | Preferred Presentation |
|---|---|---|
| Workflow | Prerequisites, configuration, execution, results, troubleshooting | Procedural |
| Concept | Definitions, motivation, semantics, relationships, invariants | Explanatory prose |
| Reference | Interfaces, parameters, types, defaults, constraints, errors | Precise definitions and tables |
| Architecture | Responsibilities, ownership, dependencies, dataflow, lifecycle, concurrency, decisions | Dense technical prose and diagrams |
| Method | Formal definitions, assumptions, transformations, state, parameters, interpretation | Rigorous mathematics and continuous reasoning |
| Optimization | Decision variables, objectives, constraints, feasibility, search procedure, selection | Mathematical and methodological |
| Validation | Evaluation design, temporal splitting, leakage controls, metrics, uncertainty, acceptance | Structured scientific explanation |
| Domain overview | Relationships between concepts and methodologies | Coherent conceptual narrative |
| Empirical study | Research question, data, methodology, experiments, results, discussion, limitations | Scientific exposition |

Do not impose identical section structures on different document types.

## 5. Composition

Continuous prose should carry the technical reasoning. Structural elements should support it rather than replace it.

Prefer the reasoning pattern:

**Claim → Explanation → Consequence**

Explain why a method or decision exists, how it operates, what assumptions it requires, and what follows from it.

- Use focused paragraphs with meaningful transitions.
- Prefer high information density without sacrificing clarity.
- Avoid converting technical explanations into disconnected lists.
- Avoid academic filler, promotional language, and unnecessary introductions.
- Assume the technical prerequisites appropriate to the intended audience.
- Explain standard concepts only when necessary for the document's specific interpretation.
- Distinguish requirements, recommendations, assumptions, observations, and guarantees.
- Preserve uncertainty and important trade-offs.

## 6. Presentation Elements

| Element | Responsibility |
|---|---|
| Prose | Reasoning, interpretation, relationships, trade-offs |
| Equations | Exact mathematical definitions and transformations |
| Tables | Parameters, schemas, contracts, comparisons |
| Diagrams | Architecture, dataflow, dependencies, state transitions |
| Lists | Short collections of parallel information |
| Code blocks | Code, commands, configurations, schemas, literal output |
| Admonitions | Important warnings, constraints, and invariants |
| Collapsible sections | Optional derivations, background, extended examples |
| Links | Authoritative definitions and supporting references |

Introduce complex equations, tables, and diagrams through prose. Explain their significance afterward where necessary.

Avoid decorative diagrams, excessive lists, unnecessary tables, unexplained equations, and code fences containing ordinary prose.

Keep essential assumptions, objectives, constraints, validity conditions, and limitations visible.

For technical diagram creation, rewriting, and review, follow
`diagrams.md` when explicitly assigned or selected by the parent skill.

Diagrams should communicate relationships that are more effectively
understood visually than through prose. Do not introduce diagrams
merely to increase visual density.

Use collapsible sections only for supplementary information and where supported by the target renderer.

## 7. Technical Writing

- Write precise, restrained technical English.
- Use one descriptive document title and a logical heading hierarchy.
- Preserve established terminology and define unfamiliar abbreviations.
- Use inline code for identifiers, paths, commands, and configuration parameters.
- Use fenced code blocks with appropriate language identifiers.
- Prefer existing authoritative definitions over duplication.
- Use descriptive links and consistent filenames.
- Distinguish implemented functionality from proposed or experimental designs.
- Document observable behavior rather than vague capabilities.
- Do not invent interfaces, configuration keys, defaults, guarantees, or implementation details.

For public documentation, use presentation features supported by the existing renderer.

## 8. Scientific & Methodological Documentation

A scientific methodology should establish, where applicable:

- Purpose, scope, motivation, and assumptions.
- Formal definitions and mathematical objectives.
- Required inputs and information dependencies.
- Transformations and algorithmic procedure.
- Parameters, constants, constraints, and invariants.
- State, initialization, warmup, and update behavior.
- Temporal alignment, causality, and information availability.
- Outputs and their interpretation.
- Validation methodology and acceptance criteria.
- Limitations and failure conditions.
- Relationship to implementation and authoritative references.

Use an adaptive structure. Do not create empty sections merely to satisfy a template.

Follow `mathematics.md` when assigned or selected by the parent skill.

## 9. Scientific Evidence

Distinguish:

| Category | Meaning |
|---|---|
| Methodology | Defines a procedure and its intended behavior |
| Hypothesis | An expected relationship requiring investigation |
| Experiment | A procedure designed to evaluate a hypothesis |
| Result | An observation obtained from an actual experiment |
| Conclusion | An interpretation supported by available evidence |

Never present hypotheses as established findings or proposed experiments as completed research.

Do not fabricate measurements, statistical significance, references, parameter defaults, or performance guarantees.

Distinguish optimization objectives from evaluation metrics, mathematical properties from empirical observations, and financial interpretation from demonstrated predictive usefulness.

For time-dependent research, address information availability, temporal alignment, training and validation boundaries, leakage, look-ahead bias, and state initialization where relevant.

## 10. Examples & References

- Use valid commands, supported interfaces, and reproducible configurations.
- State necessary prerequisites and assumptions.
- Distinguish illustrative output from observed output.
- Prefer authoritative scientific and technical references.
- Distinguish external specifications from verified project behavior.
- Preserve existing links and references when rewriting.
- Never expose credentials or sensitive information.

## 11. Source Verification & Uncertainty

Use authoritative sources appropriate to the requested document:

- Existing implementations, interfaces, schemas, configurations, and tests.
- Explicitly assigned architecture and research materials.
- User-provided technical information.
- Verified experimental results and relevant scientific references.

Verify descriptions of implemented functionality against the actual implementation.

Preserve the status of proposed and experimental methodologies.

When information is missing or contradictory, identify the unresolved issue and follow the selected missing-information policy. Never silently invent a resolution or omit information essential to correctness.

Do not independently expand the set of assigned internal architectural references.

## 12. Final Review

Evaluate the document for:

- Technical accuracy and preservation of meaning.
- Mathematical and scientific consistency.
- Appropriate technical depth and narrative continuity.
- Explicit assumptions, constraints, and limitations.
- Consistent terminology and valid references.
- Appropriate use of presentation elements.
- Absence of unsupported claims and unnecessary repetition.

For create and rewrite modes, produce the complete document without embedding editorial commentary or authoring instructions.

For review mode, identify the affected section, problem, severity, technical consequence, and recommended correction. Do not rewrite unless requested.

Report unresolved information and verification limitations separately.

## Core Principle

Documentation must communicate coherent technical reasoning, preserve precise meaning, and remain understandable without access to the authoring instructions. Quality is determined by accuracy, clarity, information density, and usefulness—not document length or formatting complexity.
