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
        let mut twiddles = [Complex::ZERO; 64];
        let mut turns = 0.0_f64;
        let mut offset = 0;
        while offset < half {
            let count = (half - offset).min(twiddles.len());
            for twiddle in twiddles.iter_mut().take(count) {
                let (sin, cos) = T::from_f64(core::f64::consts::TAU * turns).sin_cos();
                *twiddle = Complex::new(cos, if forward { -sin } else { sin });
                turns += unit;
            }
            for block in data.chunks_exact_mut(size) {
                let (low, high) = block.split_at_mut(half);
                for ((p, q), twiddle) in low
                    .iter_mut()
                    .skip(offset)
                    .zip(high.iter_mut().skip(offset))
                    .zip(twiddles.iter())
                    .take(count)
                {
                    let t = *q * *twiddle;
                    *q = *p - t;
                    *p = *p + t;
                }
            }
            offset += count;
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

    fn compare<T: Float>() {
        for len in [2, 4, 8, 16, 32, 64, 128, 256, 1024] {
            for forward in [false, true] {
                let mut old = [Complex::ZERO; 1024];
                for (i, value) in old[..len].iter_mut().enumerate() {
                    *value = Complex::new(
                        T::from_f64(f64::from(u32::try_from(i).unwrap_or(u32::MAX)) * 0.125),
                        T::from_f64(f64::from(u32::try_from(i).unwrap_or(u32::MAX)) * 0.25),
                    );
                }
                let mut new = old;
                old_fft(&mut old[..len], forward);
                fft(&mut new[..len], forward);
                for (a, b) in old[..len].iter().zip(&new[..len]) {
                    assert_eq!(a.re.to_f64().to_bits(), b.re.to_f64().to_bits());
                    assert_eq!(a.im.to_f64().to_bits(), b.im.to_f64().to_bits());
                }
            }
        }
    }

    #[test]
    fn table_matches_old_fft_bits() {
        compare::<f32>();
        compare::<f64>();
    }
}
