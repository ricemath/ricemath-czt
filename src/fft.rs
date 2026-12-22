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
        let mut turns = 0.0_f64;
        let unit = 1.0 / f64::from(u32::try_from(size).unwrap_or(u32::MAX));
        for j in 0..half {
            let (sin, cos) = T::from_f64(core::f64::consts::TAU * turns).sin_cos();
            let w = Complex::new(cos, if forward { -sin } else { sin });
            let mut start = 0;
            while start < len {
                let (a, b) = (start + j, start + j + half);
                let t = data[b] * w;
                data[b] = data[a] - t;
                data[a] = data[a] + t;
                start += size;
            }
            turns += unit;
        }
        size *= 2;
    }
}
