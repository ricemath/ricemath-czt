//! A private radix-2 Fourier transform in place. The length must be a power of two.

use crate::{Complex, Float};

/// The transform of `data` in place: `e^(-2 pi i n k / len)` for `forward`, else its conjugate,
/// with no scaling. A length that is not a power of two, or is below 2, changes nothing.
pub(crate) fn fft<T: Float>(data: &mut [Complex<T>], forward: bool) {
    let len = data.len();
    if len < 2 || !len.is_power_of_two() {
        return;
    }
    let shift = usize::BITS - len.trailing_zeros();
    for i in 0..len {
        let j = i.reverse_bits() >> shift;
        if i < j {
            data.swap(i, j);
        }
    }
    let mut size = 2;
    while size <= len {
        let half = size / 2;
        let unit = 1.0 / f64::from(u32::try_from(size).unwrap_or(u32::MAX));
        for block in data.chunks_exact_mut(size) {
            let (low, high) = block.split_at_mut(half);
            let mut turns = 0.0_f64;
            for (p, q) in low.iter_mut().zip(high.iter_mut()) {
                let (sin, cos) = T::from_f64(core::f64::consts::TAU * turns).sin_cos();
                let t = *q * Complex::new(cos, if forward { -sin } else { sin });
                *q = *p - t;
                *p = *p + t;
                turns += unit;
            }
        }
        size *= 2;
    }
}
