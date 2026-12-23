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
    let sigma = vec![Complex::new(0.1, 0.2); 6];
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
