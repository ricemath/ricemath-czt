//! Exact propagation for independent sample components through Fourier sums.
use crate::{Complex, Error, Float, Sample, czt, czt_scratch_len, dtft_band, frft, zoom_fft};

/// The exact component variances and covariance of a complex linear output.
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Variance<T> {
    /// Variance of the real part, in squared sample units.
    pub re: T,
    /// Variance of the imaginary part, in squared sample units.
    pub im: T,
    /// Covariance of the real and imaginary parts.
    pub cov: T,
}

/// Check uncertainty and buffer rules before a value transform writes output.
fn check<T: Float, S: Sample<T>>(
    n: usize,
    std_dev: &[S],
    m: usize,
    variance: &[Variance<T>],
    scratch: &[Complex<T>],
) -> Result<(), Error> {
    if std_dev.len() != 1 && std_dev.len() != n {
        return Err(Error::Length {
            name: "std_dev",
            expected: n,
            found: std_dev.len(),
        });
    }
    for &s in std_dev {
        let s = s.as_complex();
        if !s.re.is_finite() || !s.im.is_finite() || s.re < T::ZERO || s.im < T::ZERO {
            return Err(Error::InvalidInput {
                name: "std_dev",
                reason: "must be finite and nonnegative",
            });
        }
    }
    if variance.len() != m {
        return Err(Error::Length {
            name: "variance",
            expected: m,
            found: variance.len(),
        });
    }
    if m == 0 || n == 0 {
        return Ok(());
    }
    let total = czt_scratch_len(n, m)
        .and_then(|v| v.checked_add(n))
        .and_then(|v| v.checked_add(m))
        .ok_or(Error::Overflow {
            function: "uncertainty",
        })?;
    if scratch.len() < total {
        return Err(Error::Length {
            name: "scratch",
            expected: total,
            found: scratch.len(),
        });
    }
    Ok(())
}

