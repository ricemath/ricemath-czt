//! The C exports of the fractional, band, batch and uncertainty functions: same bits as Rust, and errors.

use core::ptr::null_mut;
use ricemath_czt::{Complex, Variance, amplitude_phase_u};
use ricemath_czt_capi::*;

/// A detail record that is not yet written.
#[cfg(test)]
fn blank() -> Detail {
    Detail {
        kind: -1,
        name: [0; 32],
        reason: [0; 64],
    }
}

/// A test signal.
#[cfg(test)]
fn signal(n: u32) -> Vec<Complex<f64>> {
    (0..n)
        .map(|j| Complex::new(f64::from(j).sin(), f64::from(j).cos()))
        .collect()
}

#[test]
fn given_c_calls_when_run_then_values_have_the_bits_of_rust() {
    let x = signal(6);
    let sigma = [Complex::new(0.1, 0.2); 6];
    let mut scratch = vec![Complex::<f64>::ZERO; 256];
    let mut want = vec![Complex::<f64>::ZERO; 6];
    let mut got = want.clone();
    let mut var = vec![
        Variance {
            re: 0.0,
            im: 0.0,
            cov: 0.0
        };
        6
    ];
    ricemath_czt::frft(&x, 1.0 / 6.0, &mut want, &mut scratch).unwrap();
    // SAFETY: all pointers are live and do not overlap.
    let s = unsafe {
        rm_czt_frft(
            x.as_ptr(),
            6,
            1.0 / 6.0,
            got.as_mut_ptr(),
            6,
            scratch.as_mut_ptr(),
            256,
            null_mut(),
        )
    };
    assert_eq!((s, &got), (0, &want));
    // SAFETY: as above.
    let s = unsafe {
        rm_czt_frft_u(
            x.as_ptr(),
            6,
            sigma.as_ptr(),
            6,
            1.0 / 6.0,
            got.as_mut_ptr(),
            6,
            var.as_mut_ptr(),
            6,
            scratch.as_mut_ptr(),
            256,
            null_mut(),
        )
    };
    assert_eq!((s, &got), (0, &want));
    assert!(var.iter().all(|v| v.re > 0.0));
    ricemath_czt::czt_batch(&x, 3, 0.0, 0.25, &mut want, &mut scratch).unwrap();
    // SAFETY: as above.
    let s = unsafe {
        rm_czt_czt_batch(
            x.as_ptr(),
            6,
            3,
            0.0,
            0.25,
            got.as_mut_ptr(),
            6,
            scratch.as_mut_ptr(),
            256,
            null_mut(),
        )
    };
    assert_eq!((s, &got), (0, &want));
    let r: Vec<f64> = (0..6).map(f64::from).collect();
    ricemath_czt::dtft_band(&r, 0.0, 0.1, &mut want, &mut scratch).unwrap();
    // SAFETY: as above.
    let s = unsafe {
        rm_czt_dtft_band_real(
            r.as_ptr(),
            6,
            0.0,
            0.1,
            got.as_mut_ptr(),
            6,
            scratch.as_mut_ptr(),
            256,
            null_mut(),
        )
    };
    assert_eq!((s, &got), (0, &want));
}

#[test]
fn given_a_bad_std_dev_when_called_then_the_detail_names_std_dev() {
    let x = signal(4);
    let mut out = vec![Complex::<f64>::ZERO; 4];
    let mut var = vec![
        Variance {
            re: 0.0,
            im: 0.0,
            cov: 0.0
        };
        4
    ];
    let mut scratch = vec![Complex::<f64>::ZERO; 256];
    let negative = [Complex::new(-1.0, 0.0)];
    let short = [Complex::new(1.0, 1.0); 2];
    for sigma in [
        &negative[..],
        &short[..],
        &[Complex::new(f64::NAN, 0.0)][..],
    ] {
        let mut detail = blank();
        // SAFETY: all pointers are live and do not overlap.
        let s = unsafe {
            rm_czt_czt_u(
                x.as_ptr(),
                4,
                sigma.as_ptr(),
                sigma.len(),
                0.0,
                0.25,
                out.as_mut_ptr(),
                4,
                var.as_mut_ptr(),
                4,
                scratch.as_mut_ptr(),
                256,
                &raw mut detail,
            )
        };
        assert_ne!(s, 0);
        assert_eq!(&detail.name[..7], b"std_dev");
    }
}

