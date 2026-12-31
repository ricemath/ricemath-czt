//! C interface of `ricemath-czt`.
//!
//! Each export is `rm_czt_<name>` for `f64` and `rm_czt_<name>_f32` for `f32`. A slice is a pointer and a
//! length. Each function returns a status: 0 for success, else a kind. The last argument is an optional
//! detail record. No state is kept between calls, nothing is allocated, and no panic can occur.
//! `unsafe` code is only at the C boundary, each time with a `// SAFETY:` comment.

use core::slice;
use ricemath_czt::{Complex, Error, ExactNumber, Variance};

mod number_forms;
pub use number_forms::*;

/// An exact C input ratio. A zero denominator is invalid.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Ratio {
    /// The numerator.
    pub num: i64,
    /// The denominator.
    pub den: i64,
}

/// Refuse an integer that cannot be held exactly by `f64`.
fn integer_real(value: i64, name: &'static str) -> Result<f64, Fail> {
    value.to_f64().ok_or(Fail {
        kind: STATUS_INVALID_INPUT,
        name,
        reason: "the integer does not fit exactly in f64",
    })
}

/// Round a non-integral ratio once; integral ratios must be exact in `f64`.
fn ratio_real(value: Ratio, name: &'static str) -> Result<f64, Fail> {
    let fail = || Fail {
        kind: STATUS_INVALID_INPUT,
        name,
        reason: "zero denominator or integer not exact in f64",
    };
    let fraction = (value.num, value.den).to_fraction().ok_or_else(fail)?;
    let size = fraction.numer().unsigned_abs();
    if fraction.denom() == 1 && 128 - size.leading_zeros() > 53 + size.trailing_zeros() {
        return Err(fail());
    }
    fraction.to_f64().ok_or_else(fail)
}

/// The status of a call that succeeded.
pub const STATUS_OK: i32 = 0;
/// The status when an input breaks a rule.
pub const STATUS_INVALID_INPUT: i32 = 1;
/// The status when a length is wrong.
pub const STATUS_LENGTH: i32 = 2;
/// The status when a result does not fit.
pub const STATUS_OVERFLOW: i32 = 3;
/// The status when a pointer is null.
pub const STATUS_NULL_POINTER: i32 = 4;
/// The status for any other failure.
pub const STATUS_INTERNAL: i32 = 5;

/// The detail of a failed call: the kind, the argument name and the reason, as text with a zero end.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Detail {
    /// The kind: the same value as the status.
    pub kind: i32,
    /// The name of the argument (cut to fit).
    pub name: [u8; 32],
    /// The reason (cut to fit).
    pub reason: [u8; 64],
}

/// A failure before it is written to the detail record.
struct Fail {
    kind: i32,
    name: &'static str,
    reason: &'static str,
}

impl From<Error> for Fail {
    fn from(error: Error) -> Self {
        match error {
            Error::InvalidInput { name, reason } => Self {
                kind: STATUS_INVALID_INPUT,
                name,
                reason,
            },
            Error::Length { name, .. } => Self {
                kind: STATUS_LENGTH,
                name,
                reason: "the length is wrong",
            },
            Error::Overflow { function } => Self {
                kind: STATUS_OVERFLOW,
                name: function,
                reason: "the value does not fit",
            },
            _ => Self {
                kind: STATUS_INTERNAL,
                name: "",
                reason: "internal error",
            },
        }
    }
}

/// The text as a zero-ended array, cut when it is too long.
fn text<const N: usize>(value: &str) -> [u8; N] {
    let mut bytes = [0_u8; N];
    for (slot, byte) in bytes
        .iter_mut()
        .take(N.saturating_sub(1))
        .zip(value.bytes())
    {
        *slot = byte;
    }
    bytes
}

