
# Layer 0 - Structural Data Features

| Feature                   | Source         | Definition                                                 |
| ------------------------- | -------------- | ---------------------------------------------------------- |
| Trade Tick (All Trades)   | Trades         | $(p_t, v_t, s_t, t)$                                       |
| Trade Tick (Liquidations) | Liquidations   | $(p_t, v_t, s_t, t)$ with liquidation flag                 |
| Spread (scaled)           | Depth          | $\frac{ask_t - bid_t}{mid_t} \cdot \kappa$                 |
| Visible Liquidity         | Depth          | See formula below                                          |
| Liquidity Withdrawal      | Depth + Trades | $W_t[b] = \max\!\left(-\Delta(D_t[b] - T_t[b]),\,0\right)$ |
| Liquidity Provision       | Depth + Trades | $P_t[b] = \max\!\left(\Delta(D_t[b] - T_t[b]),\,0\right)$  |
| Open Interest Level       | OI             | $OI_t$                                                     |
| Open Interest Change      | OI             | $\Delta OI_t = OI_t - OI_{t-1}$                            |
| Funding Rate              | Funding        | $F_t$                                                      |

## Notes (Sampling + Bucketing)

**Snapshot cadence:** Depth-derived features are computed from order book snapshots taken every **Δt_snap** (e.g., every 50ms / 100ms / 250ms).
At each snapshot time \(t\), the full book is mapped into fixed BPS-distance buckets around the current mid-price.

**Bucket index:** \(b \in \{1,\dots,N_b\}\) denotes a fixed price-distance bucket (in bps from mid).
Each price level \(px_i\) is assigned to a bucket using:
\[
b = f\!\left(\left|\frac{px_i - mid_t}{mid_t}\right|\right)
\]
(or an equivalent bps mapping).

**Bucketed visible liquidity (state):**
\[
D_t[b] = \sum_i size_i \quad \text{s.t.} \quad px_i \in b
\]
This is a **state snapshot** computed at time \(t\).

**Trade-flow aligned transition terms:** Let \(T_t[b]\) denote trade volume attributed to bucket \(b\) over \((t-\Delta t_{\text{snap}},\, t]\).
Then define net state change:
\[
\Delta(D_t[b]-T_t[b]) = (D_t[b]-T_t[b]) - (D_{t-\Delta t_{\text{snap}}}[b]-T_{t-\Delta t_{\text{snap}}}[b])
\]
and the derived components:
\[
W_t[b] = \max(-\Delta(D_t[b]-T_t[b]),\,0), \qquad
P_t[b] = \max(\Delta(D_t[b]-T_t[b]),\,0)
\]

**Important:** Layer 0 produces continuous-time structural streams (ticks + snapshots).
Layer C operators run on these streams continuously, and their internal states are sampled at Layer A bar close.

# Layer A — Segmentation (When do we cut time?)

| Category            | Bar Type                     | Segmentation Variable |
|---------------------|------------------------------|------------------------|
| Time-Based         | Fixed Timeframe Bars         | Fixed clock interval |
| Event-Count        | Tick Bars                    | Fixed number of trades |
| Volume-Based       | Volume Bars                  | Cumulative traded volume |
| Volume-Based       | Dollar Bars                  | Cumulative traded notional |
| Imbalance-Based    | Tick Imbalance Bars          | Cumulative signed tick imbalance |
| Imbalance-Based    | Volume Imbalance Bars        | Cumulative signed volume imbalance |
| Imbalance-Based    | Dollar Imbalance Bars        | Cumulative signed dollar imbalance |
| Imbalance-Based    | Absorption Imbalance Bars| Cumulative signed absorption score |
| Run-Based          | Tick Run Bars                | Directional streak in signed ticks |
| Run-Based          | Volume Run Bars              | Directional streak in signed volume |
| Run-Based          | Dollar Run Bars              | Directional streak in signed dollar flow |
| Run-Based          | Absorption Run Bars      | Directional streak in dominant absorption side |

