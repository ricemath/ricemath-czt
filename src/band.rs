//! The fractional Fourier transform, the spectrum at any band and batches.

use crate::{Complex, Error, Float, czt, czt_scratch_len};

/// The fractional Fourier transform of Bailey and Swarztrauber (1991):
/// `out[k] = sum over j of x[j] e^(-2 pi i j k alpha)`.
///
/// This is not the optics transform of the same name. For `alpha = 1/n` and `n` inputs it is the
/// discrete Fourier transform. `alpha` is from -1 to 1. It is [`czt`] with `start = 0` and
/// `step = alpha`, so the scratch rule and the errors are those of [`czt`].
///
/// # Errors
/// As [`czt`]. A bad `alpha` is reported with the name `step`. `out` is then unchanged.
///
/// # Examples
/// ```
/// use ricemath_czt::{Complex, czt_scratch_len, frft};
/// let x = [Complex::new(1.0, 0.0), Complex::new(1.0, 0.0)];
/// let mut out = [Complex::new(0.0, 0.0); 2];
/// let mut scratch = [Complex::new(0.0, 0.0); 8];
/// assert_eq!(czt_scratch_len(2, 2), Some(8));
/// frft(&x, 0.5, &mut out, &mut scratch)?;
/// assert!((out[0].re - 2.0_f64).abs() < 1e-12);
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
pub fn frft<T: Float>(
    x: &[Complex<T>],
    alpha: T,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    czt(x, T::ZERO, alpha, out, scratch)
}

/// The inverse of [`frft`] for `alpha = 1/n`, where `n = x.len()` and `out.len() = n`.
///
/// It uses the conjugate kernel and the factor `1/n`.
///
/// # Errors
/// [`Error::InvalidInput`] names `alpha` when it is not `1/n`. [`Error::Length`] names `out` when its
/// length is not `x.len()`. Other errors are those of [`czt`]. `out` is then unchanged.
///
/// # Examples
/// ```
/// use ricemath_czt::{Complex, frft, frft_inverse};
/// let x = [Complex::new(1.0, 2.0), Complex::new(-3.0, 0.5)];
/// let mut y = [Complex::new(0.0, 0.0); 2];
/// let mut z = [Complex::new(0.0, 0.0); 2];
/// let mut scratch = [Complex::new(0.0, 0.0); 8];
/// frft(&x, 0.5, &mut y, &mut scratch)?;
/// frft_inverse(&y, 0.5, &mut z, &mut scratch)?;
/// assert!((z[1].re + 3.0_f64).abs() < 1e-12);
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
pub fn frft_inverse<T: Float>(
    x: &[Complex<T>],
    alpha: T,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    if out.len() != x.len() {
        return Err(Error::Length {
            name: "out",
            expected: x.len(),
            found: out.len(),
        });
    }
    let n = x.len().max(1);
    let n_float = (0..usize::BITS).rev().fold(0.0, |v, b| {
        v * 2.0 + f64::from(u8::from(n & (1_usize << b) != 0))
    });
    if alpha != T::from_f64(1.0 / n_float) {
        return Err(Error::InvalidInput {
            name: "alpha",
            reason: "must be 1/n for the inverse",
        });
    }
    czt(x, T::ZERO, -alpha, out, scratch)?;
    for v in out.iter_mut() {
        *v = Complex::new(v.re * alpha, v.im * alpha);
    }
    Ok(())
}

