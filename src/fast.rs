//! The chirp z-transform by Bluestein's method, with a private power-of-two FFT.

use crate::fft::fft;
use crate::{Complex, Error, Float};

/// Phases are whole numbers of `2^-96`, counted modulo `2^97` (that is, modulo 2 in units of pi).
const MASK: u128 = (1 << 97) - 1;

/// `t` as a fixed-point number in units of `2^-96`, in two's complement. `|t|` is at most 2.
fn fixed(t: f64) -> u128 {
    let bits = t.to_bits();
    let exponent = i32::try_from((bits >> 52) & 0x7ff).unwrap_or(0);
    let fraction = u128::from(bits & ((1 << 52) - 1));
    let (mantissa, exponent) = if exponent == 0 {
        (fraction, -1074)
    } else {
        (fraction | (1 << 52), exponent - 1075)
    };
    let shift = exponent + 96;
    let magnitude = if shift >= 0 {
        mantissa << shift.unsigned_abs().min(127)
    } else {
        mantissa.checked_shr(shift.unsigned_abs()).unwrap_or(0)
    };
    if t.is_sign_negative() {
        magnitude.wrapping_neg() & MASK
    } else {
        magnitude & MASK
    }
}

/// `e^(i pi p / 2^96)`, for a phase `p` modulo `2^97`.
fn cis<T: Float>(p: u128) -> Complex<T> {
    let p = p & MASK;
    let limb = |shift: u32| f64::from(u32::try_from((p >> shift) & 0xffff_ffff).unwrap_or(0));
    let scale = 1.0 / 4_294_967_296.0;
    // The phase in units of pi, in 0..2: limb(64) is the top limb of the 97-bit value.
    let mut turns = (limb(64)
        + f64::from(u32::try_from(p >> 96).unwrap_or(0)) * 4_294_967_296.0
        + (limb(32) + limb(0) * scale) * scale)
        * scale;
    if turns >= 1.0 {
        turns -= 2.0;
    }
    let (sin, cos) = T::from_f64(core::f64::consts::PI * turns).sin_cos();
    Complex::new(cos, sin)
}

/// The phase `count * t` in the units of [`cis`], with no loss of digits.
fn product(count: usize, t: u128) -> u128 {
    let count = u128::try_from(count).unwrap_or(0);
    count.wrapping_mul(t) & MASK
}

/// The phase `k^2 t` for the chirp: the square is exact, and the product is exact modulo 2.
fn square(k: usize, t: u128) -> u128 {
    let k = u128::try_from(k).unwrap_or(0);
    k.wrapping_mul(k).wrapping_mul(t) & MASK
}

/// The length of the scratch slice that [`czt`] needs for `n` inputs and `m` outputs.
///
/// The length is twice the smallest power of two that is at least `n + m - 1`.
/// It is `None` when `n` or `m` is 0, or when the length does not fit in `usize`.
///
/// Counts and results are in complex items, not bytes. This integer rule is
/// the same for f32 and f64. No floating-point coefficients are used.
///
/// # Errors
/// Zero counts or integer overflow return `None`.
///
/// # How it fits
/// Call this function before [`czt`], [`czt_batch`] and the functions built on them, to size the `scratch` slice.
///
/// # References
///
/// Method: section `czt_scratch_len` of `docs/methods/fast.md`. Kind: definition.
///
/// # Examples
/// ```
/// use ricemath_czt::czt_scratch_len;
/// assert_eq!(czt_scratch_len(5, 4), Some(16));
/// assert_eq!(czt_scratch_len(0, 4), None);
/// ```
#[must_use]
pub fn czt_scratch_len(n: usize, m: usize) -> Option<usize> {
    if n == 0 || m == 0 {
        return None;
    }
    n.checked_add(m)?
        .checked_sub(1)?
        .checked_next_power_of_two()?
        .checked_mul(2)
}

