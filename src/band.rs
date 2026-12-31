//! Fractional Fourier sums and bands in cycles per sample.
use crate::{Complex, Error, Float, czt, czt_scratch_len};

/// A real or complex sample of a supported floating-point type.
///
/// Implementations convert samples without changing their component bits.
pub trait Sample<T: Float>: Copy {
    /// Represent the sample as a complex number, with zero imaginary part for real input.
    fn as_complex(self) -> Complex<T>;
}

impl<T: Float> Sample<T> for Complex<T> {
    fn as_complex(self) -> Complex<T> {
        self
    }
}
impl<T: Float> Sample<T> for T {
    fn as_complex(self) -> Complex<T> {
        Complex::new(self, T::ZERO)
    }
}

/// Compute the sum `sum_j x[j] exp(-2 pi i j k alpha)` for any step `alpha`, by the private FFT.
///
/// This is the fractional Fourier sum of Bailey and Swarztrauber.
/// It is not the optics transform. `alpha = 1/n` gives the DFT.
/// The output count need not equal the input count. Scratch follows [`czt`].
///
/// `alpha` is in cycles per sample and output index. Output has the sample unit.
/// For f32 and f64, the arithmetic and phase rules are those of [`czt`].
/// Scratch needs `czt_scratch_len(x.len(), out.len())` complex items for
/// nonempty output. No published fitted coefficients are used.
///
/// # How it fits
/// This is [`czt`] with `start = 0` and `step = alpha`. At `alpha = 1/n` it is the
/// [discrete Fourier transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform).
/// [`frft_inverse`] undoes that case, and [`frft_u`](crate::frft_u) adds uncertainties.
///
/// # Errors
/// The input, output and scratch rules are those of [`czt`].
/// `alpha` must be finite and in `-1..=1`. Output is unchanged on error.
///
/// # References
///
/// Method: section `frft` of `docs/methods/band.md`. Kind: definition.
/// - Bailey and others (1991), The Fractional Fourier Transform and Applications (see-also; not read by the authors of this crate; locator: missing).
///
/// Note: The sum is the definition used here. It is not the optics transform.
///
/// # Examples
/// ```
/// use ricemath_czt::{Complex, frft};
/// let mut y = [Complex::ZERO; 2];
/// frft(&[Complex::new(1.0, 0.0); 2], 0.5, &mut y, &mut [Complex::ZERO; 8])?;
/// assert!((y[0].re - 2.0_f64).abs() < 1e-12);
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
pub fn frft<T: Float>(
    x: &[Complex<T>],
    alpha: T,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    if !(alpha >= -T::ONE && alpha <= T::ONE) {
        return Err(Error::InvalidInput {
            name: "alpha",
            reason: "must be finite and from -1 to 1",
        });
    }
    czt(x, T::ZERO, alpha, out, scratch)
}

/// Invert the fractional sum at `alpha = 1/n`, with a factor of `1/n`.
///
/// Both slices have length `n`. Scratch follows [`czt`]. This is the inverse DFT.
///
/// Output has the sample unit. For f32, `1/n` is computed in f64 and rounded
/// to f32; the transform and final scaling use f32. For f64 they use f64.
/// Scratch needs `czt_scratch_len(n, n)` complex items.
/// No published fitted coefficients are used.
///
/// # How it fits
/// This is the inverse of [`frft`] at `alpha = 1/n`. Both calls use [`czt`]. See also the
/// [inverse discrete Fourier transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform#Inverse_transform).
///
/// # Errors
/// The rules are those of [`czt`]. A different output length names `out`.
/// Output is unchanged on error.
///
/// # References
///
/// Method: section `frft_inverse` of `docs/methods/band.md`. Kind: derived.
/// - Bailey and others (1991), The Fractional Fourier Transform and Applications (see-also; not read by the authors of this crate; locator: missing).
///
/// # Examples
/// ```
/// use ricemath_czt::{Complex, frft_inverse};
/// let mut y = [Complex::ZERO; 2];
/// frft_inverse(&[Complex::new(2.0, 0.0), Complex::ZERO], &mut y, &mut [Complex::ZERO; 8])?;
/// assert!((y[1].re - 1.0_f64).abs() < 1e-12);
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
pub fn frft_inverse<T: Float>(
    x: &[Complex<T>],
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    if x.len() != out.len() {
        return Err(Error::Length {
            name: "out",
            expected: x.len(),
            found: out.len(),
        });
    }
    let inverse = T::from_f64(1.0 / count(x.len()));
    czt(x, T::ZERO, -inverse, out, scratch)?;
    for v in out {
        *v = Complex::new(v.re * inverse, v.im * inverse);
    }
    Ok(())
}

