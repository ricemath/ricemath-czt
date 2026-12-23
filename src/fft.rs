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

#[cfg(test)]
mod tests {
    use super::fft;
    use crate::{Complex, Float};

    fn old_fft<T: Float>(data: &mut [Complex<T>], forward: bool) {
        let len = data.len();
        if len < 2 || !len.is_power_of_two() { return; }
        let shift = usize::BITS - len.trailing_zeros();
        for i in 0..len {
            let j = i.reverse_bits() >> shift;
            if i < j { data.swap(i, j); }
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

    #[test]
    fn table_matches_old_fft_bits() {
        for len in [2, 4, 8, 16, 32, 64, 128, 256, 1024] {
            for forward in [false, true] {
                let mut old: alloc::vec::Vec<_> = (0..len)
                    .map(|i| Complex::new(T::from_f64(i as f64 * 0.125), T::from_f64(i as f64 * 0.25)))
                    .collect();
                let mut new = old.clone();
                old_fft(&mut old, forward);
                fft(&mut new, forward);
                for (a, b) in old.iter().zip(&new) {
                    assert_eq!(a.re.to_f64().to_bits(), b.re.to_f64().to_bits());
                    assert_eq!(a.im.to_f64().to_bits(), b.im.to_f64().to_bits());
                }
            }
        }
    }
}
