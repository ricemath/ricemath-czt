//! The chirp z-transform on an arc of the unit circle, by its defining sum.

use crate::{Complex, Error, Float};

/// `e^(-2 pi i turns)`, with the whole turns removed first.
fn unit<T: Float>(turns: T) -> Complex<T> {
    let angle = T::from_f64(core::f64::consts::TAU) * (turns - turns.round());
    let (sin, cos) = angle.sin_cos();
    Complex::new(cos, -sin)
}

/// The spectrum of `x` at `out.len()` frequencies that you choose, by the defining sum:
/// `out[k] = sum over n of x[n] e^(-2 pi i n (start + k step))`.
///
/// `start` and `step` are in cycles for each sample: `start = 0` and `step = 1 / x.len()` give
/// the usual discrete Fourier transform. The work is `x.len() * out.len()`: this function is
/// for short inputs, for few frequencies, and as the reference of the fast method.
///
/// For f32, products, sums and trigonometric functions use f32.
/// For f64, they use f64. No published fitted coefficients are used.
/// Output has the sample unit. An empty output is valid after input checks.
/// No scratch is needed.
///
/// # How it fits
/// This is the plain, slow form of the [chirp z-transform](https://en.wikipedia.org/wiki/Chirp_Z-transform).
/// Use [`crate::czt`] for the same result on long inputs. [`crate::czt_spiral`] allows a spiral instead of the unit circle.
/// For a real signal, [`crate::zoom_fft`] sets the band in hertz.
///
/// # Errors
/// [`Error::Length`] when `x` is empty; [`Error::InvalidInput`] when `x`, `start` or `step` is not finite, or
/// when `start` or `step` is outside `-1..=1`; [`Error::Overflow`] when a sum is not finite. `out` is then unchanged.
///
/// # References
///
/// Method: section `czt_direct` of `docs/methods/direct.md`. Kind: definition.
/// - Rabiner and others (1969), The Chirp z-Transform Algorithm and Its Application (see-also; not read by the authors of this crate; locator: missing).
///
/// Note: The sum is the definition of the transform on the unit circle.
///
/// # Examples
/// ```
/// use ricemath_czt::{Complex, czt_direct};
/// let x = [Complex::new(1.0, 0.0), Complex::new(1.0, 0.0)];
/// let mut out = [Complex::new(0.0, 0.0); 2];
/// czt_direct(&x, 0.0, 0.5, &mut out)?;
/// assert_eq!(out[0].re, 2.0);
/// assert!(out[1].re < 1e-15 && out[1].re > -1e-15);
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
pub fn czt_direct<T: Float>(
    x: &[Complex<T>],
    start: T,
    step: T,
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    if x.is_empty() {
        return Err(Error::Length {
            name: "x",
            expected: 1,
            found: 0,
        });
    }
    if !x.iter().all(|v| v.re.is_finite() && v.im.is_finite()) {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        });
    }
    for (name, value) in [("start", start), ("step", step)] {
        if !(value >= -T::ONE && value <= T::ONE) {
            return Err(Error::InvalidInput {
                name,
                reason: "must be from -1 to 1 cycles for each sample",
            });
        }
    }
    let sum_at = |k: T| {
        let frequency = start + k * step;
        let mut sum = Complex::ZERO;
        let mut n = T::ZERO;
        for &value in x {
            sum = sum + value * unit(n * frequency);
            n = n + T::ONE;
        }
        sum
    };
    // First pass: find a non-finite sum before `out` is written.
    let mut k = T::ZERO;
    for _ in 0..out.len() {
        let sum = sum_at(k);
        if !(sum.re.is_finite() && sum.im.is_finite()) {
            return Err(Error::Overflow {
                function: "czt_direct",
            });
        }
        k = k + T::ONE;
    }
    let mut k = T::ZERO;
    for slot in out.iter_mut() {
        *slot = sum_at(k);
        k = k + T::ONE;
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/direct.rs"]
mod forms;
pub use forms::*;
