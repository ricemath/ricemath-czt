//! The fractional Fourier transform, the band spectrum, batches and the uncertainty functions.

use ricemath_czt::{
    Complex, Error, Uncertainty, amplitude_phase_std, czt, czt_batch, czt_direct, czt_scratch_len,
    czt_u, czt_u_scratch_len, dtft_band, dtft_band_real, dtft_band_real_u, dtft_band_u, frft,
    frft_inverse, frft_u, zoom_fft, zoom_fft_u,
};

#[cfg(test)]
fn signal(n: usize, seed: u32) -> Vec<Complex<f64>> {
    let mut state = seed.wrapping_mul(2_654_435_761).wrapping_add(12_345);
    let mut next = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(state >> 8) / f64::from(1_u32 << 24) - 0.5
    };
    (0..n).map(|_| Complex::new(next(), next())).collect()
}

#[cfg(test)]
fn sigmas(n: usize, seed: u32) -> Vec<Complex<f64>> {
    signal(n, seed)
        .iter()
        .map(|v| Complex::new(v.re.abs() + 0.01, v.im.abs() + 0.02))
        .collect()
}

/// The variances by the direct sum of squares of the kernel.
#[cfg(test)]
fn direct(sd: &[Complex<f64>], n: usize, start: f64, step: f64, m: usize) -> Vec<[f64; 3]> {
    let float = |i: usize| f64::from(u32::try_from(i).unwrap());
    (0..m)
        .map(|k| {
            let mut v = [0.0; 3];
            for j in 0..n {
                let s = if sd.len() == 1 { sd[0] } else { sd[j] };
                let t = -core::f64::consts::TAU * float(j) * (start + float(k) * step);
                let (sin, cos) = t.sin_cos();
                // Re y = c xr - s xi, Im y = s xr + c xi, with c = cos t, s = sin t.
                v[0] += (cos * s.re).powi(2) + (sin * s.im).powi(2);
                v[1] += (sin * s.re).powi(2) + (cos * s.im).powi(2);
                v[2] += cos * sin * (s.re * s.re - s.im * s.im);
            }
            v
        })
        .collect()
}

#[cfg(test)]
fn close(got: &[Uncertainty<f64>], want: &[[f64; 3]]) {
    for (g, w) in got.iter().zip(want) {
        for (a, b) in [(g.var_re, w[0]), (g.var_im, w[1]), (g.cov, w[2])] {
            assert!((a - b).abs() <= 1e-12 * (1.0 + b.abs()), "{a} {b}");
        }
    }
}

#[test]
fn frft_with_alpha_one_over_n_is_the_dft() {
    let x = signal(12, 1);
    let mut want = vec![Complex::ZERO; 12];
    czt_direct(&x, 0.0, 1.0 / 12.0, &mut want).unwrap();
    let mut got = vec![Complex::ZERO; 12];
    let mut scratch = vec![Complex::ZERO; czt_scratch_len(12, 12).unwrap()];
    frft(&x, 1.0 / 12.0, &mut got, &mut scratch).unwrap();
    for (g, w) in got.iter().zip(&want) {
        assert!((g.re - w.re).abs() < 1e-12 && (g.im - w.im).abs() < 1e-12);
    }
    let mut back = vec![Complex::ZERO; 12];
    frft_inverse(&got, 1.0 / 12.0, &mut back, &mut scratch).unwrap();
    for (b, v) in back.iter().zip(&x) {
        assert!((b.re - v.re).abs() < 1e-12 && (b.im - v.im).abs() < 1e-12);
    }
    let e = frft_inverse(&got, 0.1, &mut back, &mut scratch).unwrap_err();
    assert!(matches!(e, Error::InvalidInput { name: "alpha", .. }));
}

