# Technical Diagram Authoring

## 1. Purpose

Create compact, accurate, and readable technical diagrams that support
MarketForge documentation.

Diagrams communicate architecture, responsibilities, dependencies,
dataflow, execution, interactions, and state transitions.

This reference governs documentation diagrams only.

Scientific plots, interactive visualizations, application-level graph
generation, and visualization infrastructure are outside its scope.

## 2. Default Authoring Parameters

~~~yaml
mode: create
diagram_kind: auto
audience: technical

abstraction_level: component
density: compact
direction: auto

grouping: auto
edge_semantics: auto
label_detail: moderate
color_policy: semantic

renderer: mermaid
~~~

Explicit user parameters override these defaults.

| Parameter | Supported Values |
|---|---|
| `mode` | `create`, `rewrite`, `review` |
| `diagram_kind` | `auto`, `architecture`, `dataflow`, `flowchart`, `sequence`, `lifecycle`, `dependency`, `execution-topology`, `hierarchy`, `entity-relationship`, `timeline` |
| `audience` | `user`, `technical`, `developer` |
| `abstraction_level` | `system`, `subsystem`, `component`, `implementation` |
| `density` | `minimal`, `compact`, `detailed` |
| `direction` | `auto`, `left-to-right`, `top-to-bottom` |
| `grouping` | `auto`, `responsibility`, `ownership`, `execution`, `hierarchy`, `none` |
| `edge_semantics` | `auto`, `dataflow`, `dependency`, `control`, `interaction`, `transition` |
| `label_detail` | `minimal`, `moderate`, `explicit` |
| `color_policy` | `monochrome`, `semantic`, `category` |
| `renderer` | `mermaid`, `ascii` |

Parameters control presentation, not technical meaning.

Infer unspecified parameters from the document's purpose.

## 3. Diagram Selection

Select the diagram according to the question it must answer.

| Diagram | Central Question | Preferred Mermaid Notation |
|---|---|---|
| Architecture | What components exist and how do they interact? | Flowchart |
| Dataflow | Where does information originate and how is it transformed? | Flowchart |
| Flowchart | What procedure or decision sequence occurs? | Flowchart |
| Sequence | Which participants interact and in what order? | Sequence diagram |
| Lifecycle | Which states and transitions are possible? | State diagram |
| Dependency | Which elements require other elements? | Flowchart |
| Execution topology | Where does computation execute and ownership transfer? | Flowchart with subgraphs |
| Hierarchy | How are concepts classified or contained? | Flowchart |
| Entity relationship | How are persistent entities related? | ER diagram |
| Timeline | When do events occur or become available? | Sequence diagram or timeline |

Choose the simplest supported notation that accurately communicates
the intended relationships.

Verify renderer compatibility before using specialized syntax.

## 4. Composition

Every diagram must have a clear communication objective.

Before constructing a diagram, establish:

- The question it answers.
- Intended audience.
- Required abstraction level.
- Relevant entities.
- Relationships between entities.
- Boundaries and grouping.
- Information that can safely be omitted.

Prefer one principal perspective per diagram.

Do not combine architecture, execution topology, lifecycle, database
relationships, and detailed implementation into one diagram unless
their combination is essential.

A diagram should support the surrounding technical explanation rather
than repeat it mechanically.

## 5. Abstraction

| Level | Content |
|---|---|
| System | Major platforms and external dependencies |
| Subsystem | Architectural responsibilities and interactions |
| Component | Interfaces, ownership, and processing relationships |
| Implementation | Relevant types, mechanisms, and execution details |

Maintain a consistent abstraction level within a diagram.

Do not place individual functions alongside entire subsystems
without a meaningful structural reason.

Use separate overview and detailed diagrams when one diagram cannot
communicate both perspectives clearly.

Do not include every implementation detail merely because it exists.

## 6. Nodes & Labels

- Use concise, descriptive node labels.
- Preserve established project terminology.
- Give nodes meaningful and stable identifiers.
- Represent entities consistently.
- Avoid unnecessary abbreviations.
- Avoid placing complete paragraphs inside nodes.
- Include implementation identifiers only when they improve understanding.
- Move substantial explanations into the surrounding prose.

Node shape should communicate a meaningful distinction where applicable.

For example, decisions, operations, external systems, persistent
storage, and lifecycle states may require different representations.

Do not introduce arbitrary visual distinctions without semantic value.

## 7. Edges & Relationship Semantics

Every edge must represent an identifiable relationship.

Distinguish:

| Relationship | Meaning |
|---|---|
| Dataflow | Information moves between entities |
| Dependency | One entity requires another |
| Control | An entity initiates or controls an operation |
| Interaction | Participants exchange messages |
| Transition | A state changes under a defined condition |
| Ownership | An entity owns a resource or state |
| Containment | An entity belongs within another boundary |

Preserve correct relationship direction.

Label edges when their meaning is not obvious.

Do not use the same arrow style for unrelated semantics when doing
so creates ambiguity.

If several relationship types are necessary, distinguish them through
labels, line styles, grouping, or a concise legend.

Never rely exclusively on color to communicate meaning.

## 8. Layout & Grouping

Prefer layouts matching the natural structure of the subject.

| Layout | Suitable Application |
|---|---|
| Left-to-right | Data pipelines and sequential processing |
| Top-to-bottom | Hierarchies, layered architecture, decisions |
| Participant columns | Temporal interactions |
| Grouped subgraphs | Ownership, subsystem, or execution boundaries |

These are preferences rather than fixed requirements.