/// The status of a result. A failure also fills the detail record when there is one.
fn finish(detail: *mut Detail, result: Result<(), Fail>) -> i32 {
    let Err(fail) = result else {
        return STATUS_OK;
    };
    if !detail.is_null() && detail.is_aligned() {
        let record = Detail {
            kind: fail.kind,
            name: text(fail.name),
            reason: text(fail.reason),
        };
        // SAFETY: the pointer is not null and is aligned; the caller promises that it is valid for a write.
        unsafe { detail.write(record) };
    }
    fail.kind
}

/// The failure for a pointer that cannot be used.
fn bad_pointer<T>(ptr: *const T, name: &'static str) -> Fail {
    if ptr.is_null() {
        Fail {
            kind: STATUS_NULL_POINTER,
            name,
            reason: "the pointer is null",
        }
    } else {
        Fail {
            kind: STATUS_INVALID_INPUT,
            name,
            reason: "the pointer is not aligned or the length is too large",
        }
    }
}

/// True when `ptr` and `len` can make a slice. A zero length needs no pointer.
fn usable<T>(ptr: *const T, len: usize) -> bool {
    len == 0
        || (!ptr.is_null()
            && ptr.is_aligned()
            && len <= usize::try_from(isize::MAX).unwrap_or(0) / size_of::<T>().max(1))
}

/// The input slice of a pointer and a length.
///
/// # Safety
/// For a nonzero length the pointer must be valid for reads of `len` items for the whole call.
unsafe fn input<'a, T>(ptr: *const T, len: usize, name: &'static str) -> Result<&'a [T], Fail> {
    if !usable(ptr, len) {
        return Err(bad_pointer(ptr, name));
    }
    if len == 0 {
        return Ok(&[]);
    }
    // SAFETY: the pointer is not null and is aligned, the size is checked, and the caller keeps the rest.
    Ok(unsafe { slice::from_raw_parts(ptr, len) })
}

/// The output slice of a pointer and a length.
///
/// # Safety
/// For a nonzero length the pointer must be valid for reads and writes of `len` items for the whole
/// call, and no other slice of the call may overlap it.
unsafe fn output<'a, T>(ptr: *mut T, len: usize, name: &'static str) -> Result<&'a mut [T], Fail> {
    if !usable(ptr, len) {
        return Err(bad_pointer(ptr, name));
    }
    if len == 0 {
        return Ok(&mut []);
    }
    // SAFETY: the pointer is not null and is aligned, the size is checked, and the caller keeps the rest.
    Ok(unsafe { slice::from_raw_parts_mut(ptr, len) })
}

/// Write the needed size of the scratch slice of `czt`. `n` and `m` are counts of items.
///
/// # Safety
/// `out` must be valid for a write of one `size_t`. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_czt_scratch_len(
    n: usize,
    m: usize,
    out: *mut usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        if out.is_null() || !out.is_aligned() {
            return Err(bad_pointer(out, "out"));
        }
        if n == 0 || m == 0 {
            return Err(Fail {
                kind: STATUS_LENGTH,
                name: if n == 0 { "n" } else { "m" },
                reason: "must be at least 1",
            });
        }
        let Some(len) = ricemath_czt::czt_scratch_len(n, m) else {
            return Err(Fail {
                kind: STATUS_OVERFLOW,
                name: "czt_scratch_len",
                reason: "the value does not fit",
            });
        };
        // SAFETY: the pointer is not null and is aligned; the caller promises that it is valid for a write.
        unsafe { out.write(len) };
        Ok(())
    };
    finish(detail, run())
}

