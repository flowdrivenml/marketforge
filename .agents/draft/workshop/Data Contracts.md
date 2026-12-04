# MarketForge — Data Contracts

**Status:** Architectural decision — Planned  
**Scope:** Workshop SDK, component interfaces, validation, and Builder.

## 1. Purpose

Data contracts define **what enters and leaves a component and which rules the exchanged data must satisfy**.

They establish compatibility without prescribing internal algorithms or memory layouts.

## 2. Contract Elements

| Element | Responsibility |
|---|---|
| **Input** | Required data, structure, and types |
| **Output** | Produced data, structure, and types |
| **Semantics** | Meaning, units, precision, and interpretation |
| **Conditions** | Metadata, ordering, synchronization, and other prerequisites |
| **Guarantees** | Properties preserved or established by the component |
| **Validity** | Conditions under which outputs are usable |

Only declare properties relevant to the specific component.

## 3. Example — Order Book

- **Input:** Canonical depth snapshots and deltas.
- **Output:** Reconstructed order-book state.
- **Semantics:** Exact prices, absolute quantities, zero-quantity removal.
- **Conditions:** Instrument metadata and compatible sequencing.
- **Guarantees:** Correct application of validated updates.
- **Validity:** Book state is usable only when synchronized.

## 4. Compatibility

- Matching Rust types do not guarantee matching financial semantics.
- Different representations may be compatible through explicit, validated adapters.
- The Builder must not silently introduce financially significant conversions.
- Rust compilation verifies structural compatibility.
- Workshop validates declared semantic compatibility and tests actual behavior.
- Data contracts should have stable identities and versions where necessary.

## 5. Lab & Live

Both environments share applicable data semantics.

- **Lab:** Flexible representations, conversions, and execution.
- **Live:** Prefer direct connections, borrowing, and minimal copying.
- **Both:** Preserve correctness, precision, and validity guarantees.

## 6. Design Principles

1. Keep contracts minimal and explicit.
2. Reuse existing canonical financial definitions.
3. Introduce new contracts only when required by real components.
4. Separate data semantics from internal implementation.
5. Avoid unnecessary schema complexity and duplication.
6. Make required conditions and output validity explicit.
7. Validate compatibility before connecting components.

**Principle:** Define what data means and when it is valid; let implementations decide how to process it efficiently.
