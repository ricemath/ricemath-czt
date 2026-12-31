//! Transforms and sample frequencies for a band of a real signal.

use crate::{Complex, Error, Float, czt, czt_scratch_len};

/// Check the endpoints before writing any output.
fn check_band<T: Float>(low: T, high: T) -> Result<(), Error> {
    if !low.is_finite() || low < T::ZERO {
        return Err(Error::InvalidInput {
            name: "low",
            reason: "must be finite and nonnegative",
        });
    }
    if !high.is_finite() || high <= low {
        return Err(Error::InvalidInput {
            name: "high",
            reason: "must be finite and greater than low",
        });
    }
    Ok(())
}

/// Convert a slice count without a narrowing integer cast.
fn count(n: usize) -> f64 {
    (0..usize::BITS).rev().fold(0.0, |value, bit| {
        value * 2.0 + f64::from(u8::from(n & (1_usize << bit) != 0))
    })
}

/// The number of equal intervals; one output always samples `low`.
fn intervals(m: usize, include_high: bool) -> f64 {
    count(if include_high { m.saturating_sub(1) } else { m }.max(1))
}

/// Write the list of equally spaced frequencies from `low` towards `high`.
///
/// Both endpoints are finite, and `0 <= low < high`. For `m = out.len()`,
/// `out[k] = low + (high - low) k / d`, where `d = m - 1` if `include_high`,
/// and `d = m` otherwise. One output is `low`. An empty output does nothing.
/// The last output is exactly `high` if `include_high` and `m > 1`.
///
/// Both endpoints and the output use the same frequency unit.
/// The grid is computed in f64. Each output is rounded once to f32 for f32
/// callers. The included endpoint is copied exactly. No fitted coefficients are used.
///
/// # How it fits
/// [`zoom_fft`] uses this same grid. Call this function to get the frequency of each output value of [`zoom_fft`]
/// or [`crate::zoom_fft_u`], for example as the axis of a plot.
///
/// # Errors
/// [`Error::InvalidInput`] names `low` or `high` when an endpoint breaks a rule.
/// On error, `out` is unchanged.
///
/// # References
///
/// Method: section `band_frequencies` of `docs/methods/zoom.md`. Kind: definition.
///
/// # Examples
/// ```
/// use ricemath_czt::band_frequencies;
/// let mut frequencies = [0.0; 3];
/// band_frequencies(1.0, 3.0, true, &mut frequencies)?;
/// assert_eq!(frequencies, [1.0, 2.0, 3.0]);
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
pub fn band_frequencies<T: Float>(
    low: T,
    high: T,
    include_high: bool,
    out: &mut [T],
) -> Result<(), Error> {
    check_band(low, high)?;
    let m = out.len();
    let divisor = intervals(m, include_high);
    for (k, slot) in out.iter_mut().enumerate() {
        *slot = if include_high && m > 1 && k == m - 1 {
            high
        } else {
            T::from_f64(low.to_f64() + (high.to_f64() - low.to_f64()) * (count(k) / divisor))
        };
    }
    Ok(())
}

/// Zoom into one frequency band of a real signal: the spectrum at equally spaced frequencies from `low` to `high`, using [`czt`].
///
/// `out[k] = sum over n of x[n] exp(-2 pi i n f[k] / rate)`, where `f[k]`
/// is the grid of [`band_frequencies`]. The inputs are finite and
/// `0 <= low < high <= rate`. All three frequencies use the same unit.
/// One output samples `low`. An empty output does nothing after input checks.
///
/// For a nonempty output, `scratch` needs at least `x.len()` plus
/// [`czt_scratch_len`]`(x.len(), out.len())` complex items. The first `x.len()`
/// items hold the real input as complex values. The rest is used by `czt`.
/// The scratch content is not kept.
///
/// For f32, band ratios are computed in f64 and rounded to f32 before [`czt`].
/// For f64, ratios use f64. The transform uses the caller's type as in [`czt`].
/// Output has the sample unit. No published fitted coefficients are used.
///
/// # How it fits
/// Use this function to look at a narrow band in fine detail. It turns `low`, `high` and `rate` into a
/// `start` and a `step`, then calls [`czt`]. [`band_frequencies`] gives the frequency of each output.
/// [`crate::zoom_fft_u`] adds uncertainties. For complex samples, use [`crate::dtft_band`].
/// See also [Bluestein's algorithm](https://en.wikipedia.org/wiki/Bluestein%27s_FFT_algorithm).
///
/// # Errors
/// [`Error::InvalidInput`] names `x`, `low`, `high` or `rate` for a broken rule.
/// [`Error::Length`] names `x` if it is empty, or `scratch` if it is too short.
/// [`Error::Overflow`] means that the scratch length does not fit in `usize`.
/// On error, `out` is unchanged.
///
/// # References
///
/// Method: section `zoom_fft` of `docs/methods/zoom.md`. Kind: derived.
/// - Bluestein (1970), A linear filtering approach to the computation of discrete Fourier transform (see-also; not read by the authors of this crate; locator: missing).
///
/// # Examples
/// ```
/// use ricemath_czt::{Complex, zoom_fft};
/// let mut out = [Complex::ZERO; 3];
/// let mut scratch = [Complex::ZERO; 10];
/// zoom_fft(&[1.0, 0.0], 1.0, 3.0, 8.0, true, &mut out, &mut scratch)?;
/// for value in out {
///     assert!((value.re - 1.0_f64).abs() < 1e-12);
///     assert!(value.im.abs() < 1e-12);
/// }
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
pub fn zoom_fft<T: Float>(
    x: &[T],
    low: T,
    high: T,
    rate: T,
    include_high: bool,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    check_band(low, high)?;
    if !rate.is_finite() || rate <= T::ZERO {
        return Err(Error::InvalidInput {
            name: "rate",
            reason: "must be finite and positive",
        });
    }
    if high > rate {
        return Err(Error::InvalidInput {
            name: "high",
            reason: "must not exceed rate",
        });
    }
    if x.is_empty() {
        return Err(Error::Length {
            name: "x",
            expected: 1,
            found: 0,
        });
    }
    if !x.iter().all(|v| v.is_finite()) {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        });
    }
    if out.is_empty() {
        return Ok(());
    }
    let overflow = Error::Overflow {
        function: "zoom_fft",
    };
    let work = czt_scratch_len(x.len(), out.len()).ok_or(overflow)?;
    let total = x.len().checked_add(work).ok_or(overflow)?;
    if scratch.len() < total {
        return Err(Error::Length {
            name: "scratch",
            expected: total,
            found: scratch.len(),
        });
    }
    let (input, work) = scratch.split_at_mut(x.len());
    for (slot, &value) in input.iter_mut().zip(x) {
        *slot = Complex::new(value, T::ZERO);
    }
    let start = T::from_f64(low.to_f64() / rate.to_f64());
    let step = T::from_f64(
        ((high.to_f64() - low.to_f64()) / rate.to_f64()) / intervals(out.len(), include_high),
    );
    czt(input, start, step, out, work)
}

#[rustfmt::skip]
#[path = "generated/zoom.rs"]
mod forms;
pub use forms::*;