/// The spectrum of `x` at `out.len()` frequencies that you choose, fast: the same transform as [`crate::czt_direct`],
/// in the time of `(n + m) log (n + m)`, by
/// [Bluestein's method](https://en.wikipedia.org/wiki/Bluestein%27s_FFT_algorithm): `out[k] = sum over n of x[n] e^(-2 pi i n (start + k step))`.
///
/// The chirp phase `k^2 step` is reduced modulo 2 in exact fixed-point numbers, so it keeps its digits for large `k`.
/// `scratch` must have at least [`czt_scratch_len`]`(x.len(), out.len())` items; its content is
/// not kept. An empty `out` is valid and does nothing.
///
/// `start` and `step` are in cycles per sample. Output has the sample unit.
/// For f32, FFT arithmetic and trigonometric functions use f32; for f64 they use f64.
/// Phase reduction uses fixed-point integers and f64 conversion before the
/// trigonometric argument is rounded to the caller's type.
/// No published fitted coefficients are used.
///
/// # How it fits
/// This is the main function of the crate. [`czt_direct`](crate::czt_direct) gives the same values by the slow sum.
/// Call [`czt_scratch_len`] first to size `scratch`. [`czt_batch`] does many rows at once, and
/// [`crate::zoom_fft`], [`crate::frft`] and [`crate::dtft_band`] call this function.
///
/// # Errors
/// [`Error::Length`] when `x` is empty, or when `scratch` is too short (named `scratch`);
/// [`Error::InvalidInput`] when `x`, `start` or `step` is not finite, or when `start` or `step` is
/// outside `-1..=1`; [`Error::Overflow`] when the scratch length does not fit in `usize`, or when a
/// result is not finite (a sum that leaves the range of `T`).
/// `out` is then unchanged.
///
/// # References
///
/// Method: section `czt` of `docs/methods/fast.md`. Kind: derived.
/// - Rabiner and others (1969), The Chirp z-Transform Algorithm and Its Application (see-also; not read by the authors of this crate; locator: missing).
/// - Bluestein (1970), A linear filtering approach to the computation of discrete Fourier transform (see-also; not read by the authors of this crate; locator: missing).
///
/// Note: The spec names the sources as recalled, not read. The method section derives the algorithm from the defining sum, so the works are see-also. The code reduces the chirp phase in exact fixed point; the derivation is in exact arithmetic.
///
/// # Examples
/// ```
/// use ricemath_czt::{Complex, czt, czt_scratch_len};
/// let x = [Complex::new(1.0, 0.0), Complex::new(1.0, 0.0)];
/// let mut out = [Complex::new(0.0, 0.0); 2];
/// let mut scratch = [Complex::new(0.0, 0.0); 8];
/// assert_eq!(czt_scratch_len(2, 2), Some(8));
/// czt(&x, 0.0, 0.5, &mut out, &mut scratch)?;
/// assert!((out[0].re - 2.0_f64).abs() < 1e-12);
/// assert!(out[1].re.abs() < 1e-12_f64);
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
pub fn czt<T: Float>(
    x: &[Complex<T>],
    start: T,
    step: T,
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
    for (name, value) in [("start", start), ("step", step)] {
        if !(value >= -T::ONE && value <= T::ONE) {
            return Err(Error::InvalidInput {
                name,
                reason: "must be from -1 to 1 cycles for each sample",
            });
        }
    }
    let m = out.len();
    if m == 0 {
        return Ok(());
    }
    let total = czt_scratch_len(x.len(), m).ok_or(Error::Overflow { function: "czt" })?;
    if scratch.len() < total {
        return Err(Error::Length {
            name: "scratch",
            expected: total,
            found: scratch.len(),
        });
    }
    let len = total / 2;
    let (a, rest) = scratch.split_at_mut(len);
    let b = rest
        .get_mut(..len)
        .ok_or(Error::Overflow { function: "czt" })?;
    let (s, t) = (fixed(start.to_f64()), fixed(step.to_f64()));
    a.fill(Complex::ZERO);
    b.fill(Complex::ZERO);
    for (n, (slot, &value)) in a.iter_mut().zip(x).enumerate() {
        let phase = product(n, s << 1).wrapping_add(square(n, t));
        *slot = value * cis::<T>(phase.wrapping_neg());
    }
    for (j, slot) in b.iter_mut().take(m).enumerate() {
        *slot = cis(square(j, t));
    }
    for (i, slot) in b.iter_mut().rev().take(x.len() - 1).enumerate() {
        *slot = cis(square(i + 1, t));
    }
    fft(a, true);
    fft(b, true);
    for (p, q) in a.iter_mut().zip(b.iter()) {
        *p = *p * *q;
    }
    fft(a, false);
    let mut inverse = T::ONE;
    let half = T::from_f64(0.5);
    for _ in 0..len.trailing_zeros() {
        inverse = inverse * half;
    }
    for (k, slot) in a.iter_mut().take(m).enumerate() {
        let c = *slot * cis::<T>(square(k, t).wrapping_neg());
        *slot = Complex::new(c.re * inverse, c.im * inverse);
    }
    let result = a.get(..m).ok_or(Error::Overflow { function: "czt" })?;
    if !result.iter().all(|v| v.re.is_finite() && v.im.is_finite()) {
        return Err(Error::Overflow { function: "czt" });
    }
    out.copy_from_slice(result);
    Ok(())
}