/// Convert a slice length without a narrowing cast.
pub(crate) fn count(n: usize) -> f64 {
    (0..usize::BITS).rev().fold(0.0, |v, bit| {
        v * 2.0 + f64::from(u8::from(n & (1_usize << bit) != 0))
    })
}

/// Compute the spectrum of real or complex samples at the frequencies `start + k * step`, in cycles per sample.
///
/// The sum is `sum_j x[j] exp(-2 pi i j (start + k step))`.
/// Scratch needs `x.len() + czt_scratch_len(x.len(), out.len())` complex items.
/// Frequencies can wrap round the unit circle. Empty output needs no scratch.
///
/// For f32 and f64, the arithmetic and phase rules are those of [`czt`].
/// Sample conversion keeps the component bits. Output has the sample unit.
/// No published fitted coefficients are used.
///
/// # How it fits
/// This function accepts real samples as well as complex ones, and then calls [`czt`]. For a band in hertz,
/// use [`crate::zoom_fft`]. The result is a sampled part of the
/// [discrete-time Fourier transform](https://en.wikipedia.org/wiki/Discrete-time_Fourier_transform).
/// [`dtft_band_u`](crate::dtft_band_u) adds uncertainties.
///
/// # Errors
/// The rules are those of [`czt`]. Scratch must also hold the converted input.
/// Output is unchanged on error.
///
/// # References
///
/// Method: section `dtft_band` of `docs/methods/band.md`. Kind: definition.
///
/// # Examples
/// ```
/// use ricemath_czt::{Complex, dtft_band};
/// let mut y = [Complex::ZERO; 2];
/// dtft_band(&[1.0, 1.0], 0.0, 0.5, &mut y, &mut [Complex::ZERO; 10])?;
/// assert!((y[0].re - 2.0_f64).abs() < 1e-12);
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
pub fn dtft_band<T: Float, S: Sample<T>>(
    x: &[S],
    start: T,
    step: T,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    if out.is_empty() {
        check_samples(x)?;
        return czt(&[Complex::ZERO], start, step, out, scratch);
    }
    let work = czt_scratch_len(x.len(), out.len()).ok_or(Error::Length {
        name: "x",
        expected: 1,
        found: x.len(),
    })?;
    let total = x.len().checked_add(work).ok_or(Error::Overflow {
        function: "dtft_band",
    })?;
    if scratch.len() < total {
        return Err(Error::Length {
            name: "scratch",
            expected: total,
            found: scratch.len(),
        });
    }
    let (input, work) = scratch.split_at_mut(x.len());
    for (v, &s) in input.iter_mut().zip(x) {
        *v = s.as_complex();
    }
    czt(input, start, step, out, work)
}

/// Check real and complex input before an empty output returns.
fn check_samples<T: Float, S: Sample<T>>(x: &[S]) -> Result<(), Error> {
    if x.is_empty() {
        return Err(Error::Length {
            name: "x",
            expected: 1,
            found: 0,
        });
    }
    if x.iter().any(|s| {
        let v = s.as_complex();
        !v.re.is_finite() || !v.im.is_finite()
    }) {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        });
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/band.rs"]
mod forms;
pub use forms::*;
