# MarketForge Workspace — TUI integration

The Python Textual application `mf tui` implements Lab project and history
views, Workshop evidence, exported plans and recorded builds. Releases
live under Instances and operate on explicit local fixtures. The
[Run sources menu](../../../docs/content/workflows/forge-tui.md#find-the-source-of-a-run)
navigates to producer-owned records. The remaining descriptions of remote
monitoring and deployment are design targets. See the [current TUI architecture](../../../docs/content/development/forge-tui.md) and [Lab implementation plan](../lab/IMPLEMENTATION.md).

## 1. Scope

Keep Overview, Workflows, Data, Markets, Catalogue, Runs and Configs intact. Introduce each new area when its first workflow works end to end. Preserve the command palette, keyboard navigation, contextual actions, inspectors and per-view selections.

| Proposed area | Responsibilities |
|---|---|
| Lab | Manage projects and notebooks, inspect persistent studies, compare registered results |
| Workshop | Inspect components, versions, contracts, validation evidence and benchmarks |
| Instances | Review Live and collector compositions, feeds, topology, bootstrap requirements, model dependencies and builds |
| Deployment | Inspect target compatibility, preview releases, deploy, check service health and roll back |

Keep scientific work in JupyterLab and reuse the existing Neovim integration for supported configuration edits. Compiled instances must run independently of the TUI.

## 2. First workflow

1. Open **Lab → Projects**. Discover local projects by stable UUID. Preserve unmanaged notebooks and report invalid or duplicate descriptors without modifying them.
2. Create a project or select an existing one. Scope **Notebooks**, **Studies** and **Results** to that project as each capability becomes available.
3. In **Data**, mark rows with Space and choose **F2 → Use in Research**. Reuse the selection behavior of **Add to Recipe**.
4. Choose the project and a [notebook template](TEMPLATES.md). Preview the destination and inputs. Create a new notebook only after confirmation. Never overwrite an existing notebook.
5. Offer **Open in JupyterLab** separately. Leave cell execution, Optuna objectives and explicit result registration under notebook control.

Local project management must work without PostgreSQL. Opening a notebook must leave the terminal responsive and release any workspace write lock after creation. If launch fails, preserve the notebook and offer a retry.

## 3. Dataset identity

Pass references through `forge.datasets.MarketData`. Preserve registry environment and identity, instrument, stream and requested interval where applicable.

| Selection | Required handling |
|---|---|
| Normalized | Preserve publication ID and selected member scope. A publication may contain multiple instruments. |
| Merged | Preserve publication ID and any narrower selection. |
| Converted | Preserve the complete indexed output reference. |
| Raw | Offer only when a compatible reader can reproduce the selected archive scope. |

Reject environment mismatches, unavailable inputs and unsupported filters explicitly. Never silently broaden the selection or substitute newer data.

## 4. Implementation sequence

| Stage | Deliverable |
|---|---|
| T01 | Isolate navigation and view registration in `forge/tui/` while preserving existing behavior. |
| T02 | Add local Projects and Notebooks using Lab R01. |
| T03 | Add the reviewed Data handoff using R02 and existing dataset APIs. |
| T04 | Add registered Results with R03, persistent Optuna study inspection with R04 and comparison with R05. |
| T05 | Expose Workshop inventory, validation and benchmark evidence. |
| T06 | Inspect resolved instances and build artifacts. Surface compatibility failures before compilation. |
| T07 | Preview the exact target and release. Keep deployment and rollback explicit and retain operation evidence. |

Keep `app.py` focused on the shell. Add domain modules as needed. Share typed services with the CLI. Widgets must never invoke CLI parsers or construct shell commands for execution. Reuse bounded queries, stale-response rejection and the existing operation controller.

## 5. Acceptance

Test existing navigation at 80×24 and wide layouts. Cover offline discovery, missing optional dependencies, template collisions, launch failure and registry switches. Verify that selecting one instrument from a multi-instrument publication loads only that instrument. Browsing must never execute notebooks, register results, start builds or contact deployment targets.


## 6. Interactive Workspace Principles

The TUI should support complete operational workflows through interactive navigation, selection, configuration, inspection and execution.

Preserve equivalent CLI and Python API functionality.

Support:

- Searchable inventories.
- Structured filtering and sorting.
- Multi-selection and selection baskets.
- Context-sensitive action menus.
- Keyboard and mouse interaction.
- Command palette discovery.
- Interactive configuration forms.
- Configuration previews and validation.
- Side-by-side comparisons.
- Contextual documentation and field descriptions.
- Copyable identifiers, paths and equivalent CLI commands.
- Navigation between related resources.
- Preservation of navigation history, filters, selections and scroll positions.

Extend existing interaction conventions.

| Interaction | Responsibility |
|---|---|
| Enter | Open resource details |
| F2 | Contextual actions |
| F3 | Detailed evidence |
| Space | Selection |
| Escape | Return to previous context |
| Ctrl+P | Command palette |
| Ctrl+O | Active operation |
| Ctrl+R | Refresh |
| Ctrl+N | Toggle navigation |
| Ctrl+E | Environment selection |

Provide meaningful empty, loading, unavailable, stale, partial and error states.

Avoid blocking the interface during expensive operations.

## 7. Interactive Resource Inspection

Provide consistent inspection capabilities across supported resource types.

Applicable inspection sections include:

- Summary.
- Identity and version.
- Configuration.
- Dependencies.
- Compatibility.
- Input and output contracts.
- Associated datasets.
- Validation results.
- Execution history.
- Performance measurements.
- Generated artifacts.
- Provenance.
- Diagnostics.
- Raw evidence.

Display only applicable sections.

Support navigation between related resources without requiring manual identifier copying or repeated searches.

Examples:

- Dataset → Producing run → Configuration → Source datasets.
- Research result → Study → Trial → Parameters → Artifacts.
- Component → Implementations → Benchmarks → Compatible instances.
- Instance → Build → Release → Deployment → Service status.
- Collector → Recording coverage → Segments → Bootstrap consumers.

## 8. Runs and Execution History

Extend the existing Runs area into a unified execution inspection facility.

Preserve existing Retained, Indexed and Owned views and their respective semantics.

| View | Responsibility |
|---|---|
| Owned | Operations managed by the current Forge session |
| Retained | Locally retained execution evidence |
| Indexed | Registry-backed execution records |
| Remote | Explicitly discovered remote execution and deployment records |

Support applicable operation categories:

- Historical acquisition.
- Normalization.
- Merge.
- Conversion.
- Pipeline execution.
- Dataset verification.
- Research experiments.
- Backtests.
- Optimization studies.
- Model training.
- Component validation.
- Benchmarks.
- Instance compilation.
- Collector execution.
- Bootstrap initialization.
- Live execution.
- Deployment and rollback.

Introduce categories incrementally as authoritative execution evidence becomes available.

Research registration remains explicit. Ordinary notebook activity must not automatically generate managed execution records.

Preserve distinct identities for operations, runs, attempts, studies, trials, builds, releases and service instances.

Correlate related identities through explicit provenance.

Avoid duplicate execution records when owned, retained and indexed evidence describes the same execution.

### 8.1 Run Inventory

Support filtering by applicable attributes:

- Run identity.
- Operation category.
- Project.
- Instance.
- Component.
- Configuration.
- Dataset.
- Environment.
- Execution target.
- Recorded state.
- Start and completion interval.
- Duration.
- Build or release identity.
- Tags.
- Failure category.

Support chronological and hierarchical inspection.

Expose parent-child relationships for:

- Pipelines and stages.
- Studies and trials.
- Benchmarks and workloads.
- Instance builds and compilation stages.
- Deployments and activation stages.

### 8.2 Run Inspector

Provide applicable sections:

| Section | Contents |
|---|---|
| Overview | Identity, status, duration, target and execution summary |
| Timeline | Ordered phases, transitions and attempts |
| Configuration | Submitted and effective configuration snapshots |
| Inputs | Dataset identities, component versions and dependencies |
| Progress | Available stage and workload measurements |
| Resources | CPU, memory, storage and applicable hardware measurements |
| Logs | Searchable retained and active logs |
| Diagnostics | Errors, warnings, blockers and recovery information |
| Outputs | Produced datasets, models, builds and artifacts |
| Provenance | Source revision, environment and execution identity |
| Related runs | Parent, child, previous and subsequent attempts |
| Actions | Applicable inspection, recovery and execution operations |

Preserve original execution evidence independently of subsequent configuration changes.

### 8.3 Execution State

Distinguish:

- Recorded execution state.
- Observed process liveness.
- Operation ownership.
- Evidence freshness.
- Result registration state.
- Output commitment state.
- Service readiness.

A retained running record does not establish current process liveness.

A successful process exit does not independently establish valid output commitment, registration or service readiness.

Represent unknown and unavailable states explicitly.

Preserve domain-specific lifecycle semantics.

### 8.4 Interactive Actions

Expose applicable actions through the existing contextual action system.

- Inspect.
- Open report.
- Open logs.
- Follow logs.
- Inspect errors.
- Open configuration.
- Inspect inputs.
- Inspect outputs.
- Open artifacts.
- Copy diagnostic information.
- Copy equivalent CLI command.
- Compare runs.
- Create a new request from retained configuration.
- Retry.
- Resume.
- Recover registration.
- Request cancellation.
- Stop.
- Roll back.

Expose execution-changing actions only when supported by the owning service.

Distinguish:

| Action | Semantics |
|---|---|
| Retry | Create a new attempt |
| Resume | Continue from supported retained execution state |
| Rerun | Start a new execution using explicitly selected inputs |
| Recover registration | Register an already produced compatible output |
| Rollback | Restore an explicitly selected previous deployment |

Never silently substitute current configurations for unavailable historical configurations.

## 9. Interactive Monitoring

[Runs observation](../../../forge/tui/observation.py) uses the same
[bounded local reader](../../../forge/orchestration/observation.py) as
`mf runs observe FILE`. It reads only an explicitly selected report.
A manual refresh or optional two-second timer projects producer values
and signed age at read time. Pause, path changes and navigation invalidate
outstanding results. This grants no process control or remote monitoring.

Extend existing operation monitoring through domain-specific progress projections.

Support applicable measurements:

| Domain | Measurements |
|---|---|
| Historical | Files, bytes, partitions, rows, throughput and stage progress |
| Research | Evaluation progress, processed observations and experiment metrics |
| Optimization | Completed, running, failed and pruned trials, objective history |
| Training | Epochs, losses, validation metrics and resource consumption |
| Compilation | Compilation phases, elapsed time, cache reuse and artifact size |
| Collector | Feed state, observations, committed segments and recording throughput |
| Bootstrap | Historical coverage, replay throughput, buffer occupancy and remaining backlog |
| Live | Connectivity, feed freshness, component readiness and available runtime metrics |
| Deployment | Transfer progress, installation, activation and health verification |

Display measurements only when supplied by authoritative producers.

Do not fabricate progress percentages, throughput or completion estimates.

Support bounded refresh intervals, optional automatic refresh, manual refresh and temporary display freezing.

Monitoring must not impose mandatory synchronization, serialization or additional processing allocations on latency-sensitive Live execution.

Live telemetry remains explicitly selected during instance composition.

## 10. Comparison Workflows

Support selecting compatible resources and opening structured comparisons.

Candidate comparisons:

- Research results.
- Optuna trials.
- Backtest configurations.
- Model evaluations.
- Component implementations.
- Benchmark measurements.
- Instance configurations.
- Compiled artifacts.
- Deployment releases.
- Historical execution attempts.

Provide applicable:

- Absolute differences.
- Relative differences.
- Parameter differences.
- Configuration differences.
- Dependency differences.
- Performance differences.
- Resource consumption differences.
- Dataset and evaluation interval differences.

Expose incompatible measurement definitions, missing evidence and differing execution conditions.

Avoid presenting incompatible results as equivalent measurements.

## 11. Interactive Configuration and Composition

Extend existing configuration editing patterns to future domains.

Support:

- Structured forms.
- Searchable parameter groups.
- Contextual parameter descriptions.
- Defaults and effective values.
- Dependency-aware selectors.
- Compatibility-aware component selection.
- Validation diagnostics.
- Configuration differences.
- External Neovim editing.
- Draft preservation.
- Explicit review and commitment.
- Template-based creation.
- Duplication of existing configurations.

For instance composition, provide interactive inspection of:

- Component dependencies.
- Input and output contracts.
- Available implementations.
- Representation compatibility.
- Execution topology.
- Thread and runtime requirements.
- Numerical representations.
- Bootstrap requirements.
- Recording requirements.
- Model dependencies.
- Compilation targets.
- Deployment compatibility.

Delegate compatibility resolution and validation to Builder and owning domain services.

The TUI must not maintain an independent compatibility implementation.

## 12. Overview and Notifications

Extend Overview incrementally with applicable summaries.

- Active operations.
- Recent successful and failed runs.
- Available research projects.
- Recent registered research results.
- Optimization activity.
- Component validation failures.
- Recent builds.
- Deployment status.
- Collector coverage.
- Live instance readiness.
- Storage consumption.
- Available system resources.

Provide navigation from summaries to their corresponding resources.

Support non-blocking notifications for:

- Operation completion.
- Execution failure.
- Validation failure.
- Required intervention.
- Storage capacity warnings.
- Connectivity loss.
- Stale monitoring information.
- Deployment failure.

Preserve the current user context when notifications arrive.

Avoid mandatory remote polling and expensive startup queries.

## 13. Operation Ownership and Safety

Preserve existing workspace ownership, cancellation and emergency-stop guarantees.

Distinguish:

- Operations owned by the current TUI.
- Independently launched local processes.
- External Jupyter sessions.
- Remote operations.
- Persistent systemd services.

Closing a monitoring view must not terminate the monitored workload.

Preserve existing shutdown behavior for application-owned operations.

Independent Live instances, collectors, remote services and Jupyter sessions must remain independent of TUI lifetime unless explicitly launched under a different ownership contract.

Preserve current emergency-stop scope.

Introduce remote service controls through separately defined deployment operations.

Require explicit review of applicable targets, environments, configuration changes and destructive consequences.

Never infer authorization to terminate an external process from its visibility in Runs.

## 14. TUI Architecture and Extensibility

Organize domain-specific presentation functionality incrementally under `forge/tui/`.

Candidate organization:

    forge/tui/
        app.py
        actions.py
        controller.py
        services.py
        navigation/
        shared/
        lab/
        workshop/
        instances/
        deployment/
        runs/
        monitoring/

Preserve existing modules where appropriate.

Extract shared functionality only after identifying concrete reuse.

Keep the application shell responsible for:

- Global navigation.
- Workspace context.
- Environment selection.
- Global keyboard bindings.
- Screen lifecycle.
- Operation ownership.
- Notification routing.

Keep domain modules responsible for:

- Resource inventories.
- Presentation models.
- Contextual actions.
- Forms.
- Inspectors.
- Domain-specific monitoring projections.

Keep business logic, persistence, execution and validation within owning domain services.

Avoid mandatory plugin infrastructure, universal execution schemas and speculative abstractions.

## 15. Extended Verification

Verify:

- Navigation between related resources.
- Selection preservation across navigation.
- Multi-selection across pages.
- Contextual action availability.
- Configuration draft preservation.
- Stale query rejection.
- Bounded resource loading.
- Responsiveness during active execution.
- Monitoring refresh and disconnection behavior.
- Operation ownership and cancellation.
- External process independence.
- Historical evidence immutability.
- Recovery action eligibility.
- Environment isolation.
- Comparison compatibility.
- Missing optional dependencies.
- Offline operation where supported.
- Keyboard and mouse interaction.
- Narrow and wide terminal layouts.
- Existing CLI and TUI behavior.

Measure startup latency, interactive response latency, refresh cost and memory consumption for large inventories and retained execution histories.

Preserve existing Textual testing conventions and shared visual design.

## 16. Built-in navigation and recorded builds

**Implemented T01 and T06.1 scope.** The [navigation registry](../../../forge/tui/navigation.py)
owns area ordering and destinations. The shell handles transitions. The [workspace principles](#6-interactive-workspace-principles)
apply to built-in views even when their data lives outside PostgreSQL.

### 16.1 Navigation contract

Derive buttons, keyboard destinations, palette entries, initial selection
and view-state keys from one ordered inventory. Preserve existing area
and tab order. Numeric widget IDs map to current positions. Keep durable
state anchored to the destination and relevant scope, including the
distinct Raw selection modes. Existing domain tables remain authoritative
for their tab order. Reject duplicate destinations. Adding a view must
not require parallel dispatch tables for each input method.

Navigation intent can be resolved without side effects. The shell still
owns permission to leave, draft confirmation, modal focus, environment
changes and operation ownership. A refused switch leaves state untouched.
Invalidate obsolete queries on an accepted switch. A response for an
earlier visit to the same destination can still be stale. Retain the
existing independent refresh counters where applicable.

### 16.2 Local assessment inventory

The [Builder publisher](../../../workshop/builder/artifact.py) writes a
receipt after committing an artifact. Use the store kind and assessment
digest as the row key. Different operational settings or evidence can
refer to the same executable. Different compiler profiles can use one
selection. Keep all records distinct. A receipt records a historical
decision. Only fresh Builder resolution can establish current eligibility.

Read the default `target/workshop/trades` and `target/workshop/depth`
stores under the selected Forge root. Discover only canonical assessment
filenames. Never create missing directories or acquire the writer lock.
Check the receipt content digest using Builder's [canonical convention](../../../workshop/conformance/evidence.py).
Validate the two lowercase SHA-256 components of the artifact identifier
before resolving a direct child manifest. Match its build and executable
fields, and the canonical recipe digest. This establishes consistency of
metadata only. Never imply verification of binary contents, provenance
authenticity or current source compatibility.

Bound enumeration, file reads and screen output. Keep incomplete scans
visible. Reject duplicate JSON keys, unsafe paths, symlinks, nonregular
files, invalid types and oversized inputs. A corrupt or disappearing
entry must not invalidate unrelated rows. Render recorded text literally
and show only selected fields. Avoid dumping configurations, command
lines or absolute host paths. Do not import checkout code, run Cargo,
query a registry or launch a diagnostic while reading these records.

### 16.3 Inspection lifecycle

Append Instances with a Builds view only once a working inventory is
available. Resolve the selected row by full key on refresh. Clear stale
details on removal, corruption or root change. Preserve selection when
sorting or filtering retains the same key. Keep all disk work off the
UI loop. Show recorded status and verification gaps separately from
current metadata errors. No receipt is written for a rejected pre-build
plan. Explaining those decisions needs an explicit plan source beyond
this historical view.

**Implemented T06.4.** Instances → Plans and `mf workshop plans` inspect
explicit [Builder snapshots](../../../workshop/builder/plan.py) saved
under `target/workshop/plans`. Listing reads bounded local sources and
pins each visible file by content. Only opening a source invokes the
optional Builder reader. It checks canonical form, provider provenance
within the snapshot, compatibility, wiring and derived decisions without
running discovery or compilation. A changed file requires a refresh.
Preserve declared and unresolved findings and incompatible decisions.
This establishes internal consistency only. A refusal raised before
Builder returns a Plan remains an exception at the resolution site.
The [workflow](../../../forge/orchestration/WORKSHOP.md#inspect-a-saved-plan)
describes the source and display limits.

### 16.4 Recorded topology and evidence

**Implemented T06.2.** Extend the [build details](../../../forge/tui/build_views.py)
under §§16.2–16.3. Show what the assessment records and label what follows
from a recognized specification. [Plan](../../../workshop/builder/plan.py)
serializes nodes, wiring, execution and dispatch. Its computed compatibility
report, rejected alternatives and process-local verification history are
unavailable here. A compiled artifact can have unverified composition.

For a recognized trade allocation map each logical position to an owner
and local index using the [dispatch rules](../workshop/builder/dispatch-specialization.md).
Distinguish a shared frame allowance from separate allowances.
For an explicit mixed OKX pair, display its ordered public grouped and
business individual channels under the two dedicated owners. Treat a
change in that mapping separately from a change in owner indices.
Check available feed bindings against the recorded channel and endpoint.
For depth distinguish single output placement from paired ownership.
An omitted placement on a recognizable original single denotes inline.
Derive the two feeds of a pair only from the known ordinary specification.
Neither publication order nor liquidity can be combined across them.
Show effective limits only where recorded or unambiguous in that format.
For a native v2 pair check both recorded session versions, roles, retry
counts, backoff and cumulative publication caps before displaying the
per-owner allowances. Keep the saved startup description available.
The [v2 policy](../workshop/builder/depth-integrity-composition.md#111-reconnect-ownership-decision)
governs subsequent attempts. Older pairs retain their single generation.
Reject v2 session metadata when the specification omits the policy.

Keep each role occurrence visible even when identities repeat. Relate
recorded provider and consumer links to individual requirement statuses
and available case references. A callback sink may lack a registry node.
Treat wire descriptions as display text. Use bounded, validated fields.
No raw configuration or unconstrained evidence payload belongs in the
view. Preserve readable older summaries with unavailable optional details.
Mark unsupported shapes, contradictory indices and invalid references
explicitly without guessing a topology. Never weaken envelope checks
or confuse absent evidence with a verified requirement.

### 16.5 Comparing recorded builds

**Implemented T06.3.** Within Instances → Builds let the user pin a
baseline, choose another assessment of the same kind and explicitly
compare or clear. Bind the baseline to the inventory root and full
[assessment key](../../../forge/tui/build_inventory.py). Preserve it
across paging and filtering in that root. Invalidate it on root change.
Reopen both records under §16.2 on comparison, off the UI loop.
Discard stale replies after either selection, root or view changes.
A damaged or missing side invalidates the comparison. Never substitute
the currently highlighted row or trust a prior successful read.

Compare assessment, selection, build recipe and recorded executable
digests separately. Show profile and target, composition, ordered
bindings, wiring, limits, output and findings by occurrence. Preserve
repeated candidate identities. Distinguish added and removed roles from
fields unavailable on older assessments. Equal missing data cannot
prove equality. Use typed fields only for derived explanations.

Recognize [shared trios](../workshop/builder/dispatch-specialization.md#4-explicit-shared-trio)
and [role-specific stores](../workshop/builder/depth-integrity-composition.md#64-role-specific-stores)
under their exact shapes. A legacy pair uses the ordinary store twice.
Keep §16.4 validation and show both domains even at equal capacity.
Provide a bounded summary and navigable detail. This is historical
metadata. Do not rank builds, infer current eligibility, execute code
or look up live evidence.

## 17. Local Lab sessions

**Implemented T02.** Append Lab after Instances with Projects and Notebooks.
Use [R01 services](../lab/PROJECTS.md#8-local-project-operations) for
both CLI and TUI. Keep invalid and duplicate locations visible without
making them actionable. Key selection by resolved root and project UUID,
then by notebook filename within that project. Re-resolve before each
action. Discard replies for earlier visits or different projects and
clear selections on disappearance or ambiguity. Do not retain another
project's drafts or actions across a switch.

Use §16.1 for navigation. Share the local registry-monitor policy with
Instances. A local-to-local switch must not trigger a database probe.
Keep filesystem operations off the UI loop. Preview the target and
confirm before creation. Release write ownership on every exit path.
Opening Lab is a separate explicit action, including after a retry.

### 17.1 Terminal ownership

Share validated launch arguments and project directory with the
foreground CLI. Its blocking child inherits the terminal. The TUI
requires an independent terminal lifetime. Reuse the [detached window
boundary](../../../forge/shared/terminal/window.py) with isolated
interpreter, selected working directory, loopback and ordinary
authentication. Never route server output or access URLs through the
workspace logs. Report a window handoff separately from server readiness.
If no window is available, show the matching CLI invocation. Preserve
the notebook and allow retry. Navigation, emergency stop and workspace
shutdown must not wait for or kill a handed-off user session.

### 17.2 Local snapshots

**Implemented T04.1.** Expose a read-only Snapshots view for the selected
Lab project. Reserve Results in §4 for registered results. Keep local
snapshots separate from managed Runs, notebook actions and study
history. Use the same [discovery and inspection](../lab/IMPLEMENTATION.md#63-finding-local-snapshots)
as the CLI. Keep project entry to Notebooks unchanged and provide an
explicit route to snapshots. Disable creation and launch actions on
every input route while inspecting snapshots.

Resolve the project anew by UUID on the selected roots. Page through
the service cursor, counting issues as well as summaries. An empty
summary list can still have a continuation. Display truncation separately
from ordinary pagination and state the scope of any filter. Never
trigger artifact hashing on focus, refresh or paging.

An explicit detail action verifies the run again. Bind selection to
roots, project and run UUIDs and the listed manifest digest. Refuse a
different digest even for a newly valid result at the same path.
Invalidate replies after navigation, project switch, refresh or selection
change. Keep filesystem work off the UI loop. Distinguish invalid contents,
changed or unavailable external files and unchecked registered inputs.
Render names and tagged values literally. No local action may initialize
storage, connect to a registry or change the experiment tree.

## 18. Data to Research

**Implemented T03.** Use the same [row action](../../../forge/tui/data_actions.py)
selection as Add to Recipe. When the invoked row is marked, use the whole
ordered basket. Otherwise use that row alone. Snapshot values as well as
keys because refresh can replace a row under the same ID. Capture the
source view, root, database purpose and UUID, generation and selected
project identity. Keep selection stable across intentional steps of the
dialog. Reject obsolete responses after a registry switch, refresh that
changes scope, project replacement, cancellation or departure.

Apply [exact selection](../lab/PROJECTS.md#10-reviewed-data-selections)
in Lab. The screen owns navigation, member and interval choices, project
and template selection and confirmation. Display every selected scope,
including file coverage, clock, bounds, destination, template identity
and generation effects, with bounded pages or scrolling. Keep unsupported
cases explicit. A partial failure must leave the entire request unpublished.

Run queries and file work away from the UI loop. Check freshness on
return and again before committing through [the shared renderer](TEMPLATES.md#17-data-bound-notebooks).
Never hold a write lock during user decisions or database waits. Serialize
the final local action under workspace ownership. Resolve the project
again, publish exclusively and surface the committed identity even if a
later refresh fails. Reconcile interrupted responses by checking the
destination before retry. Offer navigation to the correct UUID and a
separate §17 launch action. Creation does not run cells or start a server.