Note: **Absorption-based bars** (Absorption Imbalance Bars, Absorption Run Bars) require **Trades + Depth** because the absorption score depends on liquidity state / transitions (e.g., visible liquidity, withdrawal/provision, refresh).  
All other bar types in this table can be computed from **Trades only**

# Layer B — Spatial Data Representations (Fixed Grid)

| Representation                       | Source         | Definition |
|---------------------------------------|---------------|------------|
| Footprint                         | Trades        | $V_B[b] = \sum_{i \in B} s_i v_i \;\; \text{s.t.} \;\; p_i \in b$ |
| Absorption                        | Trades + Depth| $A_B[b] = \sum_{i \in B} \text{score}_i \;\; \text{s.t.} \;\; p_i \in b$ |
| Time-Weighted Visible Liquidity       | Depth         | $\bar{D}_B[b] = \frac{1}{\Delta T_B} \int_B D_t[b] dt$ |
| Liquidity Withdrawal (Bar Field)      | Depth + Trades| $\bar{W}_B[b] = \sum_{t \in B} \max(-\Delta(D_t[b] - T_t[b]), 0)$ |
| Liquidity Provision (Bar Field)       | Depth + Trades| $\bar{P}_B[b] = \sum_{t \in B} \max(\Delta(D_t[b] - T_t[b]), 0)$ |
| OI Delta Grid (Approx.)               | OI + Price    | $O_B[b] = \sum_{i \in B} \Delta OI_i \;\; \text{s.t.} \;\; p_i \in b$ |
| Spread Shape (Ladder)                 | Depth         | $S_{t_{end}}[k] = \frac{ask^{(k)} - bid^{(k)}}{mid}\cdot \kappa$ |

##  Notes

- All Layer B features are defined over a fixed price-distance bucket index $b$.
- The bucket index $b$ represents a fixed BPS-distance from the mid price.
- Each snapshot or event is mapped to a bucket using:
  $b = f(|p - mid|)$.
- This produces a spatial vector:
  $X_B \in \mathbb{R}^{N_b}$.
- Depth-derived features represent order book *state* and must be **time-weighted** to reflect liquidity persistence:
  $\bar{D}_B[b] = \frac{1}{\Delta T_B}\int_B D_t[b]dt$.
- Trade-derived features represent *flows* and are **event-aggregated sums**, not time integrals.
- Visible Liquidity, Withdrawal, and Provision originate from full depth snapshots.
- For each snapshot, the full book state is transformed into a BPS-bucketed vector $D_t[b]$.
- Liquidity Withdrawal and Provision are derived from state transitions:
  $\Delta(D_t[b] - T_t[b])$.
- Liquidity-based features therefore have two structural dimensions: time (snapshot index $t$) and price-distance (bucket index $b$).
- Layer B captures spatial structure in price; higher-level temporal operators belong to Layer C.

# Layer C — Temporal Operators & Structural Diagnostics

Layer C applies **temporal operators** to Layer A bars and Layer B spatial vectors.
These features detect regime shifts, persistence, randomness, information flow, and structural inefficiencies.

