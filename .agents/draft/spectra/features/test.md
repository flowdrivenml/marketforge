# Jupyter Markdown Cell Test (Math + Formatting) ✅

This is a **test Markdown cell** for Jupyter Notebook, including inline math, display equations, matrices, cases, and aligned equations.

---

## 1) Inline formulas

- Euler: $e^{i\pi} + 1 = 0$
- Quadratic roots: $x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}$
- Mean: $\bar{x} = \frac{1}{n}\sum_{i=1}^{n} x_i$

---

## 2) Display equations

$$
\int_{0}^{\infty} e^{-x^2}\,dx = \frac{\sqrt{\pi}}{2}
$$

$$
\sum_{k=1}^{n} k = \frac{n(n+1)}{2}
$$

---

## 3) Aligned equations

$$
\begin{aligned}
(a+b)^2 &= a^2 + 2ab + b^2 \\
(a-b)^2 &= a^2 - 2ab + b^2 \\
(a+b)(a-b) &= a^2 - b^2
\end{aligned}
$$

---

## 4) Matrices and vectors

$$
A =
\begin{bmatrix}
1 & 2 & 3 \\
0 & -1 & 4 \\
5 & 6 & 0
\end{bmatrix}
\quad
\vec{v} =
\begin{bmatrix}
v_1 \\ v_2 \\ v_3
\end{bmatrix}
$$

---

## 5) Piecewise / cases

$$
f(x) =
\begin{cases}
x^2, & x \ge 0 \\
-x, & x < 0
\end{cases}
$$

---

## 6) Limits, derivatives, and gradients

$$
\lim_{x \to 0} \frac{\sin x}{x} = 1
$$

$$
\frac{d}{dx}\left(\ln x\right) = \frac{1}{x}
\qquad
\nabla (x^2 + y^2) =
\begin{bmatrix}
2x \\ 2y
\end{bmatrix}
$$

---

## 7) Probability and statistics

$$
X \sim \mathcal{N}(\mu, \sigma^2)
\qquad
P(A \mid B) = \frac{P(B \mid A)P(A)}{P(B)}
$$

$$
\operatorname{Var}(X) = \mathbb{E}[X^2] - (\mathbb{E}[X])^2
$$

---

## 8) Optimization (argmin/argmax)

$$
\hat{\theta} = \arg\min_{\theta} \sum_{i=1}^{n} (y_i - f_\theta(x_i))^2
$$

---

## 9) Code block + math mention

```python
import numpy as np
x = np.linspace(0, 1, 6)
y = x**2
y
