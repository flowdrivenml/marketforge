The goal is to explore very large numbers of generated variables **without plotting every variable against price individually**.

Visualization should help compress, organize, navigate, compare, and discover patterns in high-dimensional data.

---

## Core Visualization Stack

### Plotly

Primary visualization library.

Use for:

- interactive scatter plots;
- heatmaps;
- distributions;
- multi-panel figures;
- dimensionality-reduction maps;
- parameter surfaces;
- 3D plots;
- parallel-coordinate plots;
- linked selections;
- hover inspection;
- interactive HTML exports.

Create a custom `mlfindgen` Plotly template so all research figures share the same visual style.

Library:

```bash
pip install plotly
```

---

### Dash

Use when several Plotly visualizations need to interact with each other.

Example:

```text
select observations in one chart
        ↓
update another chart
        ↓
update distributions
        ↓
show corresponding time periods
```

Useful for building a local **exploratory research dashboard**.

Library:

```bash
pip install dash
```

---

### Lightweight Charts

Use primarily for detailed financial/time-series inspection and polished presentation.

Best for:

- candlestick/bar visualization;
- zooming through market history;
- markers and annotations;
- displaying selected periods discovered elsewhere;
- polished final examples.

Library:

```bash
pip install lightweight-charts
```

Rule of thumb:

```text
Plotly             → exploration and research
Lightweight Charts → detailed market inspection / presentation
```

---

# Visualization Ideas

## 1. High-Dimensional State Map

Compress many variables into two dimensions and represent every observation as a point.

Use:

```text
PCA
UMAP
t-SNE occasionally
```

Then explore the resulting map interactively.

Useful interactions:

- color points by arbitrary variables;
- color by future outcomes;
- color by time;
- select regions with Plotly lasso;
- inspect selected observations;
- compare selected groups.

Libraries:

```bash
pip install scikit-learn umap-learn
```

Primary visualization:

```text
Plotly scatter
```

---

## 2. Cluster / Regime Visualization

Automatically identify groups in high-dimensional space and visualize them.

Useful libraries:

```bash
pip install hdbscan scikit-learn
```

Possible visualizations:

- cluster-colored UMAP;
- cluster sizes;
- cluster transitions;
- cluster distributions;
- cluster similarity;
- representative observations.

HDBSCAN is especially useful because it does not force every observation into a cluster.

---

## 3. Feature Heatmaps

Instead of displaying dozens of separate lines, display variables as rows and observations as columns.

```text
                time →
feature 1     ░░▒▓████▓▒░░
feature 2     ░▒▒▒▓██▓▒░░░
feature 3     ███▓▒░░░▒▓██
feature 4     ░░░░▒▓████▓▒
...
```

Values can be transformed into:

```text
z-score
robust z-score
percentile
rank
normalized value
```

Use:

```text
Plotly Heatmap
```

---

## 4. Feature Fingerprints

Represent one observation or a selected group as a compact heatmap.

Example concept:

```text
              short   medium   long

group A         ▓       █       ▒
group B         ░       ▒       █
group C         █       ▓       ░
...
```

Useful for comparing:

```text
observation A vs observation B
cluster A vs cluster B
selected region vs rest of dataset
period A vs period B
```

Use:

```text
Plotly Heatmap
```

---

## 5. Historical Analogue Browser

Select one observation and find the closest historical observations in high-dimensional space.

Then visualize:

- nearest matches;
- their historical windows;
- their subsequent paths;
- similarity distances;
- outcome distributions.

Libraries:

```bash
pip install scikit-learn
```

For very large datasets later:

```bash
pip install faiss-cpu
```

Visualization:

```text
Plotly
+
Lightweight Charts
```

---

## 6. Motif Discovery

Search for repeated **sequences** rather than individual observations.

The idea is to discover similar multidimensional patterns occurring at different points in history.

Library:

```bash
pip install stumpy
```

Useful visualizations:

- repeated sequences;
- motif groups;
- similarity scores;
- overlayed occurrences;
- subsequent behavior.

Also search for **discords** — unusual sequences with no close historical analogue.

---

## 7. Event Study Heatmaps

Define interesting events automatically and examine what tends to happen afterward.

Represent results as:

```text
                       future horizon →

event A       ░     ▒     █     ▓     ░
event B       █     █     ▓     ▒     ░
event C       ▒     ░     ░     █     █
...
```

This allows hundreds of variables or events to be compared simultaneously.

Libraries:

```text
Polars / NumPy
Plotly
```

---

## 8. Information-Decay Maps

Visualize how relationships change as the future horizon increases.

```text
                 horizon →

variable A       ███▓▒░
variable B       ░▒▓███
variable C       ██▒░░░
variable D       ░░▒▓██
```

Useful for detecting:

- short-lived effects;
- delayed effects;
- persistent effects;
- horizon-dependent behavior.

Use:

```text
Plotly Heatmap
```

---

## 9. Correlation / Similarity Maps

With many variables, redundancy becomes difficult to understand.

Useful visualizations:

### Correlation heatmap

```text
variables × variables
```