| Feature                                         | Verbal Definition (Intuition)                                                                                 | Generic Formula                                                                                                                     |               |           |
| ----------------------------------------------- | ------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- | ------------- | --------- |
| **Absorption State Score**                      | Measures cumulative resistance of liquidity against directional pressure.                                     | State transition score on \( D_t[b] - T_t[b] \)                                                                                     |               |           |
| **Asymmetry Index**                             | Measures imbalance between aggressive buy vs sell activity.                                                   | \( AI = \frac{X^+ - X^-}{X^+ + X^-} \)                                                                                              |               |           |
| **Burstiness Index**                            | Detects clustering of events in time.                                                                         | \( B = \frac{\sigma_\tau - \mu_\tau}{\sigma_\tau + \mu_\tau} \)                                                                     |               |           |
| **CUSUM Structural Break (Brown–Durbin–Evans)** | Detects persistent deviation from a reference mean; signals structural regime shifts.                         | \( S_t^+ = \max(0, S_{t-1}^+ + (x_t - \mu_0 - k)) \), \( S_t^- = \min(0, S_{t-1}^- + (x_t - \mu_0 + k)) \)                          |               |           |
| **Event Arrival Intensity**                     | Measures how frequently a structural event of type \(E\) occurs per unit time.                                | \( \lambda^{E}_t = \frac{N^{E}_t - N^{E}_{t-\tau}}{\tau} \)                                                                         |               |           |
| **Event Refresh / Replacement Rate**            | Measures how often structural state components are replenished or replaced.                                   | \( \lambda^{refresh}_t = \frac{N^{refresh}_t - N^{refresh}_{t-\tau}}{\tau} \)                                                       |               |           |
| **Event Volume Intensity**                      | Measures magnitude-weighted activity of event type \(E\) per unit time.                                       | \( \lambda^{E,vol}_t = \frac{V^{E}_t - V^{E}_{t-\tau}}{\tau} \)                                                                     |               |           |
| **Exhaustion Indicator**                        | Identifies diminishing continuation strength after persistent imbalance.                                      | Decay of imbalance magnitude over rolling window                                                                                    |               |           |
| **Impact Coefficient (Hasbrouck-type λ)**       | Multivariate impact estimator controlling for lagged returns.                                                 | VAR-based impact response coefficient                                                                                               |               |           |
| **Impact Coefficient (Kyle-type λ)**            | Estimates price sensitivity to signed order size.                                                             | \( \Delta p_t = \lambda q_t + \epsilon_t \)                                                                                         |               |           |
| **Intensity Estimator (Hawkes-style)**          | Estimates endogenous activity clustering.                                                                     | \( \lambda_t = \mu + \sum_{t_i<t} \alpha e^{-\beta(t-t_i)} \)                                                                       |               |           |
| **Kalman State-Space Filter**                   | Recursive estimator for latent structural state.                                                              | \( x_t = A x_{t-1} + w_t \), \( y_t = H x_t + v_t \)                                                                                |               |           |
| **Lempel–Ziv Complexity**                       | Measures sequential compressibility; detects structural regularity.                                           | \( C_{LZ} = \frac{c(n)}{n / \log n} \) where \( c(n) \) is the number of distinct parsed substrings                                 |               |           |
| **Order Size Distribution Profile**             | Characterizes distribution of trade sizes; detects execution style.                                           | Empirical PDF or moments \( E[q], Var(q), Skew(q) \)                                                                                |               |           |
| **Plug-in Entropy Estimator**                   | Empirical entropy using observed frequencies.                                                                 | \( \hat H = -\sum_i \hat p_i \log \hat p_i \)                                                                                       |               |           |
| **Relative Event Intensity Ratio**              | Compares activity between two structural event types.                                                         | \( R^{E_1/E_2}_t = \frac{\lambda^{E_1}_t}{\lambda^{E_2}_t} \)                                                                       |               |           |
| **Sequential CUSUM (Chu–Stinchcombe–White)**    | Online instability detector; tests for evolving parameter instability.                                        | Recursive CUSUM on recursive residuals \( w_t \)                                                                                    |               |           |
| **Serial Correlation (Signed Order Flow)**      | Measures persistence in trade direction.                                                                      | \( \rho(k) = \frac{Cov(s_t, s_{t-k})}{Var(s_t)} \)                                                                                  |               |           |
| **Shannon Entropy**                             | Measures unpredictability of a distribution (higher = more random).                                           | \( H = -\sum_i p_i \log p_i \)                                                                                                      |               |           |
| **Signed Event Imbalance Intensity**            | Measures directional dominance between positive and negative event streams.                                   | \( I^{E}_t = \frac{\lambda^{E,+}_t - \lambda^{E,-}_t}{\lambda^{E,+}_t + \lambda^{E,-}_t} \)                                         |               |           |
| **TWAP Pattern Detection**                      | Identifies evenly spaced execution patterns over time.                                                        | Autocorrelation or periodicity test on trade timestamps                                                                             |               |           |
| **Universal Impact Response (λ\*)**             | Measures structural response of price to aggregated imbalance.                                                | \( \lambda^* = \frac{\Delta P}{\Delta X} \)                                                                                         |               |           |
| **VPIN (Volume-Synchronized Toxicity)**         | Measures order flow toxicity via volume imbalance.                                                            | \( VPIN = \frac{1}{N} \sum_{i=1}^N \frac{                                                                                           | V_i^B - V_i^S | }{V_i} \) |
| **Wald–Wolfowitz Runs Test**                    | Tests randomness of directional sequence.                                                                     | \( Z = \frac{R - E[R]}{\sqrt{Var(R)}} \)                                                                                            |               |           |
| **Time-Synchronized EWMA Volatility**           | Continuous-time exponentially weighted conditional variance; adapts to irregular tick spacing.                | \( \sigma_t^2 = (1-\alpha_t)\sigma_{t-1}^2 + \alpha_t r_t^2 \), where \( \alpha_t = 1 - \exp(-\Delta t \ln 2 / h_{\sigma}^{(t)}) \) |               |           |
| **GARCH(1,1) Conditional Variance**             | Models volatility clustering via autoregressive variance persistence.                                         | \( \sigma_t^2 = \omega + \alpha r_{t-1}^2 + \beta \sigma_{t-1}^2 \)                                                                 |               |           |
| **GJR-GARCH(1,1) (Asymmetric Volatility)**      | Captures leverage effect; negative shocks increase volatility more than positive shocks.                      | \( \sigma_t^2 = \omega + \alpha r_{t-1}^2 + \gamma r_{t-1}^2 \mathbf{1}[r_{t-1}<0] + \beta \sigma_{t-1}^2 \)                        |               |           |
| **Realized-GARCH**                              | Joint latent variance and realized variance measurement model; integrates high-frequency realized volatility. | Latent: \( \sigma_t^2 = \omega + \alpha r_{t-1}^2 + \beta \sigma_{t-1}^2 \), Measurement: \( RV_t = \xi + \phi \sigma_t^2 + u_t \)  |               |           |


