//! Spiral fixtures, unit-circle properties and input rules.

#[cfg(test)]
mod budget;
#[cfg(test)]
mod common;

use ricemath_czt::{Complex, Error, Float, czt, czt_scratch_len, czt_spiral};

#[cfg(test)]
fn run<T: Float>(x: &[Complex<T>], a: Complex<T>, w: Complex<T>, m: usize) -> Vec<Complex<T>> {
    let mut out = vec![Complex::ZERO; m];
    let mut scratch = vec![Complex::ZERO; m];
    czt_spiral(x, a, w, &mut out, &mut scratch).unwrap();
    out
}

#[cfg(test)]
fn replay<T: Float>() {
    let rows = common::rows("czt_spiral");
    assert_eq!(rows.len(), 18);
    for row in rows {
        assert_eq!(row.error, "");
        let number = |i: usize| T::from_f64(row.args[i].parse().unwrap());
        let parts: Vec<f64> = common::list(row.args[5]);
        let x: Vec<_> = parts
            .chunks(2)
            .map(|p| Complex::new(T::from_f64(p[0]), T::from_f64(p[1])))
            .collect();
        let out = run(
            &x,
            Complex::new(number(0), number(1)),
            Complex::new(number(2), number(3)),
            row.args[4].parse().unwrap(),
        );
        let expected: Vec<f64> = common::list(row.value);
        assert_eq!(expected.len(), 2 * out.len());
        let scale: f64 = row.scale.parse().unwrap();
        let length = f64::from(u32::try_from(x.len() * (out.len() + 1)).unwrap());
        let limit = 16.0 * length * T::EPSILON.to_f64() * scale;
        for (got, want) in out
            .iter()
            .flat_map(|v| [v.re.to_f64(), v.im.to_f64()])
            .zip(expected)
        {
            assert!((got - want).abs() <= limit, "{got} {want} {limit}");
        }
    }
}

#[test]
fn spiral_replays_every_fixture_in_both_types() {
    replay::<f64>();
    replay::<f32>();
}

#[cfg(test)]
fn unit<T: Float>(cycles: f64) -> Complex<T> {
    let (sin, cos) = T::from_f64(core::f64::consts::TAU * cycles).sin_cos();
    Complex::new(cos, sin)
}

#[cfg(test)]
fn circle<T: Float>() {
    for n in [1_u32, 7, 23, 67] {
        let x: Vec<_> = (0..n).map(|i| unit::<T>(f64::from(i) * 0.17)).collect();
        for m in [0, 1, 2, 19, 37] {
            for (start, step) in [(0.0, 0.0), (-0.3, 0.0123), (0.4, -0.37)] {
                let got = run(&x, unit(start), unit(-step), m);
                if m == 0 {
                    continue;
                }
                let mut expected = vec![Complex::ZERO; m];
                let mut scratch = vec![Complex::ZERO; czt_scratch_len(x.len(), m).unwrap()];
                czt(
                    &x,
                    T::from_f64(start),
                    T::from_f64(step),
                    &mut expected,
                    &mut scratch,
                )
                .unwrap();
                let scale = x.iter().map(|v| v.re.to_f64().hypot(v.im.to_f64())).sum();
                let limit = budget::limit::<T>("czt_spiral", x.len(), m, scale);
                for (g, e) in got.iter().zip(expected) {
                    assert!((g.re.to_f64() - e.re.to_f64()).abs() <= limit);
                    assert!((g.im.to_f64() - e.im.to_f64()).abs() <= limit);
                }
            }
        }
    }
}

#[test]
fn unit_circle_agrees_with_czt_at_other_sizes() {
    circle::<f64>();
    circle::<f32>();
}

#[cfg(test)]
fn named(error: Error, name: &str) {
    match error {
        Error::InvalidInput { name: got, .. } | Error::Length { name: got, .. } => {
            assert_eq!(got, name);
        }
        other => panic!("unexpected error: {other}"),
    }
}