/// Write the text of a status into a buffer.
///
/// The text has a zero end. The result is the size that the text needs with its zero end. A short buffer gets a cut text. A null buffer with a size of 0 gives only the size.
///
/// # Safety
/// `buffer` must be null or valid for writes of `size` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_status_message(
    status: i32,
    buffer: *mut core::ffi::c_char,
    size: usize,
) -> usize {
    let message = match status {
        STATUS_OK => "success",
        STATUS_INVALID_INPUT => "an input breaks a rule",
        STATUS_LENGTH => "a length is wrong",
        STATUS_OVERFLOW => "a value does not fit",
        STATUS_NULL_POINTER => "a pointer is null",
        _ => "internal error",
    };
    let needed = message.len().saturating_add(1);
    // SAFETY: the caller promises that the buffer is valid for `size` bytes when it is not null.
    let Ok(bytes) = (unsafe { output(buffer.cast::<u8>(), size, "buffer") }) else {
        return needed;
    };
    for (slot, byte) in bytes
        .iter_mut()
        .zip(message.bytes().chain(core::iter::once(0)))
        .take(needed)
    {
        *slot = byte;
    }
    if let Some(last) = bytes.get_mut(needed.min(size).saturating_sub(1)) {
        *last = 0;
    }
    needed
}

/// The transform of `x` by the defining sum, for `f64` (`czt_direct`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. `out` and `scratch` must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_czt_direct(
    x: *const Complex<f64>,
    x_len: usize,
    start: f64,
    step: f64,
    out: *mut Complex<f64>,
    out_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        ricemath_czt::czt_direct(x, start, step, out).map_err(Fail::from)
    };
    finish(detail, run())
}

/// The fast transform of `x`, for `f64` (`czt`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. `out` and `scratch` must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_czt(
    x: *const Complex<f64>,
    x_len: usize,
    start: f64,
    step: f64,
    out: *mut Complex<f64>,
    out_len: usize,
    scratch: *mut Complex<f64>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::czt(x, start, step, out, scratch).map_err(Fail::from)
    };
    finish(detail, run())
}

/// The transform of `x` on a spiral, for `f64` (`czt_spiral`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. `out` and `scratch` must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_czt_spiral(
    x: *const Complex<f64>,
    x_len: usize,
    a: Complex<f64>,
    w: Complex<f64>,
    out: *mut Complex<f64>,
    out_len: usize,
    scratch: *mut Complex<f64>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::czt_spiral(x, a, w, out, scratch).map_err(Fail::from)
    };
    finish(detail, run())
}

/// Equally spaced frequencies of a band, for `f64` (`band_frequencies`). A nonzero `include_high` includes `high`.
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. `out` and `scratch` must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_band_frequencies(
    low: f64,
    high: f64,
    include_high: i32,
    out: *mut f64,
    out_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        ricemath_czt::band_frequencies(low, high, include_high != 0, out).map_err(Fail::from)
    };
    finish(detail, run())
}

/// The transform of a real signal in a band, for `f64` (`zoom_fft`). A nonzero `include_high` includes `high`.
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. `out` and `scratch` must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_zoom_fft(
    x: *const f64,
    x_len: usize,
    low: f64,
    high: f64,
    rate: f64,
    include_high: i32,
    out: *mut Complex<f64>,
    out_len: usize,
    scratch: *mut Complex<f64>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::zoom_fft(x, low, high, rate, include_high != 0, out, scratch)
            .map_err(Fail::from)
    };
    finish(detail, run())
}

/// The transform of `x` by the defining sum, for `f32` (`czt_direct`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. `out` and `scratch` must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_czt_direct_f32(
    x: *const Complex<f32>,
    x_len: usize,
    start: f32,
    step: f32,
    out: *mut Complex<f32>,
    out_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        ricemath_czt::czt_direct(x, start, step, out).map_err(Fail::from)
    };
    finish(detail, run())
}

/// The fast transform of `x`, for `f32` (`czt`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. `out` and `scratch` must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_czt_f32(
    x: *const Complex<f32>,
    x_len: usize,
    start: f32,
    step: f32,
    out: *mut Complex<f32>,
    out_len: usize,
    scratch: *mut Complex<f32>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::czt(x, start, step, out, scratch).map_err(Fail::from)
    };
    finish(detail, run())
}

