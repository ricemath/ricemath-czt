//! The seed functions against the fixtures.

#[cfg(test)]
mod common;

use ricemath_czt::{Complex, Float, czt_direct};

#[cfg(test)]
fn replay<T: Float>() {
    let rows = common::rows("czt");
    assert!(rows.len() > 25);
    for r in rows {
        let number = |i: usize| T::from_f64(r.args[i].parse().unwrap());
        let complex = |text| {
            let parts: Vec<f64> = common::list(text);
            let pair = |p: &[f64]| Complex::new(T::from_f64(p[0]), T::from_f64(p[1]));
            parts.chunks(2).map(pair).collect::<Vec<_>>()
        };
        let x = complex(r.args[3]);
        let mut out = vec![Complex::ZERO; r.args[2].parse().unwrap()];
        czt_direct(&x, number(0), number(1), &mut out).unwrap();
        // Each term has a phase error of at most a few epsilon for each turn.
        let size: f64 = r.scale.parse().unwrap();
        let turns = f64::from(u32::try_from(x.len()).unwrap()) + 1.0;
        let limit = 8.0 * turns * T::EPSILON.to_f64() * size;
        let expected: Vec<f64> = common::list(r.value);
        let got = out.iter().flat_map(|v| [v.re.to_f64(), v.im.to_f64()]);
        for (g, e) in got.zip(expected) {
            assert!((g - e).abs() <= limit, "{g} {e} {limit}");
        }
    }
}

#[test]
fn czt_direct_replays_the_fixtures() {
    replay::<f64>();
    replay::<f32>();
}

#[test]
fn input_rules() {
    let one = [Complex::new(1.0, 0.0)];
    let mut out = [Complex::ZERO; 2];
    assert!(czt_direct(&[], 0.0, 0.5, &mut out).is_err());
    assert!(czt_direct(&[Complex::new(f64::NAN, 0.0)], 0.0, 0.5, &mut out).is_err());
    assert!(czt_direct(&one, 1.5, 0.5, &mut out).is_err());
    assert!(czt_direct(&one, 0.0, f64::NAN, &mut out).is_err());
    assert_eq!(out, [Complex::ZERO; 2]);
}
