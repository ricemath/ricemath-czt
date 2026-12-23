//! Given transform inputs, verify fractional, band, batch and uncertainty rules.
use ricemath_czt::{
    Complex, Variance, amplitude_phase_u, czt, czt_batch, czt_direct, czt_u, dtft_band,
    dtft_band_u, frft, frft_inverse, frft_u, zoom_fft, zoom_fft_u,
};

#[cfg(test)]
fn close(a: Complex<f64>, b: Complex<f64>) {
    assert!((a.re - b.re).abs() < 2e-11, "{a:?} {b:?}");
    assert!((a.im - b.im).abs() < 2e-11, "{a:?} {b:?}");
}

#[test]
fn given_reciprocal_length_frft_matches_dft_and_inverse() {
    for n in 1..=35_u32 {
        let x: Vec<_> = (0..n)
            .map(|j| Complex::new(f64::from(j).sin(), f64::from(j).cos()))
            .collect();
        let mut actual = vec![Complex::ZERO; x.len()];
        let mut expected = actual.clone();
        let mut scratch = vec![Complex::ZERO; 1024];
        frft(&x, 1.0 / f64::from(n), &mut actual, &mut scratch).unwrap();
        czt_direct(&x, 0.0, 1.0 / f64::from(n), &mut expected).unwrap();
        for (&a, &b) in actual.iter().zip(&expected) {
            close(a, b);
        }
        frft_inverse(&actual, &mut expected, &mut scratch).unwrap();
        for (&a, &b) in x.iter().zip(&expected) {
            close(a, b);
        }
        frft(&x, -0.173, &mut actual, &mut scratch).unwrap();
        czt_direct(&x, 0.0, -0.173, &mut expected).unwrap();
        for (&a, &b) in actual.iter().zip(&expected) {
            close(a, b);
        }
    }
}

#[test]
fn given_batch_each_row_has_identical_czt_bits() {
    for (n, m) in [(1, 1), (3, 7), (8, 2), (17, 31)] {
        let x: Vec<_> = (0..n * 4)
            .map(|j| Complex::new(f64::from(j).sin(), -0.3))
            .collect();
        let mut out = vec![Complex::ZERO; usize::try_from(m * 4).unwrap()];
        let mut scratch = vec![Complex::ZERO; 1024];
        czt_batch(
            &x,
            usize::try_from(n).unwrap(),
            -0.3,
            -0.17,
            &mut out,
            &mut scratch,
        )
        .unwrap();
        for (input, row) in x
            .chunks(usize::try_from(n).unwrap())
            .zip(out.chunks(usize::try_from(m).unwrap()))
        {
            let mut expected = vec![Complex::ZERO; row.len()];
            czt(input, -0.3, -0.17, &mut expected, &mut scratch).unwrap();
            for (a, b) in row.iter().zip(&expected) {
                assert_eq!(
                    (a.re.to_bits(), a.im.to_bits()),
                    (b.re.to_bits(), b.im.to_bits())
                );
            }
        }
    }
}

#[cfg(test)]
fn direct_variance(sigma: &[Complex<f64>], start: f64, step: f64, k: u32) -> Variance<f64> {
    let mut result = Variance {
        re: 0.0,
        im: 0.0,
        cov: 0.0,
    };
    for (j, s) in sigma.iter().enumerate() {
        let phase = -core::f64::consts::TAU
            * f64::from(u32::try_from(j).unwrap())
            * (start + f64::from(k) * step);
        let (sin, cos) = phase.sin_cos();
        result.re += cos * cos * s.re * s.re + sin * sin * s.im * s.im;
        result.im += sin * sin * s.re * s.re + cos * cos * s.im * s.im;
        result.cov += sin * cos * (s.re * s.re - s.im * s.im);
    }
    result
}

#[test]
fn given_uncertainties_all_variants_match_direct_squares_and_value_bits() {
    let (x, sigma) = uncertainty_inputs();
    let real = [1.0, 2.0, -3.0];
    let sr = [0.2, 0.1, 0.4];
    for mode in 0..5 {
        let mut value = [Complex::ZERO; 7];
        let mut plain = value;
        let mut variance = [Variance {
            re: 0.0,
            im: 0.0,
            cov: 0.0,
        }; 7];
        let mut scratch = [Complex::ZERO; 128];
        let (start, step) = if mode == 1 { (0.0, -0.31) } else { (0.2, 0.1) };
        match mode {
            0 => {
                czt(&x, start, step, &mut plain, &mut scratch).unwrap();
                czt_u(
                    &x,
                    &sigma,
                    start,
                    step,
                    &mut value,
                    &mut variance,
                    &mut scratch,
                )
                .unwrap();
            }
            1 => {
                frft(&x, step, &mut plain, &mut scratch).unwrap();
                frft_u(&x, &sigma, step, &mut value, &mut variance, &mut scratch).unwrap();
            }
            2 => {
                dtft_band(&x, start, step, &mut plain, &mut scratch).unwrap();
                dtft_band_u(
                    &x,
                    &sigma,
                    start,
                    step,
                    &mut value,
                    &mut variance,
                    &mut scratch,
                )
                .unwrap();
            }
            3 => {
                dtft_band(&real, start, step, &mut plain, &mut scratch).unwrap();
                dtft_band_u(
                    &real,
                    &sr,
                    start,
                    step,
                    &mut value,
                    &mut variance,
                    &mut scratch,
                )
                .unwrap();
            }
            _ => {
                zoom_fft(&real, 2.0, 9.0, 10.0, false, &mut plain, &mut scratch).unwrap();
                zoom_fft_u(
                    &real,
                    &sr,
                    2.0,
                    9.0,
                    10.0,
                    false,
                    (&mut value, &mut variance),
                    &mut scratch,
                )
                .unwrap();
            }
        }
        let real_sigma = sr.map(|s| Complex::new(s, 0.0));
        compare_uncertainty(
            &value,
            &plain,
            &variance,
            if mode < 3 { &sigma } else { &real_sigma },
            start,
            step,
        );
    }
}