### Hierarchical clustered heatmap

Automatically place similar variables together.

### Dendrogram

Show groups of related variables as a tree.

Libraries:

```bash
pip install scipy
```

Visualization:

```text
Plotly
```

---

## 10. Feature Network

Represent variables as a graph.

```text
node = variable
edge = strong relationship
```

This can reveal families of highly related variables.

Library:

```bash
pip install networkx
```

Visualization options:

```text
Plotly
NetworkX layouts
```

Useful for discovering redundant groups or isolated variables.

---

## 11. Parallel Coordinates

Very useful when exploring many dimensions simultaneously.

Each observation becomes a line crossing multiple axes:

```text
var1    var2    var3    var4    var5    outcome

 │       │       │       │       │        │
 ├───────╲───────┼───────╲───────┼────────┤
 ├────╲───╲──────┼────────╲───────┼────────┤
 └─────╲──────────┼─────────╲──────┼────────┘
```

Especially useful for:

- parameter searches;
- subsets selected from another visualization;
- discovering combinations of conditions.

Use:

```text
Plotly Parallel Coordinates
```

---

## 12. Interaction Surfaces

Explore relationships between two variables simultaneously.

Visualize:

```text
variable A × variable B → result
```

Using:

- heatmaps;
- contour plots;
- 3D surfaces.

Use:

```text
Plotly Heatmap
Plotly Contour
Plotly Surface
```

Excellent for discovering nonlinear interactions.

---

## 13. Parameter Optimization Visualization

For optimization results use:

### Parameter heatmaps

```text
parameter A × parameter B → objective
```

### 3D surfaces

```text
x = parameter A
y = parameter B
z = objective
```

### Parallel coordinates

Show hundreds or thousands of optimization trials.

### Trial-history plots

Show optimization progress.

Libraries:

```bash
pip install optuna plotly
```

Optuna already provides several Plotly-based visualization utilities.

---

## 14. Linked / Cross-Filtered Views

One of the most useful exploratory approaches.

Example:

```text
┌─────────────────────┬──────────────────────┐
│ dimensionality map  │ selected time window │
├─────────────────────┼──────────────────────┤
│ feature heatmap     │ distribution          │
└─────────────────────┴──────────────────────┘
```

Selecting points in one visualization updates all others.

Use:

```text
Plotly
Dash
```

This should eventually become the main exploratory interface.

---

## 15. Counterexample Explorer

When a pattern appears interesting, visualize both:

```text
examples where it worked
examples where it failed
```

Display them side-by-side.

Useful views:

- selected market windows;
- fingerprints;
- distributions;
- nearest successful/failing neighbours.

Libraries:

```text
Plotly
Lightweight Charts
scikit-learn
```

This is particularly useful for avoiding visual confirmation bias.

---

## 16. Distribution Explorer

For any selected group compare distributions using:

- histograms;
- KDE-like density plots;
- ECDF;
- violin plots;
- box plots;
- ridgeline-style plots.

Useful for comparing selected regions of high-dimensional space.

Use:

```text
Plotly
SciPy
```

---

## 17. Time × Feature Activation Raster

Create a huge interactive matrix:

```text
                  time →

variable 001    ░░░░▓███▓░░░░
variable 002    ░▒▓████▒░░░░░
variable 003    ███▒░░░░▒███▓
...
variable 100    ░░▒▒▓▓███▒░░░
```

Allow:

- zooming;
- selecting periods;
- sorting rows;
- clustering rows;
- filtering variables;
- displaying price above it.

Use:

```text
Plotly
Dash
SciPy clustering
```

---

# Recommended Architecture

Keep visualization entirely in Python.

```text
Rust
  ↓
generated datasets
  ↓
Python exploratory layer
  ├── Plotly
  ├── Dash
  ├── Lightweight Charts
  ├── UMAP
  ├── HDBSCAN
  ├── STUMPY
  ├── scikit-learn
  └── NetworkX
```

Suggested visualization module:

```text
python/mlfindgen/visualization/

├── theme.py
├── heatmaps.py
├── distributions.py
├── state_maps.py
├── dimensionality.py
├── clusters.py
├── analogues.py
├── motifs.py
├── networks.py
├── interactions.py
├── optimization.py
└── dashboard.py
```

---

# Visual Style

Create one custom Plotly theme:

```python
import plotly.io as pio

pio.templates["mlfindgen"] = ...
pio.templates.default = "mlfindgen"
```

Use it everywhere so research output has a consistent identity.

The same template should control:

- typography;
- background;
- grid appearance;
- accent palette;
- hover styling;
- legends;
- margins;
- annotations;
- heatmap palettes.

---

# Main Principle

Avoid:

```text
100 variables
×
100 separate price charts
```

Prefer:

```text
100 variables
        ↓
dimensionality maps
heatmaps
clusters
motifs
similarity search
interaction surfaces
networks
linked views
        ↓
interesting subset
        ↓
detailed financial visualization
```

Use **Plotly + Dash for discovery** and **Lightweight Charts for close inspection and polished financial presentation**.