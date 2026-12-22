//! Transforms with the standard uncertainty of each output.
//!
//! Each transform is linear: `y = A x`. The errors of two samples are independent, so the variances
//! are exact: `var(y_k) = sum over j of (A_kj std_dev_j)^2`. The squares of the kernel are a chirp
//! transform with twice the start and twice the step, so the cost stays `O(n log n)`.
//!
//! `std_dev` holds one standard uncertainty for each sample, or one value for all samples, in the
//! unit of the sample. For complex samples the real part of a `std_dev` item is for the real part of
//! the sample, and the imaginary part is for the imaginary part.

use crate::{
    Complex, Error, Float, czt, czt_scratch_len, dtft_band, dtft_band_real, frft, zoom_fft,
};

/// The uncertainty of one complex output: the variance of the real part, the variance of the
/// imaginary part and their covariance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Uncertainty<T> {
    /// The variance of the real part.
    pub var_re: T,
    /// The variance of the imaginary part.
    pub var_im: T,
    /// The covariance of the real and the imaginary part.
    pub cov: T,
}

impl<T: Float> Uncertainty<T> {
    /// Zero variances and zero covariance.
    pub const ZERO: Self = Self {
        var_re: T::ZERO,
        var_im: T::ZERO,
        cov: T::ZERO,
    };
}

/// The standard uncertainty of the amplitude and of the phase (in radians) of the output `y`.
///
/// `amplitude = (re^2 var_re + im^2 var_im + 2 re im cov) / r^2` and
/// `phase = (im^2 var_re + re^2 var_im - 2 re im cov) / r^2`, both as variances, where `r^2 = re^2 + im^2`.
/// This is the first derivative rule.
///
/// # Errors
/// [`Error::InvalidInput`] names `y` when `y` is zero within its uncertainty
/// (`r^2 <= var_re + var_im`): the phase has no meaning there.
///
/// # Examples
/// ```
/// use ricemath_czt::{Complex, Uncertainty, amplitude_phase_std};
/// let u = Uncertainty { var_re: 0.01, var_im: 0.04, cov: 0.0 };
/// let (a, p) = amplitude_phase_std(Complex::new(2.0, 0.0), u)?;
/// assert!((a - 0.1_f64).abs() < 1e-12);
/// assert!((p - 0.1_f64).abs() < 1e-12);
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
pub fn amplitude_phase_std<T: Float>(y: Complex<T>, u: Uncertainty<T>) -> Result<(T, T), Error> {
    let (a, b) = (y.re.to_f64(), y.im.to_f64());
    let (vr, vi, c) = (u.var_re.to_f64(), u.var_im.to_f64(), u.cov.to_f64());
    let r2 = a * a + b * b;
    if r2.partial_cmp(&(vr + vi)) != Some(core::cmp::Ordering::Greater) || !r2.is_finite() {
        return Err(Error::InvalidInput {
            name: "y",
            reason: "is zero within its uncertainty",
        });
    }
    let amp = (a * a * vr + b * b * vi + 2.0 * a * b * c) / r2;
    let phase = (b * b * vr + a * a * vi - 2.0 * a * b * c) / r2;
    Ok((
        T::from_f64(libm::sqrt(amp.max(0.0))),
        T::from_f64(libm::sqrt(phase.max(0.0))),
    ))
}

/// The value of `std_dev` for sample `j`: one value for all samples, or one for each.
fn pick<V: Copy>(values: &[V], j: usize, fallback: V) -> V {
    values
        .get(if values.len() == 1 { 0 } else { j })
        .copied()
        .unwrap_or(fallback)
}

fn bad_std_dev() -> Error {
    Error::InvalidInput {
        name: "std_dev",
        reason: "must be finite and not negative",
    }
}

/// Check the length and the values of a real `std_dev`.
fn check_real<T: Float>(sd: &[T], n: usize) -> Result<(), Error> {
    if sd.len() != n && sd.len() != 1 {
        return Err(Error::Length {
            name: "std_dev",
            expected: n,
            found: sd.len(),
        });
    }
    if sd.iter().all(|v| v.is_finite() && *v >= T::ZERO) {
        Ok(())
    } else {
        Err(bad_std_dev())
    }
}

