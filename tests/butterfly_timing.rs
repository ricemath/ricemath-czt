//! Timing of the twiddle table in the internal transform against the old loop.
//!
//! The new code is the crate's own `src/fft.rs`, included here by path, so the
//! timing measures the code that ships. Run it with:
//! `cargo test --release --test butterfly_timing -- --ignored --nocapture`

#[path = "../src/fft.rs"]
mod fft;

use ricemath_czt::{Complex, Float};
use std::time::Instant;

const POINTS: usize = 1024;
const RUNS: usize = 3000;

/// Copy of the old transform: `sin` and `cos` are computed for each butterfly.
#[cfg(test)]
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

#[cfg(test)]
fn input() -> [Complex<f64>; POINTS] {
    let mut data = [Complex::ZERO; POINTS];
    for (i, value) in data.iter_mut().enumerate() {
        let x = f64::from(u32::try_from(i).unwrap_or(u32::MAX));
        *value = Complex::new(x * 0.125, x * 0.25);
    }
    data
}

#[cfg(test)]
fn same_bits(a: &[Complex<f64>], b: &[Complex<f64>]) -> bool {
    a.iter().zip(b).all(|(x, y)| {
        x.re.to_bits() == y.re.to_bits() && x.im.to_bits() == y.im.to_bits()
    })
}

#[test]
#[ignore = "timing run: cargo test --release --test butterfly_timing -- --ignored --nocapture"]
fn twiddle_table_is_bit_equal_and_timed() {
    let start = input();

    let mut old_out = start;
    old_fft(&mut old_out, true);
    let mut new_out = start;
    fft::fft(&mut new_out, true);
    assert!(same_bits(&old_out, &new_out), "old and new outputs differ in bits");

    let mut old_ms = Vec::with_capacity(RUNS);
    let mut new_ms = Vec::with_capacity(RUNS);
    let mut sink = 0.0_f64;
    let t0 = Instant::now();
    for _ in 0..RUNS {
        let mut data = start;
        let t = Instant::now();
        old_fft(&mut data, true);
        old_ms.push(t.elapsed().as_secs_f64() * 1000.0);
        sink += data[1].re;
    }
    let old_total = t0.elapsed().as_secs_f64() * 1000.0;
    let t1 = Instant::now();
    for _ in 0..RUNS {
        let mut data = start;
        let t = Instant::now();
        fft::fft(&mut data, true);
        new_ms.push(t.elapsed().as_secs_f64() * 1000.0);
        sink += data[1].re;
    }
    let new_total = t1.elapsed().as_secs_f64() * 1000.0;
    std::hint::black_box(sink);

    println!("points={POINTS} f64 runs={RUNS}");
    println!("old total_ms={old_total:.1}");
    println!("new total_ms={new_total:.1}");
    println!("ratio={:.2}", old_total / new_total);
}
