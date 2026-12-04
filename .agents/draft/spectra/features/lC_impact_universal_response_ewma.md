# lC.diag.impact.universal_response.ewma.<driver>

---

## 0. Purpose

Estimate the structural response of price to a selected structural pressure
driver using exponentially weighted moment normalization.

This feature measures how strongly price reacts per unit of structural pressure.

Layer: C (temporal structural diagnostic)

---

## 1. Mathematical Specification

### 1.1 Price Process

Let event time be indexed by:

\( t \in \mathbb{Z} \)

Let trade price be:

\( p_t > 0 \)

Define log-price:

\[
y_t = \log(p_t)
\]

Define price increment:

\[
\Delta y_t = y_t - y_{t-1}
\]

Unit: log-return per event.

---

### 1.2 Structural Driver Process

Let \( X_t \) denote a scalar structural driver.

Define driver increment:

\[
\Delta X_t = X_t - X_{t-1}
\]

Valid driver classes:

1. Trade Imbalance  
   \( \Delta X_t = s_t v_t \)

2. Liquidity Withdrawal  
   \( \Delta X_t = \sum_b W_t[b] \)

3. Net Liquidity Change  
   \( \Delta X_t = \sum_b (P_t[b] - W_t[b]) \)

4. Open Interest Change  
   \( \Delta X_t = \Delta OI_t \)

Drivers must represent structural pressure capable of influencing price.

---

### 1.3 EWMA Moment States

Let half-life be:

\( h > 0 \)

Unit: events.

Derived weight:

\[
\alpha = 1 - \exp\!\left( -\frac{\ln(2)}{h} \right)
\]

Define EWMA cross-moment:

\[
m_{yx,t} =
(1-\alpha)m_{yx,t-1} + \alpha\,(\Delta y_t \Delta X_t)
\]

Define EWMA second moment of driver:

\[
m_{xx,t} =
(1-\alpha)m_{xx,t-1} + \alpha\,(\Delta X_t)^2
\]

Constraint:

\( m_{xx,t} \ge 0 \)

---

### 1.4 Universal Impact Response

Define impact coefficient:

\[
\lambda_t^* =
\frac{m_{yx,t}}{\max(\epsilon, m_{xx,t})}
\]

where:

\( \epsilon > 0 \) is a numerical guard.

Interpretation:

\( \lambda_t^* \) approximates price response per unit driver increment.

---

## 2. Detection Logic

This feature performs no classification.

Interpretation:

- Large \( |\lambda_t^*| \): price is highly sensitive to structural pressure.
- Small \( |\lambda_t^*| \): structural pressure is absorbed.
- Sign of \( \lambda_t^* \): indicates directional alignment between driver and price.

Failure modes:

- Very small driver variance destabilizes denominator.
- Simultaneity bias if driver and price respond to same latent event.
- Microstructure noise when using trade price instead of mid.

No additional state introduced.

---

## 3. Hyperparameters

| Parameter | Symbol | Meaning | Expected Range |
|------------|--------|----------|----------------|
| Half-life | \( h \) | EWMA half-life (events) | 50 – 20000 |
| Epsilon Guard | \( \epsilon \) | Denominator stabilizer | 1e-12 – 1e-6 |

Only \( h \) is primary configuration parameter.  
\( \alpha \) is derived internally.

---

## 4. Production Configuration

This section makes runtime behavior fully explicit and aligned with the current operator specification, including both reduced and bucketwise modes.

---

### 4.1 Required Inputs (Per Event)

Each update requires:

1. Event-driven product stream  
   One of:
   - trades
   - withdrawals
   - net_liquidity
   - oi_deltas
   - or another upstream eventized structural product

   Clock-sampled feeds are not supported unless eventized upstream.

2. Price reference  

   The operator must define a price source:

   - mid (preferred)
   - last_trade

   Price constraints:

   \[
   p_t > 0
   \]

   Log-price:

   \[
   y_t = \log(p_t)
   \]

   Price increment:

   \[
   \Delta y_t = y_t - y_{t-1}
   \]

---

### 4.2 Driver Construction

The operator consumes an event-level structural increment:

\[
u_t
\]

It does not compute rolling differences internally.

---

#### Case A — Trade Signed Volume (Reduced Mode)

Driver:

\[
u_t = s_t \, v_t
\]

Where:

\[
s_t \in \{+1, -1\}
\]

\[
v_t > 0
\]

Valid only when product = trades.

---

#### Case B — Scalar Field Driver (Reduced Mode)

Driver:

\[
u_t = \text{field}_t
\]

Examples:
- \( \Delta OI_t \)
- net liquidity change
- withdrawal scalar

Field must be scalar and eventized upstream.

---

#### Case C — Depth Sides Reduce (Reduced Mode)

Let:

\[
A_t = \text{reduced bid-side magnitude}
\]

\[
B_t = \text{reduced ask-side magnitude}
\]

Driver:

\[
u_t = A_t - B_t
\]