#[test]
fn given_a_value_when_amplitude_phase_u_is_called_then_it_matches_rust() {
    let value = Complex::new(10.0, 0.0);
    let variance = Variance {
        re: 0.01,
        im: 0.04,
        cov: 0.0,
    };
    let (mut a, mut p) = (0.0, 0.0);
    // SAFETY: the pointers are live.
    let s =
        unsafe { rm_czt_amplitude_phase_u(value, variance, &raw mut a, &raw mut p, null_mut()) };
    let want = amplitude_phase_u(value, variance).unwrap();
    assert_eq!(
        (s, a.to_bits(), p.to_bits()),
        (0, want.0.to_bits(), want.1.to_bits())
    );
    let zero = Complex::new(0.0, 0.0);
    // SAFETY: as above.
    let s = unsafe { rm_czt_amplitude_phase_u(zero, variance, &raw mut a, &raw mut p, null_mut()) };
    assert_eq!(s, STATUS_INVALID_INPUT);
}

/// The shared data of the replay tests, for one float type.
macro_rules! fixture {
    ($t:ty, $xr:ident, $xc:ident, $good:ident, $bad:ident, $want:ident, $got:ident, $scratch:ident, $var:ident) => {
        let n = 8_usize;
        let $xr: Vec<$t> = (0..8_u8).map(|j| <$t>::from(j).sin() + 1.0).collect();
        let $xc: Vec<Complex<$t>> = $xr.iter().map(|&v| Complex::new(v, 0.5 * v)).collect();
        let $good: Vec<$t> = vec![0.25; n];
        let $bad: Vec<$t> = vec![-1.0; n];
        let mut $want = vec![Complex::<$t>::ZERO; 4];
        let mut $got = $want.clone();
        let mut $scratch = vec![Complex::<$t>::ZERO; 1024];
        let mut $var = vec![
            Variance {
                re: 0.0,
                im: 0.0,
                cov: 0.0
            };
            4
        ];
    };
}