## Notes

- Layer C operators are applied directly to **Structural Data Features**
  (trade ticks, depth states, liquidity transitions, OI changes, funding rates, etc.)
  as continuous event-driven processes.

- Layer C features are **not computed on aggregated bars**.

- Instead, operators run continuously over structural streams, and their internal state
  is **sampled at the moment a Layer A bar closes**.

- Layer A therefore acts as a segmentation clock:
  it determines *when* the current Layer C operator states are recorded.

- Layer C does **not create new spatial structure** — it transforms existing structural data
  (including bucketed representations from Layer B) over time.

- Operators may act on:
  - Trade tick streams
  - Bucketed liquidity states \( D_t[b] \)
  - Liquidity transition processes \( W_t[b], P_t[b] \)
  - Open interest processes \( OI_t, \Delta OI_t \)
  - Funding rate processes \( F_t \)
  - Signed imbalance or directional sequences

- Operator outputs may be:
  - Scalar state variables
  - Vector states (if operating on bucketed structures)
  - Latent model states (e.g., Kalman, Hawkes-type estimators)

- The final feature value assigned to a bar is the **snapshot of the operator state at bar close**.

Structural Data → Continuous Layer C Process → Bar Close Snapshot → Feature Matrix



# Layer C × Structural Data Features — Provisional Parity Matrix (Revised, Alphabetical)