/// The transform of `x` on a spiral, for `f32` (`czt_spiral`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. `out` and `scratch` must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_czt_spiral_f32(
    x: *const Complex<f32>,
    x_len: usize,
    a: Complex<f32>,
    w: Complex<f32>,
    out: *mut Complex<f32>,
    out_len: usize,
    scratch: *mut Complex<f32>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::czt_spiral(x, a, w, out, scratch).map_err(Fail::from)
    };
    finish(detail, run())
}

/// Equally spaced frequencies of a band, for `f32` (`band_frequencies`). A nonzero `include_high` includes `high`.
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. `out` and `scratch` must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_band_frequencies_f32(
    low: f32,
    high: f32,
    include_high: i32,
    out: *mut f32,
    out_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        ricemath_czt::band_frequencies(low, high, include_high != 0, out).map_err(Fail::from)
    };
    finish(detail, run())
}

/// The transform of a real signal in a band, for `f32` (`zoom_fft`). A nonzero `include_high` includes `high`.
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. `out` and `scratch` must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_zoom_fft_f32(
    x: *const f32,
    x_len: usize,
    low: f32,
    high: f32,
    rate: f32,
    include_high: i32,
    out: *mut Complex<f32>,
    out_len: usize,
    scratch: *mut Complex<f32>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::zoom_fft(x, low, high, rate, include_high != 0, out, scratch)
            .map_err(Fail::from)
    };
    finish(detail, run())
}

/// The fractional Fourier sum of `x` at `alpha`, for `f64` (`frft`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. Output slices must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_frft(
    x: *const Complex<f64>,
    x_len: usize,
    alpha: f64,
    out: *mut Complex<f64>,
    out_len: usize,
    scratch: *mut Complex<f64>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::frft(x, alpha, out, scratch).map_err(Fail::from)
    };
    finish(detail, run())
}

/// The fractional Fourier sum of `x` at `alpha`, for `f32` (`frft`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. Output slices must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_frft_f32(
    x: *const Complex<f32>,
    x_len: usize,
    alpha: f32,
    out: *mut Complex<f32>,
    out_len: usize,
    scratch: *mut Complex<f32>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::frft(x, alpha, out, scratch).map_err(Fail::from)
    };
    finish(detail, run())
}

/// The inverse of the fractional sum at `alpha = 1/n`, for `f64` (`frft_inverse`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. Output slices must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_frft_inverse(
    x: *const Complex<f64>,
    x_len: usize,
    out: *mut Complex<f64>,
    out_len: usize,
    scratch: *mut Complex<f64>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::frft_inverse(x, out, scratch).map_err(Fail::from)
    };
    finish(detail, run())
}

/// The inverse of the fractional sum at `alpha = 1/n`, for `f32` (`frft_inverse`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. Output slices must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_frft_inverse_f32(
    x: *const Complex<f32>,
    x_len: usize,
    out: *mut Complex<f32>,
    out_len: usize,
    scratch: *mut Complex<f32>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::frft_inverse(x, out, scratch).map_err(Fail::from)
    };
    finish(detail, run())
}

/// The transform of complex samples in a band, in cycles per sample, for `f64` (`dtft_band`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. Output slices must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_dtft_band(
    x: *const Complex<f64>,
    x_len: usize,
    start: f64,
    step: f64,
    out: *mut Complex<f64>,
    out_len: usize,
    scratch: *mut Complex<f64>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::dtft_band(x, start, step, out, scratch).map_err(Fail::from)
    };
    finish(detail, run())
}

/// The transform of complex samples in a band, in cycles per sample, for `f32` (`dtft_band`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. Output slices must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_dtft_band_f32(
    x: *const Complex<f32>,
    x_len: usize,
    start: f32,
    step: f32,
    out: *mut Complex<f32>,
    out_len: usize,
    scratch: *mut Complex<f32>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::dtft_band(x, start, step, out, scratch).map_err(Fail::from)
    };
    finish(detail, run())
}