/// Use squared kernels: sum variances and transform the component difference.
fn propagate<T: Float, S: Sample<T>>(
    n: usize,
    std_dev: &[S],
    start: T,
    step: T,
    variance: &mut [Variance<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    if variance.is_empty() {
        return Ok(());
    }
    let (input, rest) = scratch.split_at_mut(n);
    let (output, work) = rest.split_at_mut(variance.len());
    let mut sum = T::ZERO;
    for (j, v) in input.iter_mut().enumerate() {
        let s = std_dev
            .get(j)
            .or_else(|| std_dev.first())
            .ok_or(Error::Length {
                name: "std_dev",
                expected: n,
                found: 0,
            })?
            .as_complex();
        let re = s.re * s.re;
        let im = s.im * s.im;
        sum = sum + re + im;
        *v = Complex::new(re - im, T::ZERO);
    }
    let twice = |v: T| T::from_f64((2.0 * v.to_f64()) % 1.0);
    czt(input, twice(start), twice(step), output, work)?;
    let half = T::from_f64(0.5);
    let nonnegative = |v| if v < T::ZERO { T::ZERO } else { v };
    for (v, c) in variance.iter_mut().zip(output) {
        *v = Variance {
            re: nonnegative((sum + c.re) * half),
            im: nonnegative((sum - c.re) * half),
            cov: c.im * half,
        };
    }
    Ok(())
}

/// Compute [`czt`] and its exact variances for independent sample components.
///
/// `std_dev` has one complex pair per sample, or one pair for all samples.
/// Each pair gives the real and imaginary standard uncertainties.
/// All sample components are independent. Values have the same bits as [`czt`].
/// Scratch needs `n + m + czt_scratch_len(n, m)` complex items.
/// The squared kernel uses a second CZT at twice the frequency, in `O((n+m) log(n+m))` time.
///
/// `start` and `step` are in cycles per sample.
/// Standard uncertainties use the sample unit. Variances and covariance use
/// squared sample units. For f32, variance arithmetic uses f32; for f64 it uses f64.
/// Doubled frequencies are reduced in f64 and rounded to the caller's type.
/// Value arithmetic follows the function without `_u`. No fitted coefficients are used.
/// For nonempty output, scratch needs `n + m + czt_scratch_len(n, m)` complex
/// items, where `n = x.len()` and `m` is the value output length.
/// An error during variance propagation can follow a successful value transform;
/// values may then have changed. The unchanged rule covers input errors only.
///
/// # How it fits
/// Use this function when each sample has a known [standard uncertainty](https://en.wikipedia.org/wiki/Standard_deviation).
/// The values are those of [`czt`]. The `variance` output tells you how much each value can vary.
/// [`amplitude_phase_u`] turns a value and its variance into an amplitude and a phase with their uncertainties.
/// The method is [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) for a linear sum.
///
/// # Errors
/// The rules of [`czt`] apply. Negative, nonfinite or wrongly sized uncertainties
/// name `std_dev`. A wrong variance length names `variance`. Output is unchanged on input error.
///
/// # Examples
/// ```
/// use ricemath_czt::{Complex, Variance, czt_u};
/// let mut y = [Complex::ZERO];
/// let mut v = [Variance { re: 0.0, im: 0.0, cov: 0.0 }];
/// czt_u(&[Complex::new(2.0, 0.0)], &[Complex::new(0.1, 0.2)], 0.0, 0.1,
///       &mut y, &mut v, &mut [Complex::ZERO; 4])?;
/// assert!((v[0].re - 0.01_f64).abs() < 1e-14);
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
pub fn czt_u<T: Float>(
    x: &[Complex<T>],
    std_dev: &[Complex<T>],
    start: T,
    step: T,
    out: &mut [Complex<T>],
    variance: &mut [Variance<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    check(x.len(), std_dev, out.len(), variance, scratch)?;
    czt(x, start, step, out, scratch)?;
    propagate(x.len(), std_dev, start, step, variance, scratch)
}

/// Compute [`frft`] and exact output variances with the rules of [`czt_u`].
///
/// Values have the same bits as [`frft`]. This is not the optics transform.
///
/// `alpha` is in cycles per sample and output index.
/// Standard uncertainties use the sample unit. Variances and covariance use
/// squared sample units. For f32, variance arithmetic uses f32; for f64 it uses f64.
/// Doubled frequencies are reduced in f64 and rounded to the caller's type.
/// Value arithmetic follows the function without `_u`. No fitted coefficients are used.
/// For nonempty output, scratch needs `n + m + czt_scratch_len(n, m)` complex
/// items, where `n = x.len()` and `m` is the value output length.
/// An error during variance propagation can follow a successful value transform;
/// values may then have changed. The unchanged rule covers input errors only.
///
/// # How it fits
/// This is [`frft`] with uncertainties, as [`czt_u`] is [`czt`] with uncertainties.
///
/// # Errors
/// The rules of [`frft`] and [`czt_u`] apply. Output is unchanged on input error.
///
/// # Examples
/// ```
/// use ricemath_czt::{Complex, Variance, frft_u};
/// let mut y = [Complex::ZERO];
/// let mut v = [Variance { re: 0.0, im: 0.0, cov: 0.0 }];
/// frft_u(&[Complex::new(1.0, 0.0)], &[Complex::ZERO], 0.5, &mut y, &mut v, &mut [Complex::ZERO; 4])?;
/// assert_eq!(v[0].re, 0.0);
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
pub fn frft_u<T: Float>(
    x: &[Complex<T>],
    std_dev: &[Complex<T>],
    alpha: T,
    out: &mut [Complex<T>],
    variance: &mut [Variance<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    check(x.len(), std_dev, out.len(), variance, scratch)?;
    frft(x, alpha, out, scratch)?;
    propagate(x.len(), std_dev, T::ZERO, alpha, variance, scratch)
}

/// Compute [`dtft_band`] and exact variances with the rules of [`czt_u`].
///
/// For real input, `std_dev` contains real values. For complex input it contains
/// pairs. A single item broadcasts. Values have the same bits as [`dtft_band`].
///
/// `start` and `step` are in cycles per sample.
/// Standard uncertainties use the sample unit. Variances and covariance use
/// squared sample units. For f32, variance arithmetic uses f32; for f64 it uses f64.
/// Doubled frequencies are reduced in f64 and rounded to the caller's type.
/// Value arithmetic follows the function without `_u`. No fitted coefficients are used.
/// For nonempty output, scratch needs `n + m + czt_scratch_len(n, m)` complex
/// items, where `n = x.len()` and `m` is the value output length.
/// An error during variance propagation can follow a successful value transform;
/// values may then have changed. The unchanged rule covers input errors only.
///
/// # How it fits
/// This is [`dtft_band`] with uncertainties, as [`czt_u`] is [`czt`] with uncertainties.
///
/// # Errors
/// The rules of [`dtft_band`] and [`czt_u`] apply. Output is unchanged on input error.
///
/// # Examples
/// ```
/// use ricemath_czt::{Complex, Variance, dtft_band_u};
/// let mut y = [Complex::ZERO];
/// let mut v = [Variance { re: 0.0, im: 0.0, cov: 0.0 }];
/// dtft_band_u(&[1.0], &[0.1], 0.0, 0.1, &mut y, &mut v, &mut [Complex::ZERO; 4])?;
/// assert!((v[0].re - 0.01_f64).abs() < 1e-14);
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
pub fn dtft_band_u<T: Float, S: Sample<T>>(
    x: &[S],
    std_dev: &[S],
    start: T,
    step: T,
    out: &mut [Complex<T>],
    variance: &mut [Variance<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    check(x.len(), std_dev, out.len(), variance, scratch)?;
    dtft_band(x, start, step, out, scratch)?;
    propagate(x.len(), std_dev, start, step, variance, scratch)
}

/// Compute [`zoom_fft`] and exact variances for independent real samples.
///
/// `output` is the pair `(values, variances)`. `std_dev` is one nonnegative
/// finite value per sample, or one for all samples. Scratch follows [`czt_u`].
/// Values have the same bits as [`zoom_fft`].
///
/// `low`, `high` and `rate` use the same frequency unit.
/// Standard uncertainties use the sample unit. Variances and covariance use
/// squared sample units. For f32, variance arithmetic uses f32; for f64 it uses f64.
/// Doubled frequencies are reduced in f64 and rounded to the caller's type.
/// Value arithmetic follows the function without `_u`. No fitted coefficients are used.
/// For nonempty output, scratch needs `n + m + czt_scratch_len(n, m)` complex
/// items, where `n = x.len()` and `m` is the value output length.
/// An error during variance propagation can follow a successful value transform;
/// values may then have changed. The unchanged rule covers input errors only.
///
/// # How it fits
/// This is [`zoom_fft`] with uncertainties, as [`czt_u`] is [`czt`] with uncertainties.
///
/// # Errors
/// The rules of [`zoom_fft`] and [`czt_u`] apply. Output is unchanged on input error.
///
/// # Examples
/// ```
/// use ricemath_czt::{Complex, Variance, zoom_fft_u};
/// let mut y = [Complex::ZERO];
/// let mut v = [Variance { re: 0.0, im: 0.0, cov: 0.0 }];
/// zoom_fft_u(&[1.0], &[0.1], 0.0, 1.0, 2.0, false, (&mut y, &mut v), &mut [Complex::ZERO; 4])?;
/// assert!((v[0].re - 0.01_f64).abs() < 1e-14);
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
pub fn zoom_fft_u<T: Float>(
    x: &[T],
    std_dev: &[T],
    low: T,
    high: T,
    rate: T,
    include_high: bool,
    output: (&mut [Complex<T>], &mut [Variance<T>]),
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let (out, variance) = output;
    check(x.len(), std_dev, out.len(), variance, scratch)?;
    zoom_fft(x, low, high, rate, include_high, out, scratch)?;
    let intervals = if include_high {
        out.len().saturating_sub(1)
    } else {
        out.len()
    }
    .max(1);
    let start = T::from_f64(low.to_f64() / rate.to_f64());
    let step = T::from_f64(
        ((high.to_f64() - low.to_f64()) / rate.to_f64()) / crate::band::count(intervals),
    );
    propagate(x.len(), std_dev, start, step, variance, scratch)
}

/// Turn the uncertainty of one complex output value into an uncertainty of its amplitude and of its phase, by first derivatives.
///
/// Phase uncertainty is in radians. The returned pair is `(amplitude, phase)`.
/// Unlike the linear transform variances, this estimate is a first-order approximation.
///
/// Amplitude uncertainty uses the sample unit. Variances and covariance must
/// be finite, with nonnegative component variances and
/// `abs(cov) <= sqrt(variance.re) * sqrt(variance.im)`.
/// The value must be finite and have amplitude greater than
/// `sqrt(variance.re + variance.im)`. No scratch is needed.
/// For f32 and f64 inputs, computation uses f64; each returned result is
/// rounded once to the caller's type. No published fitted coefficients are used.
///
/// # How it fits
/// Take `value` and `variance` from one output item of [`czt_u`], [`frft_u`], [`dtft_band_u`] or [`zoom_fft_u`].
/// The method is a first-order [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
/// Nonfinite values name `value`; invalid covariance matrices name `variance`.
/// If squared amplitude is no greater than the total component variance,
/// the error names `value`: the output is zero within its uncertainty.
///
/// # References
///
/// Method: section `amplitude_phase_u` of `docs/methods/uncertainty.md`. Kind: derived.
///
/// # Examples
/// ```
/// use ricemath_czt::{Complex, Variance, amplitude_phase_u};
/// let (a, p) = amplitude_phase_u(Complex::new(10.0, 0.0), Variance { re: 0.01, im: 0.04, cov: 0.0 })?;
/// assert!((a - 0.1_f64).abs() < 1e-14);
/// assert!((p - 0.02).abs() < 1e-14);
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
pub fn amplitude_phase_u<T: Float>(
    value: Complex<T>,
    variance: Variance<T>,
) -> Result<(T, T), Error> {
    let (re, im) = (value.re.to_f64(), value.im.to_f64());
    let (vr, vi, cov) = (
        variance.re.to_f64(),
        variance.im.to_f64(),
        variance.cov.to_f64(),
    );
    if !re.is_finite() || !im.is_finite() {
        return Err(Error::InvalidInput {
            name: "value",
            reason: "must be finite",
        });
    }
    if !vr.is_finite()
        || !vi.is_finite()
        || !cov.is_finite()
        || vr < 0.0
        || vi < 0.0
        || cov.abs() > libm::sqrt(vr) * libm::sqrt(vi)
    {
        return Err(Error::InvalidInput {
            name: "variance",
            reason: "must be finite and positive semidefinite",
        });
    }
    let radius = libm::hypot(re, im);
    if radius <= libm::sqrt(vr + vi) {
        return Err(Error::InvalidInput {
            name: "value",
            reason: "is zero within its uncertainty",
        });
    }
    let (a, b) = (re / radius, im / radius);
    let amplitude = (a * a * vr + b * b * vi + 2.0 * a * b * cov).max(0.0);
    let phase = (b * b * vr + a * a * vi - 2.0 * a * b * cov).max(0.0);
    Ok((
        T::from_f64(libm::sqrt(amplitude)),
        T::from_f64(libm::sqrt(phase) / radius),
    ))
}