Legend:
✔ = Natural / Primary Input
○ = Possible / Derived Use
✘ = Not Applicable

| Layer C Operator | Trade Ticks | Liquidation Ticks | Spread (Scaled) | Visible Liquidity | Withdrawal | Provision | OI Level | OI Change | Funding |
|---|---|---|---|---|---|---|---|---|---|
| Absorption State Score | ✔ | ○ | ✘ | ✔ | ✔ | ✔ | ✘ | ✘ | ✘ |
| Asymmetry Index | ✔ | ✔ | ○ | ✔ | ✔ | ✔ | ○ | ✔ | ○ |
| Burstiness Index | ✔ | ✔ | ✔ | ✔ | ✔ | ✔ | ○ | ✔ | ○ |
| CUSUM (BDE) | ✔ | ✔ | ✔ | ✔ | ✔ | ✔ | ○ | ✔ | ○ |
| Exhaustion Indicator | ✔ | ✔ | ○ | ✔ | ✔ | ✔ | ○ | ✔ | ○ |
| Impact Coefficient (Hasbrouck λ) | ✔ | ○ | ✘ | ✘ | ✘ | ✘ | ✘ | ✘ | ✘ |
| Impact Coefficient (Kyle λ) | ✔ | ○ | ✘ | ✘ | ✘ | ✘ | ✘ | ✘ | ✘ |
| Intensity Estimator (Hawkes-type) | ✔ | ✔ | ○ | ✔ | ✔ | ✔ | ○ | ✔ | ○ |
| Kalman State-Space Filter | ✔ | ✔ | ✔ | ✔ | ✔ | ✔ | ○ | ✔ | ○ |
| Lempel–Ziv Complexity | ✔ | ✔ | ✔ | ✔ | ✔ | ✔ | ✘ | ○ | ✘ |
| Order Book Update / Cancellation Rate | ✘ | ✘ | ○ | ✔ | ✔ | ✔ | ✘ | ✘ | ✘ |
| Order Size Distribution Profile | ✔ | ○ | ✘ | ✘ | ✘ | ✘ | ✘ | ✘ | ✘ |
| Plug-in Entropy | ✔ | ✔ | ✔ | ✔ | ✔ | ✔ | ○ | ✔ | ○ |
| Sequential CUSUM (CSW) | ✔ | ○ | ✘ | ✘ | ✘ | ✘ | ✘ | ✘ | ✘ |
| Serial Correlation (Signed Order Flow) | ✔ | ○ | ✘ | ✘ | ✘ | ✘ | ✘ | ✘ | ✘ |
| Shannon Entropy | ✔ | ✔ | ✔ | ✔ | ✔ | ✔ | ○ | ✔ | ○ |
| TWAP Pattern Detection | ✔ | ○ | ✘ | ✘ | ✘ | ✘ | ✘ | ✘ | ✘ |
| Universal Impact Response (λ*) | ✔ | ✔ | ○ | ✔ | ✔ | ✔ | ○ | ✔ | ○ |
| VPIN | ✔ | ○ | ✘ | ✘ | ✘ | ✘ | ✘ | ✘ | ✘ |
| Wald–Wolfowitz Runs Test | ✔ | ✔ | ✔ | ✔ | ✔ | ✔ | ○ | ✔ | ○ |
| GARCH(1,1) Conditional Variance | ✔ | ✘ | ○ | ✘ | ✘ | ✘ | ✘ | ✘ | ✘ |
| GJR-GARCH(1,1) (Asymmetric Volatility) | ✔ | ✘ | ○ | ✘ | ✘ | ✘ | ✘ | ✘ | ✘ |
| Realized-GARCH | ✔ | ✘ | ○ | ✘ | ✘ | ✘ | ✘ | ✘ | ✘ |
| Time-Synchronized EWMA Volatility | ✔ | ✘ | ○ | ✘ | ✘ | ✘ | ✘ | ✘ | ✘ |



