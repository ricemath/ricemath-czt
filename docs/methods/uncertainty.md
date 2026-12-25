# Methods of src/uncertainty.rs

## amplitude_phase_u

What it calculates: the standard uncertainty of the amplitude and of the phase of one complex value `z = re + i im`, from its variances. Returns `(amplitude, phase)`; the phase uncertainty is in radians.

Equation: let `r = |z|`, `a = re / r`, `b = im / r`, and `vr`, `vi`, `cov` the variances and the covariance.
`sigma_r^2 = a^2 vr + b^2 vi + 2 a b cov` and `sigma_phi^2 = (b^2 vr + a^2 vi - 2 a b cov) / r^2`. The result is `(sigma_r, sigma_phi)`.

Steps that the code does:
1. Compute in `f64`. If `re` or `im` is not finite, return `Error::InvalidInput` named `value`.
2. If a variance is not finite, `vr` or `vi` is negative, or `|cov| > sqrt(vr) sqrt(vi)`, return `Error::InvalidInput` named `variance`.
3. `r = hypot(re, im)`. If `r <= sqrt(vr + vi)`, return `Error::InvalidInput` named `value` (zero within its uncertainty).
4. Compute the two squares above, each at least 0 (a round-off guard), take the square roots, divide the phase by `r`.

There is no iteration. The estimate is of first order: it is not exact.

Derivation: `r = sqrt(re^2 + im^2)` and `phi = atan2(im, re)`. The first partial derivatives are `dr/dre = re / r = a`, `dr/dim = b`, `dphi/dre = -im / r^2 = -b / r`, `dphi/dim = re / r^2 = a / r`. For a function `g(re, im)` with covariance matrix `[[vr, cov], [cov, vi]]`, first-order propagation gives `var g = (dg/dre)^2 vr + (dg/dim)^2 vi + 2 (dg/dre)(dg/dim) cov`. Put in the derivatives of `r` and of `phi` to get the two equations above. The condition on `r` keeps the linear model valid: `z` must be larger than its own spread.

Count note: the file has five public functions. This section covers `amplitude_phase_u`. The four transform variants with variances are open gaps, in `docs/missing-citations.txt`.
