//! The fast transform against the fixtures and against the direct sum.

#[cfg(test)]
mod budget;
#[cfg(test)]
mod common;

use ricemath_czt::{Complex, Error, Float, czt, czt_direct, czt_scratch_len};

#[cfg(test)]
fn run<T: Float>(x: &[Complex<T>], start: T, step: T, m: usize) -> Vec<Complex<T>> {
    let mut out = vec![Complex::ZERO; m];
    let mut scratch = vec![Complex::ZERO; czt_scratch_len(x.len(), m).unwrap()];
    czt(x, start, step, &mut out, &mut scratch).unwrap();
    out
}

#[cfg(test)]
fn replay<T: Float>() {
    let rows = common::rows("czt");
    assert!(rows.len() > 25);
    for r in rows {
        let number = |i: usize| T::from_f64(r.args[i].parse().unwrap());
        let parts: Vec<f64> = common::list(r.args[3]);
        let x: Vec<Complex<T>> = parts
            .chunks(2)
            .map(|p| Complex::new(T::from_f64(p[0]), T::from_f64(p[1])))
            .collect();
        let out = run(&x, number(0), number(1), r.args[2].parse().unwrap());
        let size: f64 = r.scale.parse().unwrap();
        let turns = f64::from(u32::try_from(x.len()).unwrap()) + 1.0;
        let limit = 16.0 * turns * T::EPSILON.to_f64() * size;
        let expected: Vec<f64> = common::list(r.value);
        let got = out.iter().flat_map(|v| [v.re.to_f64(), v.im.to_f64()]);
        for (g, e) in got.zip(expected) {
            assert!((g - e).abs() <= limit, "{g} {e} {limit}");
        }
    }
}

#[test]
fn czt_replays_the_fixtures() {
    replay::<f64>();
    replay::<f32>();
}

#[cfg(test)]
fn signal(n: usize, seed: u32) -> Vec<Complex<f64>> {
    let mut state = seed.wrapping_mul(2_654_435_761).wrapping_add(12_345);
    let mut next = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(state >> 8) / f64::from(1_u32 << 24) - 0.5
    };
    (0..n).map(|_| Complex::new(next(), next())).collect()
}

#[test]
fn czt_agrees_with_czt_direct_for_lengths_1_to_70() {
    for n in 1..=70_usize {
        let x = signal(n, u32::try_from(n).unwrap());
        for (start, step, m) in [(0.0, 0.015_625, 70), (-0.3, 0.0123, 9), (0.4, -0.37, 33)] {
            let fast = run(&x, start, step, m);
            let mut slow = vec![Complex::ZERO; m];
            czt_direct(&x, start, step, &mut slow).unwrap();
            let scale = x.iter().map(|v| v.re.hypot(v.im)).sum();
            let limit = budget::limit::<f64>("czt", n, m, scale).min(1e-11);
            for (f, s) in fast.iter().zip(&slow) {
                assert!(
                    (f.re - s.re).abs() < limit && (f.im - s.im).abs() < limit,
                    "n={}, m={}, re={}, im={}, limit={}",
                    x.len(),
                    fast.len(),
                    (f.re - s.re).abs(),
                    (f.im - s.im).abs(),
                    limit
                );
            }
        }
    }
}

#[test]
fn czt_keeps_the_phase_for_n_4096() {
    let x = signal(4096, 7);
    let step = 0.0002;
    let fast = run(&x, 0.1, step, 4096);
    let mut slow = vec![Complex::ZERO; 3];
    // Only the last frequencies: the largest k, where the chirp phase is hardest.
    let start = 0.1 + 4093.0 * step;
    czt_direct(&x, start, step, &mut slow).unwrap();
    let scale = x.iter().map(|v| v.re.hypot(v.im)).sum();
    let limit = budget::limit::<f64>("czt_direct", x.len(), slow.len(), scale).min(1e-9);
    for (f, s) in fast[4093..].iter().zip(&slow) {
        assert!(
            (f.re - s.re).abs() < limit && (f.im - s.im).abs() < limit,
            "n={}, m={}, re={}, im={}, limit={}",
            x.len(),
            fast.len(),
            (f.re - s.re).abs(),
            (f.im - s.im).abs(),
            limit
        );
    }
}

#[test]
fn input_rules() {
    let one = [Complex::new(1.0, 0.0)];
    let mut out = [Complex::ZERO; 2];
    let mut scratch = [Complex::ZERO; 8];
    let mut short = [Complex::ZERO; 3];
    assert!(czt(&[], 0.0, 0.5, &mut out, &mut scratch).is_err());
    let nan = [Complex::new(f64::NAN, 0.0)];
    assert!(czt(&nan, 0.0, 0.5, &mut out, &mut scratch).is_err());
    assert!(czt(&one, 1.5, 0.5, &mut out, &mut scratch).is_err());
    assert!(czt(&one, 0.0, f64::NAN, &mut out, &mut scratch).is_err());
    let e = czt(&one, 0.0, 0.5, &mut out, &mut short).unwrap_err();
    assert_eq!(
        e,
        Error::Length {
            name: "scratch",
            expected: 4,
            found: 3
        }
    );
    assert_eq!(out, [Complex::ZERO; 2]);
    assert_eq!(czt_scratch_len(usize::MAX, 2), None);
    assert_eq!(czt_scratch_len(0, 2), None);
}
