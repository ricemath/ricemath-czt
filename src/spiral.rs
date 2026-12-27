//! The chirp z-transform on a spiral of the complex plane.

use crate::{Complex, Error, Float};

/// Return a finite complex value, or report an intermediate overflow.
fn finite<T: Float>(value: Complex<T>) -> Result<Complex<T>, Error> {
    if value.re.is_finite() && value.im.is_finite() {
        Ok(value)
    } else {
        Err(Error::Overflow {
            function: "czt_spiral",
        })
    }
}

/// Invert a nonzero finite number without squaring its unscaled components.
fn inverse<T: Float>(value: Complex<T>) -> Result<Complex<T>, Error> {
    let real = if value.re < T::ZERO {
        -value.re
    } else {
        value.re
    };
    let imag = if value.im < T::ZERO {
        -value.im
    } else {
        value.im
    };
    let scale = if real > imag { real } else { imag };
    let real = value.re / scale;
    let imag = value.im / scale;
    let norm = real * real + imag * imag;
    finite(Complex::new((real / norm) / scale, (-imag / norm) / scale))
}

/// The spectrum of `x` at points along a spiral of the complex plane:
/// `out[k] = sum over n of x[n] a^(-n) w^(k n)` at `z_k = a w^(-k)`.
///
/// This uses the defining sum in `x.len() * out.len()` time. `scratch` must have
/// at least `out.len()` items. Its content is not kept. An empty `out` is valid.
/// Powers of `w^k / a` are formed by repeated multiplication. Roundoff grows with
/// `n * (k + 1) * epsilon`, multiplied by the sum of the absolute term sizes.
/// Values of `|w|` away from 1 can grow or shrink exponentially with `k n`.
/// Cancellation can make relative error large. Underflow can lose small terms.
///
/// For f32, inverses, powers and sums use f32; for f64 they use f64.
/// The factors `a` and `w` are dimensionless. Output has the sample unit.
/// No published fitted coefficients are used.
///
/// # How it fits
/// Use this function when the points must leave the unit circle, for example to study a decaying signal.
/// On the unit circle, [`crate::czt_direct`] and [`crate::czt`] do the same job. See also the
/// [z-transform](https://en.wikipedia.org/wiki/Z-transform).
///
/// # Errors
/// [`Error::Length`] names `x` when it is empty, or `scratch` when it is too short.
/// [`Error::InvalidInput`] names `x`, `a` or `w` when a component is not finite,
/// or `a` or `w` when it is zero. [`Error::Overflow`] reports a nonfinite needed
/// inverse, power, term or sum. Unused powers are not formed.
/// Every error leaves `out` unchanged.
///
/// # References
///
/// Method: section `czt_spiral` of `docs/methods/spiral.md`. Kind: definition.
/// - Rabiner and others (1969), The Chirp z-Transform Algorithm and Its Application (see-also; not read by the authors of this crate; locator: missing).
///
/// Note: The sum on the spiral points is the definition; the code forms powers by repeated multiplication.
///
/// # Examples
/// ```
/// use ricemath_czt::{Complex, czt_spiral};
/// let x = [Complex::new(1.0, 0.0), Complex::new(1.0, 0.0)];
/// let mut out = [Complex::ZERO; 3];
/// let mut scratch = [Complex::ZERO; 3];
/// czt_spiral(&x, Complex::new(1.0, 0.0), Complex::new(0.5, 0.0),
///     &mut out, &mut scratch)?;
/// assert_eq!(out, [Complex::new(2.0, 0.0), Complex::new(1.5, 0.0),
///     Complex::new(1.25, 0.0)]);
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
pub fn czt_spiral<T: Float>(
    x: &[Complex<T>],
    a: Complex<T>,
    w: Complex<T>,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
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
    for (name, value) in [("a", a), ("w", w)] {
        if !value.re.is_finite()
            || !value.im.is_finite()
            || (value.re == T::ZERO && value.im == T::ZERO)
        {
            return Err(Error::InvalidInput {
                name,
                reason: "must be finite and nonzero",
            });
        }
    }
    if out.is_empty() {
        return Ok(());
    }
    let found = scratch.len();
    let work = scratch.get_mut(..out.len()).ok_or(Error::Length {
        name: "scratch",
        expected: out.len(),
        found,
    })?;
    let one = Complex::new(T::ONE, T::ZERO);
    let mut point = if x.len() > 1 { inverse(a)? } else { one };
    for (k, slot) in work.iter_mut().enumerate() {
        if k > 0 && x.len() > 1 {
            point = finite(point * w)?;
        }
        let mut power = one;
        let mut sum = Complex::ZERO;
        for (n, &value) in x.iter().enumerate() {
            if n > 0 {
                power = finite(power * point)?;
            }
            sum = finite(sum + finite(value * power)?)?;
        }
        *slot = sum;
    }
    out.copy_from_slice(work);
    Ok(())
}
