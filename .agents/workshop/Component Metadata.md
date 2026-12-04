# MarketForge — Component Metadata

**Status:** Architectural decision — Planned  
**Scope:** Workshop SDK, Registry, Validation, and Builder.

## 1. Purpose

Metadata describes **what a component is, where its implementation is located, how it is configured, and which environments it supports**.

It enables Workshop to discover, identify, configure, validate, and compile components without understanding their internal algorithms.

## 2. Metadata Structure

| Group | Responsibility |
|---|---|
| **Identity** | Component definition, implementation ID, and version |
| **Implementation** | Rust crate, type, and source location |
| **Parameters** | Configuration, defaults, and constraints |
| **Compatibility** | Supported environments, hardware, and implementation requirements |
| **Contracts** | References to authoritative component definitions and guarantees |

Metadata must reference existing contracts rather than duplicate their definitions.

## 3. Hierarchy

| Level | Metadata |
|---|---|
| Component Type | General identity and capabilities |
| Component Definition | Specific identity and semantic contract references |
| Implementation | Concrete Rust implementation, version, parameters, and requirements |
| Instance | Selected implementation, resolved configuration, and connections |

Instance configuration belongs to the pipeline, not the reusable implementation.

## 4. Example

~~~toml
# Illustrative schema.

[implementation]
definition = "bybit.spot.canonical_parser"
id = "simd"
version = "1.0.0"
crate = "marketforge-live"
rust_type = "BybitSimdParser"

[parameters]
scratch_capacity = 65536

[compatibility]
targets = ["lab", "live"]
requires_mutable_input = true
~~~

## 5. Parameter Classification

| Classification | Behavior |
|---|---|
| **Runtime** | Configured when the instance initializes |
| **Compile-time** | Resolved during generation and compilation |

Examples of compile-time specialization include component implementation selection, const generics, numerical representations, and Cargo features.

Changing compile-time parameters may require rebuilding the executable.

## 6. Workshop Responsibilities

- **SDK:** Defines metadata structures and interfaces.
- **Registry:** Discovers and indexes available implementations.
- **Validator:** Verifies metadata, contracts, and compatibility.
- **Builder:** Resolves implementations, generates Rust wiring, and compiles executables.
- **Forge:** Exposes component discovery and configuration through CLI/TUI.

Registry availability does not imply correctness or production readiness.

Workshop must verify that declared Rust implementations exist and satisfy their referenced contracts.

## 7. Design Principles

1. Keep metadata minimal and declarative.
2. Introduce fields only when required by real components.
3. Reuse Rust and Cargo information where practical.
4. Avoid duplicating information already defined by contracts.
5. Keep implementation metadata separate from instance configuration.
6. Support independently developed components.
7. Distinguish compile-time and runtime parameters.
8. Validate metadata before compilation.
9. Keep Registry and development metadata out of the Live hot path.
10. Extend the schema incrementally without unnecessary abstractions.

**Principle:** Metadata identifies and configures implementations; contracts define their guarantees; the Registry makes them discoverable; the Builder compiles them.