#[test]
fn dtft_band_matches_czt_for_complex_and_real() {
    let x = signal(9, 2);
    let mut a = vec![Complex::ZERO; 5];
    let mut b = vec![Complex::ZERO; 5];
    let mut scratch = vec![Complex::ZERO; 64];
    czt(&x, 0.1, 0.03, &mut a, &mut scratch).unwrap();
    dtft_band(&x, 0.1, 0.03, &mut b, &mut scratch).unwrap();
    assert_eq!(a, b);
    let real: Vec<f64> = x.iter().map(|v| v.re).collect();
    let cx: Vec<Complex<f64>> = real.iter().map(|&v| Complex::new(v, 0.0)).collect();
    czt(&cx, 0.1, 0.03, &mut a, &mut scratch).unwrap();
    dtft_band_real(&real, 0.1, 0.03, &mut b, &mut scratch).unwrap();
    assert_eq!(a, b);
}

#[test]
fn czt_batch_rows_have_the_bits_of_czt() {
    let (n, m, rows) = (7, 5, 4);
    let x = signal(n * rows, 3);
    let mut out = vec![Complex::ZERO; m * rows];
    let mut scratch = vec![Complex::ZERO; czt_scratch_len(n, m).unwrap()];
    czt_batch(&x, n, 0.05, 0.02, &mut out, m, &mut scratch).unwrap();
    for (r, row) in x.chunks(n).enumerate() {
        let mut one = vec![Complex::ZERO; m];
        czt(row, 0.05, 0.02, &mut one, &mut scratch).unwrap();
        assert_eq!(one, out[r * m..(r + 1) * m]);
    }
    let e = czt_batch(&x[..n * rows - 1], n, 0.0, 0.1, &mut out, m, &mut scratch).unwrap_err();
    assert!(matches!(e, Error::Length { name: "x", .. }));
}

#[test]
fn u_variances_match_the_direct_sum_and_values_keep_their_bits() {
    let (n, m) = (11, 6);
    let x = signal(n, 4);
    let sd = sigmas(n, 5);
    let mut scratch = vec![Complex::ZERO; czt_u_scratch_len(n, m).unwrap()];
    let mut var = vec![Uncertainty::ZERO; m];
    let mut plain = vec![Complex::ZERO; m];
    let mut out = vec![Complex::ZERO; m];

    czt(&x, 0.3, 0.07, &mut plain, &mut scratch).unwrap();
    czt_u(&x, &sd, 0.3, 0.07, &mut out, &mut var, &mut scratch).unwrap();
    assert_eq!(plain, out);
    close(&var, &direct(&sd, n, 0.3, 0.07, m));

    // A start and a step whose doubles are above one: the doubled values are wrapped.
    czt_u(&x, &sd[..1], -0.8, 0.9, &mut out, &mut var, &mut scratch).unwrap();
    close(&var, &direct(&sd[..1], n, -0.8, 0.9, m));

    frft(&x, 0.09, &mut plain, &mut scratch).unwrap();
    frft_u(&x, &sd, 0.09, &mut out, &mut var, &mut scratch).unwrap();
    assert_eq!(plain, out);
    close(&var, &direct(&sd, n, 0.0, 0.09, m));

    dtft_band(&x, 0.2, 0.01, &mut plain, &mut scratch).unwrap();
    dtft_band_u(&x, &sd, 0.2, 0.01, &mut out, &mut var, &mut scratch).unwrap();
    assert_eq!(plain, out);
    close(&var, &direct(&sd, n, 0.2, 0.01, m));

    let real: Vec<f64> = x.iter().map(|v| v.re).collect();
    let rsd: Vec<f64> = sd.iter().map(|v| v.re).collect();
    let rsd_c: Vec<Complex<f64>> = rsd.iter().map(|&v| Complex::new(v, 0.0)).collect();
    dtft_band_real(&real, 0.2, 0.01, &mut plain, &mut scratch).unwrap();
    dtft_band_real_u(&real, &rsd, 0.2, 0.01, &mut out, &mut var, &mut scratch).unwrap();
    assert_eq!(plain, out);
    close(&var, &direct(&rsd_c, n, 0.2, 0.01, m));

    zoom_fft(&real, 1.0, 3.0, 8.0, true, &mut plain, &mut scratch).unwrap();
    zoom_fft_u(
        &real,
        &rsd,
        1.0,
        3.0,
        8.0,
        true,
        &mut out,
        &mut var,
        &mut scratch,
    )
    .unwrap();
    assert_eq!(plain, out);
    close(&var, &direct(&rsd_c, n, 1.0 / 8.0, (2.0 / 8.0) / 5.0, m));
}