- Minimize unnecessary edge crossings.
- Group related entities.
- Keep related operations visually close.
- Avoid excessive nesting.
- Prefer readable node spacing.
- Keep diagrams suitable for the available documentation width.
- Split diagrams when complexity materially reduces readability.

Do not use invisible edges or elaborate layout workarounds unless
necessary to achieve a meaningful result.

## 9. Architecture & Dependency Diagrams

Architecture diagrams establish responsibilities and boundaries.

Represent:

- Principal subsystems or components.
- External dependencies.
- Supported interaction mechanisms.
- Logical ownership.
- Relevant interfaces.

Dependency diagrams establish prerequisites and dependency direction.

Do not confuse dataflow with dependency direction.

Illustrative architecture:

~~~mermaid
flowchart LR
    Transport["Transport"]
    Parser["Exchange parser"]
    Book["Order book"]
    Features["Feature computation"]

    Transport -->|Message payload| Parser
    Parser -->|Validated event| Book
    Book -->|Book state| Features
~~~

This illustrates a logical processing relationship. It does not
establish an actual implementation or thread topology.

## 10. Execution Topology

Execution diagrams describe where computation occurs.

Represent applicable:

- Processes and threads.
- Execution ownership.
- Asynchronous I/O boundaries.
- Synchronous computation.
- Direct calls.
- Queues and communication boundaries.
- Explicit ownership transfer.

Illustrative topology:

~~~mermaid
flowchart LR
    subgraph Worker["Market-data thread"]
        Transport --> Parser --> Book --> Features
    end

    subgraph Inference["Inference thread"]
        Model["Model inference"]
    end

    Features -->|Bounded queue| Model
~~~

Do not represent every logical component as an independent thread.

Distinguish component composition from physical execution.

Only depict communication boundaries supported by the actual
implementation or explicitly identified proposal.

## 11. Sequence & Lifecycle Diagrams

Use sequence diagrams for interactions ordered through time.

~~~mermaid
sequenceDiagram
    participant C as Client
    participant M as Manager
    participant E as Exchange

    C->>M: Subscribe
    M->>E: Subscription request
    E-->>M: Acknowledgment
    M-->>C: Subscription confirmed
~~~

Distinguish requests, acknowledgments, responses, asynchronous events,
timeouts, and failure handling where relevant.

Do not imply synchronous execution merely because arrows appear
sequentially.

Use state diagrams for lifecycle and validity transitions.

~~~mermaid
stateDiagram-v2
    [*] --> Initializing
    Initializing --> WarmingUp
    WarmingUp --> Ready
    Ready --> Invalid: Integrity failure
    Invalid --> Recovering
    Recovering --> WarmingUp
    Ready --> Stopped: Shutdown
    Stopped --> [*]
~~~

State transitions must correspond to defined conditions.

Do not invent lifecycle states or omit material invalidation and
recovery conditions.

The examples are illustrative, not authoritative component contracts.

## 12. Hierarchies & Entity Relationships

Use hierarchy diagrams to communicate classification, containment,
specialization, or composition.

Distinguish these relationships instead of treating them as equivalent.

For entity-relationship diagrams, establish:

- Entity identity.
- Relevant relationships.
- Cardinality.
- Optionality.
- Ownership where applicable.

Verify relationships against actual schemas and contracts.

Do not infer database relationships solely from similar field names.

## 13. Temporal Diagrams

Use temporal diagrams when information availability, ordering, or
causality is central to the explanation.

Distinguish:

- Event occurrence.
- Observation or reception.
- Information availability.
- Computation.
- Output availability.

Clearly identify temporal direction and meaningful boundaries.

Do not imply proportional elapsed time when diagram spacing is
illustrative.

Do not imply a globally synchronized event order without supporting
guarantees.

## 14. Visual Styling

Preserve the existing documentation theme.

- Prefer native renderer styling.
- Use restrained and meaningful color assignments.
- Maintain readable contrast in light and dark themes.
- Avoid decorative gradients, excessive borders, and arbitrary colors.
- Keep styling consistent across related diagrams.
- Use semantic highlighting only when it improves understanding.
- Avoid custom styling that depends on a particular theme.

Color may distinguish responsibilities, ownership, states, or
important execution boundaries.

Do not assign colors merely to make diagrams appear more elaborate.

Use local diagram configuration where necessary. Do not modify
site-wide styling without authorization.

## 15. Technical Accuracy

Verify diagrams against their authoritative source material.

Check:

- Component existence and responsibility.
- Relationship direction.
- Dependency and ownership boundaries.
- Execution and communication mechanisms.
- State transitions.
- Temporal ordering.
- Interface semantics.

Distinguish implemented architecture from proposed designs.

Do not invent components, interfaces, dependencies, execution
mechanisms, or architectural guarantees.

When information is unresolved, mark the relevant relationship
as proposed or unresolved rather than inventing a resolution.

## 16. Rendering & Review

For public Zensical documentation, verify relevant diagrams using
the existing documentation renderer.

Inspect applicable:

- Rendering success.
- Label readability.
- Node spacing.
- Edge crossings.
- Diagram width.
- Light and dark theme compatibility.
- Consistency with surrounding explanations.

A syntactically valid Mermaid diagram does not independently
establish technical correctness or visual readability.

For rewrite mode, preserve technical meaning.

For review mode, identify structural, semantic, and presentation
problems without modifying the diagram unless requested.

Do not claim rendering verification unless performed.

## Core Principle

A technical diagram should communicate one coherent perspective
with the minimum visual complexity necessary to preserve its
meaning, relationships, and important guarantees.