/// The transform of real samples in a band, in cycles per sample, for `f64` (`dtft_band_real`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. Output slices must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_dtft_band_real(
    x: *const f64,
    x_len: usize,
    start: f64,
    step: f64,
    out: *mut Complex<f64>,
    out_len: usize,
    scratch: *mut Complex<f64>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::dtft_band(x, start, step, out, scratch).map_err(Fail::from)
    };
    finish(detail, run())
}

/// The transform of real samples in a band, in cycles per sample, for `f32` (`dtft_band_real`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. Output slices must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_dtft_band_real_f32(
    x: *const f32,
    x_len: usize,
    start: f32,
    step: f32,
    out: *mut Complex<f32>,
    out_len: usize,
    scratch: *mut Complex<f32>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::dtft_band(x, start, step, out, scratch).map_err(Fail::from)
    };
    finish(detail, run())
}

/// The fast transform of rows of length `n` that share one chirp, for `f64` (`czt_batch`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. Output slices must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_czt_batch(
    x: *const Complex<f64>,
    x_len: usize,
    n: usize,
    start: f64,
    step: f64,
    out: *mut Complex<f64>,
    out_len: usize,
    scratch: *mut Complex<f64>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::czt_batch(x, n, start, step, out, scratch).map_err(Fail::from)
    };
    finish(detail, run())
}

/// The fast transform of rows of length `n` that share one chirp, for `f32` (`czt_batch`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. Output slices must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_czt_batch_f32(
    x: *const Complex<f32>,
    x_len: usize,
    n: usize,
    start: f32,
    step: f32,
    out: *mut Complex<f32>,
    out_len: usize,
    scratch: *mut Complex<f32>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::czt_batch(x, n, start, step, out, scratch).map_err(Fail::from)
    };
    finish(detail, run())
}

/// The fast transform of `x` with the variance of each output, for `f64` (`czt_u`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. Output slices must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_czt_u(
    x: *const Complex<f64>,
    x_len: usize,
    std_dev: *const Complex<f64>,
    std_dev_len: usize,
    start: f64,
    step: f64,
    out: *mut Complex<f64>,
    out_len: usize,
    variance: *mut Variance<f64>,
    variance_len: usize,
    scratch: *mut Complex<f64>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let std_dev = unsafe { input(std_dev, std_dev_len, "std_dev") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let variance = unsafe { output(variance, variance_len, "variance") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::czt_u(x, std_dev, start, step, out, variance, scratch).map_err(Fail::from)
    };
    finish(detail, run())
}

/// The fast transform of `x` with the variance of each output, for `f32` (`czt_u`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. Output slices must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_czt_u_f32(
    x: *const Complex<f32>,
    x_len: usize,
    std_dev: *const Complex<f32>,
    std_dev_len: usize,
    start: f32,
    step: f32,
    out: *mut Complex<f32>,
    out_len: usize,
    variance: *mut Variance<f32>,
    variance_len: usize,
    scratch: *mut Complex<f32>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let std_dev = unsafe { input(std_dev, std_dev_len, "std_dev") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let variance = unsafe { output(variance, variance_len, "variance") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::czt_u(x, std_dev, start, step, out, variance, scratch).map_err(Fail::from)
    };
    finish(detail, run())
}

/// The fractional Fourier sum of `x` with the variance of each output, for `f64` (`frft_u`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. Output slices must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_frft_u(
    x: *const Complex<f64>,
    x_len: usize,
    std_dev: *const Complex<f64>,
    std_dev_len: usize,
    alpha: f64,
    out: *mut Complex<f64>,
    out_len: usize,
    variance: *mut Variance<f64>,
    variance_len: usize,
    scratch: *mut Complex<f64>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let std_dev = unsafe { input(std_dev, std_dev_len, "std_dev") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let variance = unsafe { output(variance, variance_len, "variance") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::frft_u(x, std_dev, alpha, out, variance, scratch).map_err(Fail::from)
    };
    finish(detail, run())
}