#[test]
fn zero_std_dev_gives_zero_uncertainty() {
    let x = signal(8, 6);
    let mut scratch = vec![Complex::ZERO; czt_u_scratch_len(8, 4).unwrap()];
    let one = Uncertainty {
        var_re: 1.0,
        var_im: 1.0,
        cov: 1.0,
    };
    let mut var = vec![one; 4];
    let mut out = vec![Complex::ZERO; 4];
    czt_u(
        &x,
        &[Complex::ZERO],
        0.0,
        0.1,
        &mut out,
        &mut var,
        &mut scratch,
    )
    .unwrap();
    assert!(var.iter().all(|u| *u == Uncertainty::ZERO));
}

#[test]
fn bad_std_dev_names_std_dev() {
    let x = signal(4, 7);
    let mut scratch = vec![Complex::ZERO; 64];
    let mut var = vec![Uncertainty::ZERO; 2];
    let mut out = vec![Complex::ZERO; 2];
    let ok = Complex::new(0.1, 0.1);
    let cases: Vec<Vec<Complex<f64>>> = vec![
        vec![ok, ok, ok, Complex::new(-0.1, 0.0)],
        vec![ok, ok, ok, Complex::new(0.0, f64::NAN)],
        vec![ok, ok, ok, Complex::new(f64::INFINITY, 0.0)],
        vec![ok, ok],
        vec![],
    ];
    for sd in cases {
        let e = czt_u(&x, &sd, 0.0, 0.1, &mut out, &mut var, &mut scratch).unwrap_err();
        assert!(e.to_string().starts_with("std_dev"), "{e}");
        let e = frft_u(&x, &sd, 0.1, &mut out, &mut var, &mut scratch).unwrap_err();
        assert!(e.to_string().starts_with("std_dev"), "{e}");
        let e = dtft_band_u(&x, &sd, 0.0, 0.1, &mut out, &mut var, &mut scratch).unwrap_err();
        assert!(e.to_string().starts_with("std_dev"), "{e}");
    }
    let real = [1.0, 2.0, 3.0, 4.0];
    for sd in [vec![-1.0], vec![f64::NAN], vec![0.1, 0.1], vec![]] {
        let e =
            dtft_band_real_u(&real, &sd, 0.0, 0.1, &mut out, &mut var, &mut scratch).unwrap_err();
        assert!(e.to_string().starts_with("std_dev"), "{e}");
        let e = zoom_fft_u(
            &real,
            &sd,
            1.0,
            2.0,
            8.0,
            true,
            &mut out,
            &mut var,
            &mut scratch,
        )
        .unwrap_err();
        assert!(e.to_string().starts_with("std_dev"), "{e}");
    }
    assert_eq!(out, vec![Complex::ZERO; 2]);
}

#[test]
fn amplitude_and_phase_helper_flags_zero() {
    let u = Uncertainty {
        var_re: 0.01,
        var_im: 0.04,
        cov: 0.0,
    };
    let (a, p) = amplitude_phase_std(Complex::new(0.0, 2.0), u).unwrap();
    assert!((a - 0.2_f64).abs() < 1e-12 && (p - 0.1_f64).abs() < 1e-12);
    let e = amplitude_phase_std(Complex::new(0.1, 0.0), u).unwrap_err();
    assert!(matches!(e, Error::InvalidInput { name: "y", .. }));
}