/// The discrete-time Fourier transform of complex samples at equally spaced frequencies:
/// `out[k] = sum over j of x[j] e^(-2 pi i j (start + k step))`, with the frequency in cycles per sample.
///
/// This is [`czt`] with the same rules, errors and scratch length.
///
/// # Errors
/// As [`czt`]. `out` is then unchanged.
///
/// # Examples
/// ```
/// use ricemath_czt::{Complex, dtft_band};
/// let x = [Complex::new(1.0, 0.0), Complex::new(1.0, 0.0)];
/// let mut out = [Complex::new(0.0, 0.0); 2];
/// let mut scratch = [Complex::new(0.0, 0.0); 8];
/// dtft_band(&x, 0.0, 0.5, &mut out, &mut scratch)?;
/// assert!((out[0].re - 2.0_f64).abs() < 1e-12);
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
pub fn dtft_band<T: Float>(
    x: &[Complex<T>],
    start: T,
    step: T,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    czt(x, start, step, out, scratch)
}

/// The same as [`dtft_band`] for real samples.
///
/// `scratch` needs `x.len()` plus [`czt_scratch_len`]`(x.len(), out.len())` items for a nonempty `out`.
///
/// # Errors
/// As [`czt`]; [`Error::Length`] names `scratch` when it is too short. `out` is then unchanged.
///
/// # Examples
/// ```
/// use ricemath_czt::{Complex, dtft_band_real};
/// let mut out = [Complex::new(0.0, 0.0); 2];
/// let mut scratch = [Complex::new(0.0, 0.0); 10];
/// dtft_band_real(&[1.0, 1.0], 0.0, 0.5, &mut out, &mut scratch)?;
/// assert!((out[0].re - 2.0_f64).abs() < 1e-12);
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
pub fn dtft_band_real<T: Float>(
    x: &[T],
    start: T,
    step: T,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    if !x.iter().all(|v| v.is_finite()) {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        });
    }
    let work = czt_scratch_len(x.len(), out.len()).unwrap_or(0);
    let total = x.len().checked_add(work).ok_or(Error::Overflow {
        function: "dtft_band_real",
    })?;
    if scratch.len() < total {
        return Err(Error::Length {
            name: "scratch",
            expected: total,
            found: scratch.len(),
        });
    }
    let (input, rest) = scratch.split_at_mut(x.len());
    for (slot, &v) in input.iter_mut().zip(x) {
        *slot = Complex::new(v, T::ZERO);
    }
    czt(input, start, step, out, rest)
}

/// Many signals of length `n`, one after the other in `x`. Row `r` of `out` (length `m`) is
/// [`czt`] of row `r` of `x`, with the same bits. All rows use one `scratch`.
///
/// `x.len()` is a multiple of `n`, and `out.len()` is `m` times the number of rows.
/// `scratch` needs [`czt_scratch_len`]`(n, m)` items.
///
/// # Errors
/// [`Error::Length`] names `x` or `out` for a wrong length. Other errors are those of [`czt`].
/// A bad argument is found on the first row, before any output is written.
///
/// # Examples
/// ```
/// use ricemath_czt::{Complex, czt_batch};
/// let x = [Complex::new(1.0, 0.0); 4];
/// let mut out = [Complex::new(0.0, 0.0); 4];
/// let mut scratch = [Complex::new(0.0, 0.0); 8];
/// czt_batch(&x, 2, 0.0, 0.5, &mut out, 2, &mut scratch)?;
/// assert!((out[2].re - 2.0_f64).abs() < 1e-12);
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
pub fn czt_batch<T: Float>(
    x: &[Complex<T>],
    n: usize,
    start: T,
    step: T,
    out: &mut [Complex<T>],
    m: usize,
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    if n == 0 || x.len() % n != 0 {
        return Err(Error::Length {
            name: "x",
            expected: n.max(1),
            found: x.len(),
        });
    }
    let rows = x.len() / n;
    let wanted = rows.checked_mul(m).ok_or(Error::Overflow {
        function: "czt_batch",
    })?;
    if out.len() != wanted || m == 0 {
        return Err(Error::Length {
            name: "out",
            expected: wanted.max(1),
            found: out.len(),
        });
    }
    for (row, slot) in x.chunks_exact(n).zip(out.chunks_exact_mut(m)) {
        czt(row, start, step, slot, scratch)?;
    }
    Ok(())
}