/// The fractional Fourier sum of `x` with the variance of each output, for `f32` (`frft_u`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. Output slices must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_frft_u_f32(
    x: *const Complex<f32>,
    x_len: usize,
    std_dev: *const Complex<f32>,
    std_dev_len: usize,
    alpha: f32,
    out: *mut Complex<f32>,
    out_len: usize,
    variance: *mut Variance<f32>,
    variance_len: usize,
    scratch: *mut Complex<f32>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let std_dev = unsafe { input(std_dev, std_dev_len, "std_dev") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let variance = unsafe { output(variance, variance_len, "variance") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::frft_u(x, std_dev, alpha, out, variance, scratch).map_err(Fail::from)
    };
    finish(detail, run())
}

/// The band transform of complex samples with the variance of each output, for `f64` (`dtft_band_u`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. Output slices must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_dtft_band_u(
    x: *const Complex<f64>,
    x_len: usize,
    std_dev: *const Complex<f64>,
    std_dev_len: usize,
    start: f64,
    step: f64,
    out: *mut Complex<f64>,
    out_len: usize,
    variance: *mut Variance<f64>,
    variance_len: usize,
    scratch: *mut Complex<f64>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let std_dev = unsafe { input(std_dev, std_dev_len, "std_dev") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let variance = unsafe { output(variance, variance_len, "variance") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::dtft_band_u(x, std_dev, start, step, out, variance, scratch)
            .map_err(Fail::from)
    };
    finish(detail, run())
}

/// The band transform of complex samples with the variance of each output, for `f32` (`dtft_band_u`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. Output slices must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_dtft_band_u_f32(
    x: *const Complex<f32>,
    x_len: usize,
    std_dev: *const Complex<f32>,
    std_dev_len: usize,
    start: f32,
    step: f32,
    out: *mut Complex<f32>,
    out_len: usize,
    variance: *mut Variance<f32>,
    variance_len: usize,
    scratch: *mut Complex<f32>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let std_dev = unsafe { input(std_dev, std_dev_len, "std_dev") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let variance = unsafe { output(variance, variance_len, "variance") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::dtft_band_u(x, std_dev, start, step, out, variance, scratch)
            .map_err(Fail::from)
    };
    finish(detail, run())
}

/// The band transform of real samples with the variance of each output, for `f64` (`dtft_band_real_u`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. Output slices must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_dtft_band_real_u(
    x: *const f64,
    x_len: usize,
    std_dev: *const f64,
    std_dev_len: usize,
    start: f64,
    step: f64,
    out: *mut Complex<f64>,
    out_len: usize,
    variance: *mut Variance<f64>,
    variance_len: usize,
    scratch: *mut Complex<f64>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let std_dev = unsafe { input(std_dev, std_dev_len, "std_dev") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let variance = unsafe { output(variance, variance_len, "variance") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::dtft_band_u(x, std_dev, start, step, out, variance, scratch)
            .map_err(Fail::from)
    };
    finish(detail, run())
}

/// The band transform of real samples with the variance of each output, for `f32` (`dtft_band_real_u`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. Output slices must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_dtft_band_real_u_f32(
    x: *const f32,
    x_len: usize,
    std_dev: *const f32,
    std_dev_len: usize,
    start: f32,
    step: f32,
    out: *mut Complex<f32>,
    out_len: usize,
    variance: *mut Variance<f32>,
    variance_len: usize,
    scratch: *mut Complex<f32>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let std_dev = unsafe { input(std_dev, std_dev_len, "std_dev") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let variance = unsafe { output(variance, variance_len, "variance") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::dtft_band_u(x, std_dev, start, step, out, variance, scratch)
            .map_err(Fail::from)
    };
    finish(detail, run())
}

