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
    let (real, sr) = real_inputs();
    for mode in 0..5 {
        let mut value = [Complex::ZERO; 7];
        let mut plain = value;
        let mut variance = [zero_variance(); 7];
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

#[cfg(test)]
fn zero_variance<T: ricemath_czt::Float>() -> Variance<T> {
    Variance {
        re: T::ZERO,
        im: T::ZERO,
        cov: T::ZERO,
    }
}

#[cfg(test)]
fn real_inputs() -> ([f64; 3], [f64; 3]) {
    ([1.0, 2.0, -3.0], [0.2, 0.1, 0.4])
}

#[test]
fn given_f32_values_uncertainty_and_batches_keep_bits() {
    let x = [
        Complex::new(1.1_f32, -0.3),
        Complex::new(-2.0, 0.7),
        Complex::new(0.2, 0.9),
    ];
    let sigma = [Complex::new(0.2_f32, 0.1); 3];
    let mut value = [Complex::ZERO; 5];
    let mut plain = value;
    let mut variance = [zero_variance(); 5];
    let mut work = [Complex::ZERO; 64];
    for (start, step) in [(0.9_f32, -0.7_f32), (-1.0, 1.0), (0.0, 0.0)] {
        czt(&x, start, step, &mut plain, &mut work).unwrap();
        czt_u(
            &x,
            &sigma,
            start,
            step,
            &mut value,
            &mut variance,
            &mut work,
        )
        .unwrap();
        let sig64 = sigma.map(|v| Complex::new(f64::from(v.re), f64::from(v.im)));
        for (k, ((a, b), v)) in value.iter().zip(plain).zip(variance).enumerate() {
            assert_eq!(
                (a.re.to_bits(), a.im.to_bits()),
                (b.re.to_bits(), b.im.to_bits())
            );
            let expected = direct_variance(
                &sig64,
                f64::from(start),
                f64::from(step),
                u32::try_from(k).unwrap(),
            );
            assert!((f64::from(v.re) - expected.re).abs() < 1e-7);
            assert!((f64::from(v.im) - expected.im).abs() < 1e-7);
            assert!((f64::from(v.cov) - expected.cov).abs() < 1e-7);
        }
        let batch: Vec<_> = x.iter().chain(&x).copied().collect();
        let mut out = [Complex::ZERO; 10];
        czt_batch(&batch, 3, start, step, &mut out, &mut work).unwrap();
        for row in out.chunks(5) {
            assert_eq!(row, plain);
        }
    }
}

#[test]
fn given_empty_outputs_and_bad_shapes_errors_are_atomic() {
    let x = [Complex::new(1.0_f64, 0.0); 3];
    let mut out = [Complex::new(9.0, 8.0); 4];
    let mut variance = [zero_variance(); 4];
    let mut work = [Complex::ZERO; 64];
    for n in [0, 2, 4] {
        assert!(czt_batch(&x, n, 0.0, 0.1, &mut out, &mut work).is_err());
        assert_eq!(out, [Complex::new(9.0, 8.0); 4]);
    }
    assert!(czt_batch(&x, 1, 0.0, 0.1, &mut out, &mut work).is_err());
    assert!(czt_batch(&x, 3, 0.0, 0.1, &mut out, &mut []).is_err());
    assert!(frft(&x, f64::NAN, &mut out, &mut work).is_err());
    assert!(frft_inverse(&x, &mut out, &mut work).is_err());
    assert!(dtft_band(&[f64::INFINITY], 0.0, 0.1, &mut out, &mut work).is_err());
    assert!(dtft_band(&[1.0], 0.0, 0.1, &mut out, &mut []).is_err());
    assert!(
        czt_u(
            &x,
            &[Complex::ZERO],
            0.0,
            0.1,
            &mut out,
            &mut variance[..3],
            &mut work
        )
        .is_err()
    );
    assert!(
        czt_u(
            &x,
            &[Complex::ZERO],
            0.0,
            0.1,
            &mut out,
            &mut variance,
            &mut []
        )
        .is_err()
    );
    assert_eq!(out, [Complex::new(9.0, 8.0); 4]);
    czt_batch(&x, 3, 0.0, 0.1, &mut [], &mut []).unwrap();
    dtft_band(&[1.0], 0.0, 0.1, &mut [], &mut []).unwrap();
    czt_u(&x, &[Complex::ZERO], 0.0, 0.1, &mut [], &mut [], &mut []).unwrap();
    assert!(dtft_band::<f64, f64>(&[], 0.0, 0.1, &mut [], &mut []).is_err());
    assert!(dtft_band(&[f64::NAN], 0.0, 0.1, &mut [], &mut []).is_err());
}

#[test]
fn given_exact_scratch_sizes_and_closed_zoom_uncertainty() {
    let (real, sigma) = real_inputs();
    let mut out = [Complex::ZERO; 7];
    let mut plain = out;
    let mut variance = [zero_variance(); 7];
    // n=3, m=7: convolution 16, FFT scratch 32; total 42.
    let mut work = [Complex::ZERO; 42];
    zoom_fft_u(
        &real,
        &sigma,
        1.0,
        4.0,
        8.0,
        true,
        (&mut out, &mut variance),
        &mut work,
    )
    .unwrap();
    zoom_fft(&real, 1.0, 4.0, 8.0, true, &mut plain, &mut work).unwrap();
    compare_uncertainty(
        &out,
        &plain,
        &variance,
        &sigma.map(|s| Complex::new(s, 0.0)),
        0.125,
        0.0625,
    );
    assert!(
        zoom_fft_u(
            &real,
            &sigma,
            1.0,
            4.0,
            8.0,
            true,
            (&mut out, &mut variance),
            &mut work[..41]
        )
        .is_err()
    );
    let x = real.map(|r| Complex::new(r, 0.0));
    czt_batch(&x, 3, 0.125, 0.0625, &mut out, &mut work).unwrap();
    assert_eq!(out, plain);
}

#[test]
fn given_first_derivatives_amplitude_phase_matches_seeded_monte_carlo() {
    let mean = Complex::new(3.0_f64, 4.0);
    let variance = Variance {
        re: 1e-6,
        im: 4e-6,
        cov: 1e-6,
    };
    let (amplitude_u, phase_u) = amplitude_phase_u(mean, variance).unwrap();
    let mut seed = 7_u32;
    let mut uniform = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (f64::from(seed) + 0.5) / 4_294_967_296.0
    };
    let mut sums = [0.0; 4];
    let count = 30_000_u32;
    for _ in 0..count {
        let radius = (-2.0 * uniform().ln()).sqrt();
        let angle = core::f64::consts::TAU * uniform();
        let z0 = radius * angle.cos();
        let z1 = radius * angle.sin();
        let re = mean.re + 0.001 * z0;
        let im = mean.im + 0.001 * z0 + 0.000_003_f64.sqrt() * z1;
        let amplitude = re.hypot(im) - 5.0;
        let phase = im.atan2(re) - mean.im.atan2(mean.re);
        sums[0] += amplitude;
        sums[1] += amplitude * amplitude;
        sums[2] += phase;
        sums[3] += phase * phase;
    }
    let n = f64::from(count);
    let observed_a = (sums[1] / n - (sums[0] / n).powi(2)).sqrt();
    let observed_p = (sums[3] / n - (sums[2] / n).powi(2)).sqrt();
    assert!((observed_a / amplitude_u - 1.0).abs() < 0.025);
    assert!((observed_p / phase_u - 1.0).abs() < 0.025);
    assert!(amplitude_phase_u(Complex::new(f64::NAN, 0.0), variance).is_err());
    assert!(
        amplitude_phase_u(
            mean,
            Variance {
                cov: 1.0,
                ..variance
            }
        )
        .is_err()
    );
}
