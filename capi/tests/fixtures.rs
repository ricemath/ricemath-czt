//! The fixtures through the C exports: the bits must equal those of the Rust functions.

#[cfg(test)]
#[path = "../../tests/common/mod.rs"]
mod common;

use ricemath_czt::{Complex, Float, czt, czt_direct, czt_scratch_len, czt_spiral, zoom_fft};
use ricemath_czt_capi::*;

/// The pairs of a fixture list as complex numbers.
#[cfg(test)]
fn pairs<T: Float>(text: &str) -> Vec<Complex<T>> {
    let parts: Vec<f64> = common::list(text);
    parts
        .chunks(2)
        .map(|p| Complex::new(T::from_f64(p[0]), T::from_f64(p[1])))
        .collect()
}

/// The bits of a float as a number.
#[cfg(test)]
trait Bits {
    fn bits(self) -> u64;
}
impl Bits for f64 {
    fn bits(self) -> u64 {
        self.to_bits()
    }
}
impl Bits for f32 {
    fn bits(self) -> u64 {
        u64::from(self.to_bits())
    }
}

/// Both vectors have the same bits.
#[cfg(test)]
fn assert_bits<T: Bits + Copy>(want: &[Complex<T>], got: &[Complex<T>]) {
    assert_eq!(want.len(), got.len());
    for (w, g) in want.iter().zip(got) {
        assert_eq!((w.re.bits(), w.im.bits()), (g.re.bits(), g.im.bits()));
    }
}

/// Make the replay of every fixture for one float type and its exports.
macro_rules! replay {
    ($name:ident, $t:ty, $direct:ident, $czt:ident, $spiral:ident, $band:ident, $zoom:ident) => {
        mod $name {
        use super::*;
        #[cfg(test)]
        fn num(r: &common::Row, i: usize) -> $t {
            <$t>::from_f64(r.args[i].parse::<f64>().unwrap())
        }
        #[test]
        fn direct_and_fast() {
            for r in common::rows("czt") {
                let x = pairs::<$t>(r.args[3]);
                let m: usize = r.args[2].parse().unwrap();
                let (start, step) = (num(&r, 0), num(&r, 1));
                let mut want = vec![Complex::ZERO; m];
                czt_direct(&x, start, step, &mut want).unwrap();
                let mut got = vec![Complex::ZERO; m];
                // SAFETY: the pointers and lengths come from live vectors that do not overlap.
                let status = unsafe {
                    $direct(
                        x.as_ptr(),
                        x.len(),
                        start,
                        step,
                        got.as_mut_ptr(),
                        m,
                        core::ptr::null_mut(),
                    )
                };
                assert_eq!(status, STATUS_OK);
                assert_bits(&want, &got);
                let mut scratch = vec![Complex::ZERO; czt_scratch_len(x.len(), m).unwrap()];
                czt(&x, start, step, &mut want, &mut scratch).unwrap();
                // SAFETY: as above, and `scratch` is a third live vector.
                let status = unsafe {
                    $czt(
                        x.as_ptr(),
                        x.len(),
                        start,
                        step,
                        got.as_mut_ptr(),
                        m,
                        scratch.as_mut_ptr(),
                        scratch.len(),
                        core::ptr::null_mut(),
                    )
                };
                assert_eq!(status, STATUS_OK);
                assert_bits(&want, &got);
            }
        }
        #[test]
        fn spiral() {
            for r in common::rows("czt_spiral") {
                let x = pairs::<$t>(r.args[5]);
                let m: usize = r.args[4].parse().unwrap();
                let a = Complex::new(num(&r, 0), num(&r, 1));
                let w = Complex::new(num(&r, 2), num(&r, 3));
                let mut want = vec![Complex::ZERO; m];
                let mut scratch = vec![Complex::ZERO; m];
                czt_spiral(&x, a, w, &mut want, &mut scratch).unwrap();
                let mut got = vec![Complex::ZERO; m];
                // SAFETY: the pointers and lengths come from live vectors that do not overlap.
                let status = unsafe {
                    $spiral(
                        x.as_ptr(),
                        x.len(),
                        a,
                        w,
                        got.as_mut_ptr(),
                        m,
                        scratch.as_mut_ptr(),
                        scratch.len(),
                        core::ptr::null_mut(),
                    )
                };
                assert_eq!(status, STATUS_OK);
                assert_bits(&want, &got);
            }
        }
        #[test]
        fn bands() {
            for r in common::rows("band_frequencies") {
                let m: usize = r.args[2].parse().unwrap();
                let last = r.args[3] == "1";
                let (low, high) = (num(&r, 0), num(&r, 1));
                let mut want = vec![<$t>::ZERO; m];
                ricemath_czt::band_frequencies(low, high, last, &mut want).unwrap();
                let mut got = vec![<$t>::ZERO; m];
                // SAFETY: the pointer and length come from a live vector.
                let status = unsafe {
                    $band(
                        low,
                        high,
                        i32::from(last),
                        got.as_mut_ptr(),
                        m,
                        core::ptr::null_mut(),
                    )
                };
                assert_eq!(status, STATUS_OK);
                for (w, g) in want.iter().zip(&got) {
                    assert_eq!(w.to_f64().to_bits(), g.to_f64().to_bits());
                }
            }
        }
        #[test]
        fn zoom() {
            for r in common::rows("zoom_fft") {
                let x: Vec<$t> = pairs::<$t>(r.args[5]).iter().map(|c| c.re).collect();
                let m: usize = r.args[3].parse().unwrap();
                let last = r.args[4] == "1";
                let (low, high, rate) = (num(&r, 0), num(&r, 1), num(&r, 2));
                let mut want = vec![Complex::ZERO; m];
                let mut scratch =
                    vec![Complex::ZERO; x.len() + czt_scratch_len(x.len(), m).unwrap()];
                zoom_fft(&x, low, high, rate, last, &mut want, &mut scratch).unwrap();
                let mut got = vec![Complex::ZERO; m];
                // SAFETY: the pointers and lengths come from live vectors that do not overlap.
                let status = unsafe {
                    $zoom(
                        x.as_ptr(),
                        x.len(),
                        low,
                        high,
                        rate,
                        i32::from(last),
                        got.as_mut_ptr(),
                        m,
                        scratch.as_mut_ptr(),
                        scratch.len(),
                        core::ptr::null_mut(),
                    )
                };
                assert_eq!(status, STATUS_OK);
                assert_bits(&want, &got);
            }
        }
        }
    };
}

replay!(
    f64_fixtures_have_the_bits_of_rust,
    f64,
    rm_czt_czt_direct,
    rm_czt_czt,
    rm_czt_czt_spiral,
    rm_czt_band_frequencies,
    rm_czt_zoom_fft
);
replay!(
    f32_fixtures_have_the_bits_of_rust,
    f32,
    rm_czt_czt_direct_f32,
    rm_czt_czt_f32,
    rm_czt_czt_spiral_f32,
    rm_czt_band_frequencies_f32,
    rm_czt_zoom_fft_f32
);