/// The transform of a real signal in a band with the variance of each output, for `f64` (`zoom_fft_u`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. Output slices must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_zoom_fft_u(
    x: *const f64,
    x_len: usize,
    std_dev: *const f64,
    std_dev_len: usize,
    low: f64,
    high: f64,
    rate: f64,
    include_high: i32,
    out: *mut Complex<f64>,
    out_len: usize,
    variance: *mut Variance<f64>,
    variance_len: usize,
    scratch: *mut Complex<f64>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let std_dev = unsafe { input(std_dev, std_dev_len, "std_dev") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let variance = unsafe { output(variance, variance_len, "variance") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::zoom_fft_u(
            x,
            std_dev,
            low,
            high,
            rate,
            include_high != 0,
            (out, variance),
            scratch,
        )
        .map_err(Fail::from)
    };
    finish(detail, run())
}

/// The transform of a real signal in a band with the variance of each output, for `f32` (`zoom_fft_u`).
///
/// # Safety
/// Each pointer with a nonzero length must be valid for its length. Output slices must not overlap
/// each other or an input. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_zoom_fft_u_f32(
    x: *const f32,
    x_len: usize,
    std_dev: *const f32,
    std_dev_len: usize,
    low: f32,
    high: f32,
    rate: f32,
    include_high: i32,
    out: *mut Complex<f32>,
    out_len: usize,
    variance: *mut Variance<f32>,
    variance_len: usize,
    scratch: *mut Complex<f32>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        // SAFETY: the contract of this function.
        let x = unsafe { input(x, x_len, "x") }?;
        // SAFETY: the contract of this function.
        let std_dev = unsafe { input(std_dev, std_dev_len, "std_dev") }?;
        // SAFETY: the contract of this function.
        let out = unsafe { output(out, out_len, "out") }?;
        // SAFETY: the contract of this function.
        let variance = unsafe { output(variance, variance_len, "variance") }?;
        // SAFETY: the contract of this function.
        let scratch = unsafe { output(scratch, scratch_len, "scratch") }?;
        ricemath_czt::zoom_fft_u(
            x,
            std_dev,
            low,
            high,
            rate,
            include_high != 0,
            (out, variance),
            scratch,
        )
        .map_err(Fail::from)
    };
    finish(detail, run())
}

/// The amplitude and the phase of `value` from its variance, for `f64` (`amplitude_phase_u`).
///
/// # Safety
/// `amplitude` and `phase` must be valid for a write. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_amplitude_phase_u(
    value: Complex<f64>,
    variance: Variance<f64>,
    amplitude: *mut f64,
    phase: *mut f64,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        if amplitude.is_null() || !amplitude.is_aligned() {
            return Err(bad_pointer(amplitude.cast_const(), "amplitude"));
        }
        if phase.is_null() || !phase.is_aligned() {
            return Err(bad_pointer(phase.cast_const(), "phase"));
        }
        let (a, p) = ricemath_czt::amplitude_phase_u(value, variance)?;
        // SAFETY: the pointer is not null and aligned; the caller promises that it is valid for a write.
        unsafe { amplitude.write(a) };
        // SAFETY: as above, for `phase`.
        unsafe { phase.write(p) };
        Ok(())
    };
    finish(detail, run())
}

/// The amplitude and the phase of `value` from its variance, for `f32` (`amplitude_phase_u`).
///
/// # Safety
/// `amplitude` and `phase` must be valid for a write. `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_czt_amplitude_phase_u_f32(
    value: Complex<f32>,
    variance: Variance<f32>,
    amplitude: *mut f32,
    phase: *mut f32,
    detail: *mut Detail,
) -> i32 {
    let run = || -> Result<(), Fail> {
        if amplitude.is_null() || !amplitude.is_aligned() {
            return Err(bad_pointer(amplitude.cast_const(), "amplitude"));
        }
        if phase.is_null() || !phase.is_aligned() {
            return Err(bad_pointer(phase.cast_const(), "phase"));
        }
        let (a, p) = ricemath_czt::amplitude_phase_u(value, variance)?;
        // SAFETY: the pointer is not null and aligned; the caller promises that it is valid for a write.
        unsafe { amplitude.write(a) };
        // SAFETY: as above, for `phase`.
        unsafe { phase.write(p) };
        Ok(())
    };
    finish(detail, run())
}
