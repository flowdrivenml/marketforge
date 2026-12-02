# lB.spatial.grid

## 0. Purpose

Layer B constructs **spatial representations over a fixed absolute-price grid**.

After Layer A forms bars, all structural events inside each completed bar are mapped into fixed price buckets.

Layer B captures **where activity occurred in price space**, independent of temporal logic.

Layer B performs no smoothing and no temporal operations.

---

## 1. Fixed Grid Definition

The spatial grid is defined by two structural parameters:

\[
\Delta p
\]

\[
p_0
\]

Where:

- \(\Delta p\) = fixed bucket size (absolute price units)
- \(p_0\) = grid origin price (typically mid-price at bar open)

Bucket mapping:

\[
b = \left\lfloor \frac{p - p_0}{\Delta p} \right\rfloor
\]

All trades and depth snapshots inside a bar are mapped to bucket index \(b \in \mathbb{Z}\).

---

## 2. Spatial Representations (Per Bar)

| Representation | Source | Definition |
|----------------|--------|------------|
| Footprint | Trades | \(V_B[b] = \sum_{i \in B} s_i v_i \;\; \text{s.t.} \;\; p_i \in b\) |
| Absorption | Trades + Depth | \(A_B[b] = \sum_{i \in B} \text{score}_i \;\; \text{s.t.} \;\; p_i \in b\) |
| Time-Weighted Visible Liquidity | Depth | \(\bar{D}_B[b] = \frac{1}{\Delta T_B} \int_B D_t[b] dt\) |
| Liquidity Withdrawal | Depth + Trades | \(\bar{W}_B[b] = \sum_{t \in B} \max(-\Delta(D_t[b] - T_t[b]), 0)\) |
| Liquidity Provision | Depth + Trades | \(\bar{P}_B[b] = \sum_{t \in B} \max(\Delta(D_t[b] - T_t[b]), 0)\) |
| OI Delta Grid (Approx.) | OI + Price | \(O_B[b] = \sum_{i \in B} \Delta OI_i \;\; \text{s.t.} \;\; p_i \in b\) |
| Spread Shape (Ladder Snapshot) | Depth | \(S_{t_{end}}[k] = \frac{ask^{(k)} - bid^{(k)}}{mid} \cdot \kappa\) |

Trade-derived spatial fields are **event-aggregated sums**.  
Depth-derived spatial fields are **time-weighted states**.

Layer B performs no smoothing.

---

## 3. Structural Notes

- The grid resolution is controlled solely by \(\Delta p\).
- The origin \(p_0\) defines spatial anchoring.
- Grid parameters must remain constant across all bars.
- No temporal filtering is performed in Layer B.
- Higher-order temporal operators belong to Layer C.

---

## 4. Consistency Constraint (Important)

For blending, stacking, or cross-feature spatial operators:

- All Layer B features must share the same \(\Delta p\).
- All Layer B features must share the same \(p_0\).

This ensures spatial alignment across:

- Footprint
- Absorption
- Liquidity fields
- OI grids
- Spread ladders

Spatial consistency is required for:

\[
X_B^{(1)}[b] + X_B^{(2)}[b]
\]

and any higher-dimensional spatial tensor construction.

---

## 5. Hyperparameters

Layer B has only two structural hyperparameters:

| Hyperparameter | Symbol | Required |
|----------------|--------|----------|
| Bucket size (absolute price interval) | \(\Delta p\) | ✓ |
| Grid origin price | \(p_0\) | ✓ |

No smoothing parameters.  
No decay constants.  
No thresholds.

Layer B is purely spatial.