/// Check the length and the values of a complex `std_dev`.
fn check_complex<T: Float>(sd: &[Complex<T>], n: usize) -> Result<(), Error> {
    if sd.len() != n && sd.len() != 1 {
        return Err(Error::Length {
            name: "std_dev",
            expected: n,
            found: sd.len(),
        });
    }
    let good = |v: T| v.is_finite() && v >= T::ZERO;
    if sd.iter().all(|v| good(v.re) && good(v.im)) {
        Ok(())
    } else {
        Err(bad_std_dev())
    }
}

/// Wrap a frequency doubled from the range -1..=1 into the range -1..=1: the kernel has period 1.
fn wrap<T: Float>(v: T) -> T {
    let d = v.to_f64() * 2.0;
    T::from_f64(if d > 1.0 {
        d - 1.0
    } else if d < -1.0 {
        d + 1.0
    } else {
        d
    })
}

/// The scratch length of the `_u` functions for `n` samples and `m` outputs:
/// `n + m +` [`czt_scratch_len`]`(n, m)`. It is `None` when it does not fit, or `n` or `m` is 0.
///
/// # Examples
/// ```
/// use ricemath_czt::czt_u_scratch_len;
/// assert_eq!(czt_u_scratch_len(5, 4), Some(25));
/// ```
#[must_use]
pub fn czt_u_scratch_len(n: usize, m: usize) -> Option<usize> {
    czt_scratch_len(n, m)?.checked_add(n)?.checked_add(m)
}