#[test]
fn given_bad_std_dev_errors_name_argument_and_preserve_outputs() {
    let x = [Complex::new(1.0, 0.0); 3];
    for bad in [
        vec![],
        vec![Complex::ZERO; 2],
        vec![Complex::new(-1.0, 0.0)],
        vec![Complex::new(0.0, f64::NAN)],
        vec![Complex::new(f64::INFINITY, 0.0)],
    ] {
        let mut out = [Complex::new(9.0, 8.0); 4];
        let mut var = [Variance {
            re: 1.0,
            im: 2.0,
            cov: 3.0,
        }; 4];
        let mut scratch = [Complex::ZERO; 64];
        for mode in 0..3 {
            let error = match mode {
                0 => czt_u(&x, &bad, 0.0, 0.1, &mut out, &mut var, &mut scratch),
                1 => frft_u(&x, &bad, 0.1, &mut out, &mut var, &mut scratch),
                _ => dtft_band_u(&x, &bad, 0.0, 0.1, &mut out, &mut var, &mut scratch),
            }
            .unwrap_err();
            assert!(error.to_string().contains("std_dev"));
            assert_eq!(out, [Complex::new(9.0, 8.0); 4]);
        }
        let bad_real: Vec<_> = bad
            .iter()
            .map(|v| if v.im.is_nan() { f64::NAN } else { v.re })
            .collect();
        assert!(
            zoom_fft_u(
                &[1.0; 3],
                &bad_real,
                0.0,
                1.0,
                2.0,
                false,
                (&mut out, &mut var),
                &mut scratch
            )
            .unwrap_err()
            .to_string()
            .contains("std_dev")
        );
    }
}

#[test]
fn given_zero_or_broadcast_uncertainty_and_unresolved_amplitude() {
    let mut out = [Complex::ZERO; 3];
    let mut var = [Variance {
        re: 1.0,
        im: 1.0,
        cov: 1.0,
    }; 3];
    let mut scratch = [Complex::ZERO; 64];
    czt_u(
        &[Complex::new(1.0_f64, 0.0); 3],
        &[Complex::ZERO],
        0.1,
        0.2,
        &mut out,
        &mut var,
        &mut scratch,
    )
    .unwrap();
    assert!(
        var.iter()
            .all(|v| v.re == 0.0 && v.im == 0.0 && v.cov == 0.0)
    );
    czt_u(
        &[Complex::new(1.0, 0.0); 3],
        &[Complex::new(0.2, 0.2)],
        0.1,
        0.2,
        &mut out,
        &mut var,
        &mut scratch,
    )
    .unwrap();
    assert!(
        var.iter()
            .all(|v| (v.re - 0.12).abs() < 1e-14 && v.cov.abs() < 1e-14)
    );
    assert!(amplitude_phase_u(Complex::ZERO, var[0]).is_err());
    let (a, p) = amplitude_phase_u(Complex::new(10.0, 0.0), var[0]).unwrap();
    assert!((a - 0.12_f64.sqrt()).abs() < 1e-14);
    assert!((p - 0.12_f64.sqrt() / 10.0).abs() < 1e-14);
}

#[cfg(test)]
fn compare_uncertainty(
    value: &[Complex<f64>],
    plain: &[Complex<f64>],
    variance: &[Variance<f64>],
    sigma: &[Complex<f64>],
    start: f64,
    step: f64,
) {
    for (k, ((v, p), got)) in value.iter().zip(plain).zip(variance).enumerate() {
        assert_eq!(
            (v.re.to_bits(), v.im.to_bits()),
            (p.re.to_bits(), p.im.to_bits())
        );
        let expected = direct_variance(sigma, start, step, u32::try_from(k).unwrap());
        assert!((got.re - expected.re).abs() < 1e-12);
        assert!((got.im - expected.im).abs() < 1e-12);
        assert!((got.cov - expected.cov).abs() < 1e-12);
    }
}

#[cfg(test)]
fn uncertainty_inputs() -> ([Complex<f64>; 3], [Complex<f64>; 3]) {
    let x = [
        Complex::new(1.0_f64, -0.5),
        Complex::new(2.0, 0.1),
        Complex::new(-3.0, 2.0),
    ];
    let sigma = [
        Complex::new(0.2, 0.1),
        Complex::new(0.1, 0.3),
        Complex::new(0.4, 0.2),
    ];
    (x, sigma)
}
