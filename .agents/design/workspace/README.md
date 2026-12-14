# MarketForge Workspace

Status: Planned architecture.

## 1. Objective

Workspace provides the user-managed development environment for MarketForge.

It supports financial research, experimental development, custom components, pipeline composition, model development, Live instance configuration and deployment preparation.

Workspace must remain extensible without imposing unnecessary infrastructure on individual users.

## 2. Architectural Ownership

| Subsystem | Responsibility |
|---|---|
| Workspace | User-maintained development inputs and experimental artifacts |
| Forge | Workspace management, discovery, configuration and orchestration |
| Lab | Financial research, experimentation and evaluation |
| Workshop | Component development, validation, registration and compilation |
| Engine | Financial computation and runtime execution |
| Deployment | Target compatibility, release preparation and remote execution |

Preserve the boundaries established in [Repository Architecture](../platform/repository-structure.md).

Workspace is a logical development boundary. Its contents may use multiple programming languages, storage formats and execution environments.

## 3. Workspace Organization

| Directory | Responsibility |
|---|---|
| `research/` | Scientific investigations and Jupyter notebooks |
| `experiments/` | Experimental configurations, optimizer studies and generated results |
| `components/` | User-developed computational components |
| `pipelines/` | User-defined processing pipelines |
| `models/` | Model development and model artifacts |
| `templates/` | User-defined reusable templates |
| `instances/` | Live and collector instance definitions |
| `deployments/` | Deployment profiles and target configurations |
| `benchmarks/` | Custom performance workloads and investigations |

Create directories lazily when required.

The initial installation must remain functional with an empty Workspace.

## 4. Development Principles

- Preserve direct filesystem access.
- Support manual creation and editing of user artifacts.
- Support CLI-assisted creation and discovery.
- Keep user-maintained source separate from generated artifacts.
- Preserve stable identities independently of filesystem locations where required.
- Avoid mandatory database connectivity for local development.
- Avoid mandatory registration of experimental work.
- Preserve existing user files and directory structures.
- Support incremental adoption of managed Workspace functionality.

## 5. Development Lifecycle

Workspace artifacts may progress through:

1. Creation.
2. Experimentation.
3. Evaluation.
4. Validation.
5. Registration.
6. Compilation.
7. Deployment.

Individual artifacts may require only a subset of these stages.

Registration, validation and deployment remain explicitly invoked operations governed by their owning subsystems.

## 6. Runtime Independence

Compiled Live and collector instances must remain independently executable after release preparation.

Mutable Workspace changes must never modify previously compiled executables, registered component versions or immutable experimental results.

Resolve required Workspace inputs into explicit build or release artifacts before deployment.

Avoid runtime dependencies on Workspace discovery, research environments, template expansion or development tooling.

## 7. Extensibility

Support future development of:

- Community-created templates.
- Custom financial components.
- Reusable research projects.
- Shared pipeline definitions.
- Experimental model architectures.
- Portable instance configurations.
- Reproducible benchmark workloads.

Defer distribution infrastructure and external marketplaces until justified.

## 8. Related Specifications

- [Workspace Structure](PROJECT_STRUCTURE.md)
- [Template System](TEMPLATES.md)
- [Workspace Storage](STORAGE.md)