Reduction may be sum, sum of absolute values, or max absolute value,
as defined in configuration.

Produces a single scalar driver per event.

---

#### Case D — Depth Sides Bucketwise (Bucketwise Mode)

For each bucket index \( b \):

\[
u_t[b] = A_t[b] - B_t[b]
\]

Independent state is maintained per bucket.

Memory complexity:

\[
O(K)
\]

Where \( K \) is the number of active buckets.

---

### 4.3 Mode Semantics

Two execution modes are supported.

---

#### Reduced Mode

Single scalar state maintained:

- Cross-moment state
  \[
  m_{yx,t}
  \]

- Driver second moment
  \[
  m_{xx,t}
  \]

- Impact coefficient
  \[
  \lambda_t^\ast
  \]

Memory complexity:

\[
O(1)
\]

---

#### Bucketwise Mode

For each bucket \( b \):

- Cross-moment state
  \[
  m_{yx,t}[b]
  \]

- Driver second moment
  \[
  m_{xx,t}[b]
  \]

- Impact coefficient
  \[
  \lambda_t^\ast[b]
  \]

Price increment \( \Delta y_t \) is shared across buckets.

Output must include bucket index.

Memory complexity:

\[
O(K)
\]

---

### 4.4 Update Sequence (Per Event)

For each accepted event:

1. Validate price:

   \[
   p_t > 0
   \]

2. Compute log-return:

   \[
   \Delta y_t = \log(p_t) - \log(p_{t-1})
   \]

3. Compute driver increment \( u_t \).

4. Update EWMA cross-moment:

   \[
   m_{yx,t} =
   (1-\alpha) m_{yx,t-1}
   +
   \alpha (\Delta y_t \, u_t)
   \]

5. Update EWMA driver second moment:

   \[
   m_{xx,t} =
   (1-\alpha) m_{xx,t-1}
   +
   \alpha (u_t^2)
   \]

6. Compute universal response:

   \[
   \lambda_t^\ast =
   \frac{m_{yx,t}}{\max(\epsilon, m_{xx,t})}
   \]

No rolling regression is used.
All estimation is recursive EWMA.

---

### 4.5 Warmup Logic

Minimum requirement:

\[
N_{\text{events}} \ge 2
\]

Emission is allowed only after the warmup threshold is met.

Important:

Warmup affects validity only.  
Recursive state updates from the first event.

---

### 4.6 Snapshot Rule (Layer A Integration)

- State updates occur on every accepted event.
- Emission is event-driven.
- If Layer A segmentation exists:
  - Latest state is snapshotted at bar close.

No internal resampling is performed.

---

### 4.7 Numerical Guards

The following constraints must hold:

\[
h > 0
\]

\[
m_{xx,t} \ge 0
\]

Denominator guard:

\[
\max(\epsilon, m_{xx,t})
\]

Recommended:

\[
10^{-12} \le \epsilon \le 10^{-6}
\]

Prevents instability when driver variance is small.

---

### 4.8 Memory & Computational Complexity

Reduced mode:

\[
O(1)
\]

Bucketwise mode:

\[
O(K)
\]

No rolling buffers.  
No regression matrices.  
No historical storage beyond recursive states.

---

## 5. Structural Data

| Structural Feature | Role | Notes |
|--------------------|------|-------|
| Trade Tick (All Trades) | Primary | Provides \( p_t \) and optional trade imbalance driver |
| Liquidity Withdrawal | Primary (if selected) | Structural liquidity stress driver |
| Liquidity Provision | Primary (if selected) | Used for net liquidity change |
| Visible Liquidity | Context | Required for liquidity-derived drivers |
| Open Interest Change | Primary (if selected) | Position-building pressure |
| Spread (scaled) | Not Used | Not a pressure driver |
| Funding Rate | Not Used | Not event-level pressure |

Only structural pressure variables are valid drivers.

---

## 6. Core Insight

Universal Impact Response measures the coupling strength between price and
structural pressure.

It answers:

How much does price move when structural pressure increases?

Rising \( \lambda_t^* \) indicates increasing fragility.
Falling \( \lambda_t^* \) indicates increasing absorption capacity.

Different drivers produce different fragility maps:

- Trade imbalance → execution impact
- Liquidity withdrawal → stress impact
- Open interest change → positioning impact

---

## 7. Output Variables

| Output Variable | Symbol | Type | Description |
|------------------|--------|------|-------------|
| Impact Coefficient | \( \lambda_t^* \) | Scalar | EWMA price response per unit driver |
| Cross Moment State | \( m_{yx,t} \) | State | EWMA of \( \Delta y_t \Delta X_t \) |
| Driver Second Moment | \( m_{xx,t} \) | State | EWMA of \( (\Delta X_t)^2 \) |
| Price Increment | \( \Delta y_t \) | Scalar | Log-price change |
| Driver Increment | \( \Delta X_t \) | Scalar | Structural pressure increment |