#[test]
fn invalid_arguments_name_the_argument_and_keep_output() {
    let one = Complex::new(1.0, 0.0);
    let sentinel = Complex::new(7.0, -2.0);
    let mut out = [sentinel; 3];
    let mut scratch = [Complex::ZERO; 4];
    for bad in [
        Complex::ZERO,
        Complex::new(f64::NAN, 0.0),
        Complex::new(0.0, f64::INFINITY),
        Complex::new(f64::NEG_INFINITY, 1.0),
        Complex::new(1.0, f64::NAN),
    ] {
        named(
            czt_spiral(&[one], bad, one, &mut out, &mut scratch).unwrap_err(),
            "a",
        );
        named(
            czt_spiral(&[one], one, bad, &mut out, &mut scratch).unwrap_err(),
            "w",
        );
        assert_eq!(out, [sentinel; 3]);
    }
    for x in [
        &[][..],
        &[Complex::new(f64::NAN, 0.0)][..],
        &[Complex::new(0.0, f64::INFINITY)][..],
    ] {
        named(
            czt_spiral(x, one, one, &mut out, &mut scratch).unwrap_err(),
            "x",
        );
        assert_eq!(out, [sentinel; 3]);
    }
    for len in 0..out.len() {
        assert_eq!(
            czt_spiral(&[one], one, one, &mut out, &mut scratch[..len]),
            Err(Error::Length {
                name: "scratch",
                expected: 3,
                found: len
            })
        );
        assert_eq!(out, [sentinel; 3]);
    }
    czt_spiral(&[one], one, one, &mut [], &mut []).unwrap();
}

#[cfg(test)]
fn extremes<T: Float>(large: f64, small: f64) {
    let one = Complex::new(T::ONE, T::ZERO);
    let huge = Complex::new(T::from_f64(large), T::ZERO);
    let tiny = Complex::new(T::from_f64(small), T::ZERO);
    let mut out = [one; 4];
    let mut scratch = [Complex::ZERO; 5];
    for (x, a, w) in [
        (&[one, one][..], tiny, one),
        (&[one, one][..], one, huge),
        (&[huge, huge][..], one, one),
        (
            &[one, one, one][..],
            Complex::new(T::from_f64(1.0 / large), T::ZERO),
            one,
        ),
    ] {
        assert_eq!(
            czt_spiral(x, a, w, &mut out, &mut scratch),
            Err(Error::Overflow {
                function: "czt_spiral"
            })
        );
        assert_eq!(out, [one; 4]);
    }
    // No inverse or nonconstant power is needed for a one-sample signal.
    czt_spiral(&[one], tiny, huge, &mut out, &mut scratch).unwrap();
    assert_eq!(out, [one; 4]);
    // Scaling the inverse must not square an extreme component.
    let got = run(&[Complex::ZERO, one], huge, one, 1);
    assert!(got[0].re > T::ZERO && got[0].re.is_finite());
    let got = run(&[one, one], one, tiny, 4);
    assert!(got.iter().all(|v| v.re.is_finite() && v.im.is_finite()));
}

#[test]
fn powers_and_sums_report_overflow_in_both_types() {
    extremes::<f64>(f64::MAX, f64::from_bits(1));
    extremes::<f32>(f64::from(f32::MAX), f64::from(f32::from_bits(1)));
}

#[cfg(test)]
fn impulse<T: Float>() {
    for n in [5_usize, 11, 29] {
        for index in [0, 1, n - 1] {
            let mut x = vec![Complex::ZERO; n];
            x[index] = Complex::new(T::ONE, T::ZERO);
            for m in [3, 7, 11] {
                for w in [0.5_f64, 1.0, 1.25] {
                    let got = run(
                        &x,
                        Complex::new(T::ZERO, T::from_f64(2.0)),
                        Complex::new(T::from_f64(w), T::ZERO),
                        m,
                    );
                    for (k, value) in got.iter().enumerate() {
                        let radius = (w.powi(i32::try_from(k).unwrap()) / 2.0)
                            .powi(i32::try_from(index).unwrap());
                        let (real, imag) = match index % 4 {
                            0 => (radius, 0.0),
                            1 => (0.0, -radius),
                            2 => (-radius, 0.0),
                            _ => (0.0, radius),
                        };
                        let limit = 8.0
                            * f64::from(u32::try_from(n * (m + 1)).unwrap())
                            * T::EPSILON.to_f64()
                            * radius.max(1.0);
                        let limit =
                            budget::checked::<T>("czt_spiral", n, m, radius.max(1.0), limit);
                        assert!((value.re.to_f64() - real).abs() <= limit);
                        assert!((value.im.to_f64() - imag).abs() <= limit);
                    }
                }
            }
        }
    }
}

#[test]
fn impulses_follow_growing_and_shrinking_spirals_at_other_sizes() {
    impulse::<f64>();
    impulse::<f32>();
}