/// Transform many signals of the same length in one call. The signals lie one after the other in `x`, `n` complex samples in each row,
/// and the rows share their chirp factors.
///
/// `x.len()` is a positive multiple of `n`. If there are `r` input rows,
/// `out.len()` is a multiple of `r`; each output row has `m = out.len()/r` items.
/// Scratch needs `czt_scratch_len(n, m) + n + m` items for nonempty output.
/// Each row has the same bits as [`czt`]. The kernel FFT is computed once.
///
/// `start` and `step` are in cycles per sample. Output has the sample unit.
/// The f32 and f64 arithmetic and phase rules are those of [`czt`].
/// No published fitted coefficients are used.
///
/// # How it fits
/// Each row gives the same result as one call of [`czt`]. The batch is faster because it computes the
/// kernel [FFT](https://en.wikipedia.org/wiki/Fast_Fourier_transform) once. Use [`czt_scratch_len`] to size `scratch`.
///
/// # Errors
/// The sample and frequency rules are those of [`czt`]. Invalid row lengths name
/// `n`, `x` or `out`. Short scratch names `scratch`. Size overflow gives
/// [`Error::Overflow`]. A result that is not finite also gives [`Error::Overflow`]. Output is unchanged on any other error; after an overflow the rows before the bad one are written.
///
/// # Examples
/// ```
/// use ricemath_czt::{Complex, czt_batch};
/// let x = [Complex::new(1.0, 0.0); 4];
/// let mut y = [Complex::ZERO; 4];
/// czt_batch(&x, 2, 0.0, 0.5, &mut y, &mut [Complex::ZERO; 12])?;
/// assert!((y[2].re - 2.0_f64).abs() < 1e-12);
/// # Ok::<(), ricemath_czt::Error>(())
/// ```
pub fn czt_batch<T: Float>(
    x: &[Complex<T>],
    n: usize,
    start: T,
    step: T,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let (rows, m) = batch_shape(x.len(), n, out.len())?;
    czt(x, start, step, &mut [], &mut [])?;
    if out.is_empty() {
        return Ok(());
    }
    let fft_work = czt_scratch_len(n, m).ok_or(Error::Overflow {
        function: "czt_batch",
    })?;
    let total = fft_work
        .checked_add(n)
        .and_then(|v| v.checked_add(m))
        .ok_or(Error::Overflow {
            function: "czt_batch",
        })?;
    if scratch.len() < total {
        return Err(Error::Length {
            name: "scratch",
            expected: total,
            found: scratch.len(),
        });
    }
    let (input_chirp, rest) = scratch.split_at_mut(n);
    let (output_chirp, rest) = rest.split_at_mut(m);
    let len = fft_work / 2;
    let (a, rest) = rest.split_at_mut(len);
    let b = rest.get_mut(..len).ok_or(Error::Overflow {
        function: "czt_batch",
    })?;
    let (s, t) = (fixed(start.to_f64()), fixed(step.to_f64()));
    for (j, v) in input_chirp.iter_mut().enumerate() {
        *v = cis(product(j, s << 1).wrapping_add(square(j, t)).wrapping_neg());
    }
    for (k, v) in output_chirp.iter_mut().enumerate() {
        *v = cis(square(k, t).wrapping_neg());
    }
    b.fill(Complex::ZERO);
    for (j, v) in b.iter_mut().take(m).enumerate() {
        *v = cis(square(j, t));
    }
    for (j, v) in b.iter_mut().rev().take(n - 1).enumerate() {
        *v = cis(square(j + 1, t));
    }
    fft(b, true);
    let mut inverse = T::ONE;
    for _ in 0..len.trailing_zeros() {
        inverse = inverse * T::from_f64(0.5);
    }
    for (input, output) in x.chunks_exact(n).zip(out.chunks_exact_mut(m)).take(rows) {
        a.fill(Complex::ZERO);
        for ((v, &sample), &chirp) in a.iter_mut().zip(input).zip(input_chirp.iter()) {
            *v = sample * chirp;
        }
        fft(a, true);
        for (v, &kernel) in a.iter_mut().zip(b.iter()) {
            *v = *v * kernel;
        }
        fft(a, false);
        for ((v, &value), &chirp) in output.iter_mut().zip(a.iter()).zip(output_chirp.iter()) {
            let value = value * chirp;
            let value = Complex::new(value.re * inverse, value.im * inverse);
            if !(value.re.is_finite() && value.im.is_finite()) {
                return Err(Error::Overflow {
                    function: "czt_batch",
                });
            }
            *v = value;
        }
    }
    Ok(())
}

/// Validate the flat row layout without division by zero.
fn batch_shape(length: usize, n: usize, output: usize) -> Result<(usize, usize), Error> {
    if n == 0 {
        return Err(Error::InvalidInput {
            name: "n",
            reason: "must be positive",
        });
    }
    if length == 0 || length % n != 0 {
        return Err(Error::Length {
            name: "x",
            expected: n,
            found: length,
        });
    }
    let rows = length / n;
    if output % rows != 0 {
        return Err(Error::Length {
            name: "out",
            expected: rows,
            found: output,
        });
    }
    Ok((rows, output / rows))
}

#[rustfmt::skip]
#[path = "generated/fast.rs"]
mod forms;
pub use forms::*;