/// The variances for a transform with the start `start` and the step `step`.
/// `scratch` has `n + m +` the length of the chirp scratch; `sd_re` and `sd_im` give the
/// standard uncertainty of sample `j`. The arguments are already checked.
fn variances<T: Float>(
    n: usize,
    sd_re: impl Fn(usize) -> T,
    sd_im: impl Fn(usize) -> T,
    start: T,
    step: T,
    var: &mut [Uncertainty<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let m = var.len();
    let (input, rest) = scratch.split_at_mut(n);
    let (q, work) = rest.split_at_mut(m);
    let (s2, t2) = (wrap(start), wrap(step));
    let (mut sum_re, mut sum_im) = (0.0_f64, 0.0_f64);
    for (j, slot) in input.iter_mut().enumerate() {
        let r = sd_re(j).to_f64();
        *slot = Complex::new(T::from_f64(r * r), T::ZERO);
        sum_re += r * r;
        let i = sd_im(j).to_f64();
        sum_im += i * i;
    }
    czt(input, s2, t2, q, work)?;
    for (u, v) in var.iter_mut().zip(q.iter()) {
        u.var_re = v.re;
        u.var_im = v.im;
    }
    for (j, slot) in input.iter_mut().enumerate() {
        let i = sd_im(j).to_f64();
        *slot = Complex::new(T::from_f64(i * i), T::ZERO);
    }
    czt(input, s2, t2, q, work)?;
    let base = f64::midpoint(sum_re, sum_im);
    for (u, v) in var.iter_mut().zip(q.iter()) {
        let (qr_re, qr_im) = (u.var_re.to_f64(), u.var_im.to_f64());
        let d = (qr_re - v.re.to_f64()) / 2.0;
        *u = Uncertainty {
            var_re: T::from_f64((base + d).max(0.0)),
            var_im: T::from_f64((base - d).max(0.0)),
            cov: T::from_f64((qr_im - v.im.to_f64()) / 2.0),
        };
    }
    Ok(())
}

/// Check the common arguments of a `_u` function before anything is written.
fn check_sizes<T: Float>(
    n: usize,
    out: usize,
    var: usize,
    scratch: &[Complex<T>],
    name: &'static str,
) -> Result<(), Error> {
    if var != out {
        return Err(Error::Length {
            name: "var",
            expected: out,
            found: var,
        });
    }
    if n == 0 || out == 0 {
        return Ok(());
    }
    let total = czt_u_scratch_len(n, out).ok_or(Error::Overflow { function: name })?;
    if scratch.len() < total {
        return Err(Error::Length {
            name: "scratch",
            expected: total,
            found: scratch.len(),
        });
    }
    Ok(())
}

/// [`czt`] with the uncertainty of each output. `out` has the same bits as the output of [`czt`].
/// `var[k]` is the [`Uncertainty`] of `out[k]`; `var.len()` is `out.len()`.
/// `scratch` needs [`czt_u_scratch_len`]`(x.len(), out.len())` items.
///
/// # Errors
/// As [`czt`]. [`Error::InvalidInput`] names `std_dev` when a value is not finite or is negative;
/// [`Error::Length`] names `std_dev` when its length is not `x.len()` or 1, and `var` or `scratch`
/// for a wrong length. `out` and `var` are then unchanged.
///
/// # Examples
/// ```
/// use ricemath_czt::{Complex, Uncertainty, czt_u, czt_u_scratch_len};
/// let x = [Complex::new(1.0, 0.0), Complex::new(1.0, 0.0)];
/// let mut out = [Complex::new(0.0, 0.0); 2];
/// let mut var = [Uncertainty::ZERO; 2];
/// let mut scratch = vec![Complex::new(0.0, 0.0); czt_u_scratch_len(2, 2).unwrap()];
/// czt_u(&x, &[Complex::new(0.1, 0.0)], 0.0, 0.5, &mut out, &mut var, &mut scratch)?;
/// assert!((var[0].var_re - 0.02_f64).abs() < 1e-12);
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
pub fn czt_u<T: Float>(
    x: &[Complex<T>],
    std_dev: &[Complex<T>],
    start: T,
    step: T,
    out: &mut [Complex<T>],
    var: &mut [Uncertainty<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    check_complex(std_dev, x.len())?;
    check_sizes(x.len(), out.len(), var.len(), scratch, "czt_u")?;
    czt(x, start, step, out, scratch)?;
    if out.is_empty() {
        return Ok(());
    }
    variances(
        x.len(),
        |j| pick(std_dev, j, Complex::ZERO).re,
        |j| pick(std_dev, j, Complex::ZERO).im,
        start,
        step,
        var,
        scratch,
    )
}

/// [`frft`] with the uncertainty of each output. Rules as [`czt_u`], with `start = 0` and `step = alpha`.
///
/// # Errors
/// As [`czt_u`].
///
/// # Examples
/// ```
/// use ricemath_czt::{Complex, Uncertainty, czt_u_scratch_len, frft_u};
/// let x = [Complex::new(1.0, 0.0), Complex::new(1.0, 0.0)];
/// let mut out = [Complex::new(0.0, 0.0); 2];
/// let mut var = [Uncertainty::ZERO; 2];
/// let mut scratch = vec![Complex::new(0.0, 0.0); czt_u_scratch_len(2, 2).unwrap()];
/// frft_u(&x, &[Complex::new(0.0, 0.0)], 0.5, &mut out, &mut var, &mut scratch)?;
/// assert_eq!(var[1].var_re, 0.0);
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
pub fn frft_u<T: Float>(
    x: &[Complex<T>],
    std_dev: &[Complex<T>],
    alpha: T,
    out: &mut [Complex<T>],
    var: &mut [Uncertainty<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    check_complex(std_dev, x.len())?;
    check_sizes(x.len(), out.len(), var.len(), scratch, "frft_u")?;
    frft(x, alpha, out, scratch)?;
    if out.is_empty() {
        return Ok(());
    }
    variances(
        x.len(),
        |j| pick(std_dev, j, Complex::ZERO).re,
        |j| pick(std_dev, j, Complex::ZERO).im,
        T::ZERO,
        alpha,
        var,
        scratch,
    )
}

/// [`dtft_band`] with the uncertainty of each output. Rules as [`czt_u`].
///
/// # Errors
/// As [`czt_u`].
///
/// # Examples
/// ```
/// use ricemath_czt::{Complex, Uncertainty, czt_u_scratch_len, dtft_band_u};
/// let x = [Complex::new(1.0, 0.0), Complex::new(1.0, 0.0)];
/// let mut out = [Complex::new(0.0, 0.0); 2];
/// let mut var = [Uncertainty::ZERO; 2];
/// let mut scratch = vec![Complex::new(0.0, 0.0); czt_u_scratch_len(2, 2).unwrap()];
/// dtft_band_u(&x, &[Complex::new(0.1, 0.1)], 0.0, 0.5, &mut out, &mut var, &mut scratch)?;
/// assert!((var[0].var_im - 0.02_f64).abs() < 1e-12);
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
pub fn dtft_band_u<T: Float>(
    x: &[Complex<T>],
    std_dev: &[Complex<T>],
    start: T,
    step: T,
    out: &mut [Complex<T>],
    var: &mut [Uncertainty<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    check_complex(std_dev, x.len())?;
    check_sizes(x.len(), out.len(), var.len(), scratch, "dtft_band_u")?;
    dtft_band(x, start, step, out, scratch)?;
    if out.is_empty() {
        return Ok(());
    }
    variances(
        x.len(),
        |j| pick(std_dev, j, Complex::ZERO).re,
        |j| pick(std_dev, j, Complex::ZERO).im,
        start,
        step,
        var,
        scratch,
    )
}

/// [`dtft_band_real`] with the uncertainty of each output. `std_dev` is real. Rules as [`czt_u`].
///
/// # Errors
/// As [`czt_u`].
///
/// # Examples
/// ```
/// use ricemath_czt::{Complex, Uncertainty, czt_u_scratch_len, dtft_band_real_u};
/// let mut out = [Complex::new(0.0, 0.0); 2];
/// let mut var = [Uncertainty::ZERO; 2];
/// let mut scratch = vec![Complex::new(0.0, 0.0); czt_u_scratch_len(2, 2).unwrap()];
/// dtft_band_real_u(&[1.0, 1.0], &[0.1], 0.0, 0.5, &mut out, &mut var, &mut scratch)?;
/// assert!((var[0].var_re - 0.02_f64).abs() < 1e-12);
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
pub fn dtft_band_real_u<T: Float>(
    x: &[T],
    std_dev: &[T],
    start: T,
    step: T,
    out: &mut [Complex<T>],
    var: &mut [Uncertainty<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    check_real(std_dev, x.len())?;
    check_sizes(x.len(), out.len(), var.len(), scratch, "dtft_band_real_u")?;
    dtft_band_real(x, start, step, out, scratch)?;
    if out.is_empty() {
        return Ok(());
    }
    variances(
        x.len(),
        |j| pick(std_dev, j, T::ZERO),
        |_| T::ZERO,
        start,
        step,
        var,
        scratch,
    )
}

/// [`zoom_fft`] with the uncertainty of each output. `std_dev` is real. Rules as [`czt_u`].
///
/// # Errors
/// As [`zoom_fft`] and [`czt_u`].
///
/// # Examples
/// ```
/// use ricemath_czt::{Complex, Uncertainty, czt_u_scratch_len, zoom_fft_u};
/// let mut out = [Complex::new(0.0, 0.0); 3];
/// let mut var = [Uncertainty::ZERO; 3];
/// let mut scratch = vec![Complex::new(0.0, 0.0); czt_u_scratch_len(2, 3).unwrap()];
/// zoom_fft_u(&[1.0, 0.0], &[0.1], 1.0, 3.0, 8.0, true, &mut out, &mut var, &mut scratch)?;
/// assert!((var[0].var_re + var[0].var_im - 0.01_f64).abs() < 1e-12);
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
#[expect(
    clippy::too_many_arguments,
    reason = "the arguments of zoom_fft, plus std_dev and var"
)]
pub fn zoom_fft_u<T: Float>(
    x: &[T],
    std_dev: &[T],
    low: T,
    high: T,
    rate: T,
    include_high: bool,
    out: &mut [Complex<T>],
    var: &mut [Uncertainty<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    check_real(std_dev, x.len())?;
    check_sizes(x.len(), out.len(), var.len(), scratch, "zoom_fft_u")?;
    zoom_fft(x, low, high, rate, include_high, out, scratch)?;
    if out.is_empty() {
        return Ok(());
    }
    // The same start and step as `zoom_fft` uses.
    let divisor = if include_high {
        out.len().saturating_sub(1).max(1)
    } else {
        out.len()
    };
    let divisor = (0..usize::BITS).rev().fold(0.0, |v, b| {
        v * 2.0 + f64::from(u8::from(divisor & (1_usize << b) != 0))
    });
    let start = T::from_f64(low.to_f64() / rate.to_f64());
    let step = T::from_f64(((high.to_f64() - low.to_f64()) / rate.to_f64()) / divisor);
    variances(
        x.len(),
        |j| pick(std_dev, j, T::ZERO),
        |_| T::ZERO,
        start,
        step,
        var,
        scratch,
    )
}