/// One replay of the three band functions with variance, for one float type.
macro_rules! replay_u {
    ($t:ty, $complex:ident, $real:ident, $zoom:ident,
     $band:ident, $band_u:ident, $rband:ident, $rband_u:ident, $zoom_f:ident, $zoom_u:ident) => {
        #[test]
        fn $complex() {
            fixture!($t, xr, xc, good, bad, want, got, scratch, var);
            let good_c = vec![Complex::new(0.25, 0.5); 8];
            let bad_c = vec![Complex::new(-1.0, 0.5); 8];
            let mut detail = blank();
            // SAFETY: all pointers are live and do not overlap.
            unsafe {
                let s = $band(
                    xc.as_ptr(),
                    8,
                    0.0,
                    0.05,
                    want.as_mut_ptr(),
                    4,
                    scratch.as_mut_ptr(),
                    1024,
                    null_mut(),
                );
                assert_eq!(s, 0);
                let s = $band_u(
                    xc.as_ptr(),
                    8,
                    good_c.as_ptr(),
                    8,
                    0.0,
                    0.05,
                    got.as_mut_ptr(),
                    4,
                    var.as_mut_ptr(),
                    4,
                    scratch.as_mut_ptr(),
                    1024,
                    null_mut(),
                );
                assert_eq!((s, &got), (0, &want));
                assert!(var.iter().all(|v| v.re >= 0.0 && v.im >= 0.0));
                let s = $band_u(
                    xc.as_ptr(),
                    8,
                    bad_c.as_ptr(),
                    8,
                    0.0,
                    0.05,
                    got.as_mut_ptr(),
                    4,
                    var.as_mut_ptr(),
                    4,
                    scratch.as_mut_ptr(),
                    1024,
                    &raw mut detail,
                );
                assert_eq!(s, STATUS_INVALID_INPUT);
                assert_eq!(&detail.name[..7], b"std_dev");
            }
            let _ = (xr, good, bad);
        }

        #[test]
        fn $real() {
            fixture!($t, xr, xc, good, bad, want, got, scratch, var);
            let mut detail = blank();
            // SAFETY: all pointers are live and do not overlap.
            unsafe {
                let s = $rband(
                    xr.as_ptr(),
                    8,
                    0.0,
                    0.05,
                    want.as_mut_ptr(),
                    4,
                    scratch.as_mut_ptr(),
                    1024,
                    null_mut(),
                );
                assert_eq!(s, 0);
                let s = $rband_u(
                    xr.as_ptr(),
                    8,
                    good.as_ptr(),
                    8,
                    0.0,
                    0.05,
                    got.as_mut_ptr(),
                    4,
                    var.as_mut_ptr(),
                    4,
                    scratch.as_mut_ptr(),
                    1024,
                    null_mut(),
                );
                assert_eq!((s, &got), (0, &want));
                assert!(var.iter().all(|v| v.re >= 0.0 && v.im >= 0.0));
                let s = $rband_u(
                    xr.as_ptr(),
                    8,
                    bad.as_ptr(),
                    8,
                    0.0,
                    0.05,
                    got.as_mut_ptr(),
                    4,
                    var.as_mut_ptr(),
                    4,
                    scratch.as_mut_ptr(),
                    1024,
                    &raw mut detail,
                );
                assert_eq!(s, STATUS_INVALID_INPUT);
                assert_eq!(&detail.name[..7], b"std_dev");
            }
            let _ = xc;
        }

        #[test]
        fn $zoom() {
            fixture!($t, xr, xc, good, bad, want, got, scratch, var);
            let mut detail = blank();
            // SAFETY: all pointers are live and do not overlap.
            unsafe {
                let s = $zoom_f(
                    xr.as_ptr(),
                    8,
                    0.0,
                    1.0,
                    8.0,
                    0,
                    want.as_mut_ptr(),
                    4,
                    scratch.as_mut_ptr(),
                    1024,
                    null_mut(),
                );
                assert_eq!(s, 0);
                let s = $zoom_u(
                    xr.as_ptr(),
                    8,
                    good.as_ptr(),
                    8,
                    0.0,
                    1.0,
                    8.0,
                    0,
                    got.as_mut_ptr(),
                    4,
                    var.as_mut_ptr(),
                    4,
                    scratch.as_mut_ptr(),
                    1024,
                    null_mut(),
                );
                assert_eq!((s, &got), (0, &want));
                assert!(var.iter().all(|v| v.re >= 0.0 && v.im >= 0.0));
                let s = $zoom_u(
                    xr.as_ptr(),
                    8,
                    bad.as_ptr(),
                    8,
                    0.0,
                    1.0,
                    8.0,
                    0,
                    got.as_mut_ptr(),
                    4,
                    var.as_mut_ptr(),
                    4,
                    scratch.as_mut_ptr(),
                    1024,
                    &raw mut detail,
                );
                assert_eq!(s, STATUS_INVALID_INPUT);
                assert_eq!(&detail.name[..7], b"std_dev");
            }
            let _ = xc;
        }
    };
}

replay_u!(
    f64,
    given_f64_band_u_when_called_then_values_match_and_bad_std_dev_fails,
    given_f64_band_real_u_when_called_then_values_match_and_bad_std_dev_fails,
    given_f64_zoom_u_when_called_then_values_match_and_bad_std_dev_fails,
    rm_czt_dtft_band,
    rm_czt_dtft_band_u,
    rm_czt_dtft_band_real,
    rm_czt_dtft_band_real_u,
    rm_czt_zoom_fft,
    rm_czt_zoom_fft_u
);
replay_u!(
    f32,
    given_f32_band_u_when_called_then_values_match_and_bad_std_dev_fails,
    given_f32_band_real_u_when_called_then_values_match_and_bad_std_dev_fails,
    given_f32_zoom_u_when_called_then_values_match_and_bad_std_dev_fails,
    rm_czt_dtft_band_f32,
    rm_czt_dtft_band_u_f32,
    rm_czt_dtft_band_real_f32,
    rm_czt_dtft_band_real_u_f32,
    rm_czt_zoom_fft_f32,
    rm_czt_zoom_fft_u_f32
);
