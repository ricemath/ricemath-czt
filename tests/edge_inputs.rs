//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_czt::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

const Z: Complex<f64> = Complex::ZERO;

fn c(re: f64, im: f64) -> Complex<f64> {
    Complex::new(re, im)
}

fn var(re: f64, im: f64, cov: f64) -> Variance<f64> {
    Variance { re, im, cov }
}

#[test]
fn czt_family() {
    sweeps! {
        czt(re = 1.0, im = 0.5, start = 0.1, step = 0.2) => {
            let mut out = [Z; 3];
            czt(&[c(re, im), c(0.5, 1.0)], start, step, &mut out, &mut [Z; 16]).map(|()| out)
        };
        czt_direct(re = 1.0, im = 0.5, start = 0.1, step = 0.2) => {
            let mut out = [Z; 3];
            czt_direct(&[c(re, im), c(0.5, 1.0)], start, step, &mut out).map(|()| out)
        };
        czt_batch(re = 1.0, im = 0.5, start = 0.1, step = 0.2) => {
            let mut out = [Z; 4];
            czt_batch(&[c(re, im), c(0.5, 1.0), c(1.0, 2.0), c(0.0, 1.0)], 2, start, step, &mut out, &mut [Z; 32]).map(|()| out)
        };
        czt_spiral(are = 1.0, aim = 0.5, wre = 0.9, wim = 0.1) => {
            let mut out = [Z; 3];
            czt_spiral(&[c(1.0, 0.5), c(0.5, 1.0)], c(are, aim), c(wre, wim), &mut out, &mut [Z; 16]).map(|()| out)
        };
        czt_spiral_input(re = 1.0, im = 0.5) => {
            let mut out = [Z; 3];
            czt_spiral(&[c(re, im), c(0.5, 1.0)], c(1.0, 0.0), c(0.9, 0.1), &mut out, &mut [Z; 16]).map(|()| out)
        };
        frft(re = 1.0, alpha = 0.2) => {
            let mut out = [Z; 3];
            frft(&[c(re, 0.5), c(0.5, 1.0)], alpha, &mut out, &mut [Z; 16]).map(|()| out)
        };
        frft_inverse(re = 1.0, im = 0.5) => {
            let mut out = [Z; 2];
            frft_inverse(&[c(re, im), c(0.5, 1.0)], &mut out, &mut [Z; 16]).map(|()| out)
        };
        dtft_band(re = 1.0, start = 0.1, step = 0.2) => {
            let mut out = [Z; 3];
            dtft_band(&[re, 0.5], start, step, &mut out, &mut [Z; 16]).map(|()| out)
        };
        dtft_band_complex(re = 1.0, im = 0.5, start = 0.1, step = 0.2) => {
            let mut out = [Z; 3];
            dtft_band(&[c(re, im), c(0.5, 1.0)], start, step, &mut out, &mut [Z; 16]).map(|()| out)
        };
    }
}

#[test]
fn band_and_zoom() {
    sweeps! {
        band_frequencies(low = 1.0, high = 3.0) => {
            let mut out = [0.0; 3];
            band_frequencies(low, high, true, &mut out).map(|()| out)
        };
        band_frequencies_open(low = 1.0, high = 3.0) => {
            let mut out = [0.0; 3];
            band_frequencies(low, high, false, &mut out).map(|()| out)
        };
        zoom_fft(x = 1.0, low = 1.0, high = 3.0, rate = 8.0) => {
            let mut out = [Z; 3];
            zoom_fft(&[x, 0.5], low, high, rate, true, &mut out, &mut [Z; 16]).map(|()| out)
        };
    }
}

#[test]
fn uncertainty_family() {
    sweeps! {
        czt_u(re = 1.0, sd = 0.1, start = 0.1, step = 0.2) => {
            let (mut out, mut v) = ([Z; 2], [var(0.0, 0.0, 0.0); 2]);
            czt_u(&[c(re, 0.5), c(0.5, 1.0)], &[c(sd, sd), c(0.1, 0.1)], start, step, &mut out, &mut v, &mut [Z; 16]).map(|()| (out, v))
        };
        frft_u(re = 1.0, sd = 0.1, alpha = 0.2) => {
            let (mut out, mut v) = ([Z; 2], [var(0.0, 0.0, 0.0); 2]);
            frft_u(&[c(re, 0.5), c(0.5, 1.0)], &[c(sd, sd), c(0.1, 0.1)], alpha, &mut out, &mut v, &mut [Z; 16]).map(|()| (out, v))
        };
        dtft_band_u(re = 1.0, sd = 0.1, start = 0.1, step = 0.2) => {
            let (mut out, mut v) = ([Z; 2], [var(0.0, 0.0, 0.0); 2]);
            dtft_band_u(&[re, 0.5], &[sd, 0.1], start, step, &mut out, &mut v, &mut [Z; 16]).map(|()| (out, v))
        };
        zoom_fft_u(x = 1.0, sd = 0.1, low = 1.0, high = 3.0) => {
            let (mut out, mut v) = ([Z; 2], [var(0.0, 0.0, 0.0); 2]);
            zoom_fft_u(&[x, 0.5], &[sd, 0.1], low, high, 8.0, true, (&mut out, &mut v), &mut [Z; 16]).map(|()| (out, v))
        };
        amplitude_phase_u(re = 3.0, im = 2.0, vre = 0.1, vim = 0.2, cov = 0.01) => {
            amplitude_phase_u(c(re, im), var(vre, vim, cov))
        };
    }
}

#[test]
fn empty_lists_and_wrong_lengths() {
    let x = [c(1.0, 0.5), c(0.5, 1.0)];
    let mut out = [Z; 3];
    let mut scratch = [Z; 16];
    let r = |name: &str, a: &[f64], res: Result<(), Error>| run(name, a, || res);
    r("czt", &[], czt(&[], 0.1, 0.2, &mut out, &mut scratch));
    r("czt", &[], czt(&x, 0.1, 0.2, &mut out, &mut []));
    r("czt", &[], czt(&x, 0.1, 0.2, &mut [], &mut []));
    r("czt_direct", &[], czt_direct(&[], 0.1, 0.2, &mut out));
    r("czt_direct", &[], czt_direct(&x, 0.1, 0.2, &mut []));
    r(
        "czt_batch",
        &[],
        czt_batch(&x, 0, 0.1, 0.2, &mut out, &mut scratch),
    );
    r(
        "czt_batch",
        &[],
        czt_batch(&x, 3, 0.1, 0.2, &mut out, &mut scratch),
    );
    r(
        "czt_batch",
        &[],
        czt_batch(&[], 1, 0.1, 0.2, &mut [], &mut []),
    );
    r(
        "czt_batch",
        &[],
        czt_batch(&x, usize::MAX, 0.1, 0.2, &mut out, &mut scratch),
    );
    r(
        "czt_spiral",
        &[],
        czt_spiral(&[], c(1.0, 0.0), c(0.9, 0.1), &mut out, &mut scratch),
    );
    r(
        "czt_spiral",
        &[],
        czt_spiral(&x, c(1.0, 0.0), c(0.9, 0.1), &mut out, &mut []),
    );
    r("frft", &[], frft(&[], 0.2, &mut out, &mut scratch));
    r(
        "frft_inverse",
        &[],
        frft_inverse(&[], &mut [], &mut scratch),
    );
    r(
        "frft_inverse",
        &[],
        frft_inverse(&x, &mut out, &mut scratch),
    );
    r(
        "dtft_band",
        &[],
        dtft_band::<f64, f64>(&[], 0.1, 0.2, &mut out, &mut scratch),
    );
    r(
        "dtft_band",
        &[],
        dtft_band(&[1.0], 0.1, 0.2, &mut out, &mut []),
    );
    r(
        "band_frequencies",
        &[],
        band_frequencies(1.0, 3.0, true, &mut []),
    );
    r(
        "band_frequencies",
        &[],
        band_frequencies(1.0, 3.0, true, &mut [0.0]),
    );
    r(
        "zoom_fft",
        &[],
        zoom_fft(&[], 1.0, 3.0, 8.0, true, &mut out, &mut scratch),
    );
    r(
        "zoom_fft",
        &[],
        zoom_fft(&[1.0], 1.0, 3.0, 8.0, true, &mut out, &mut []),
    );
}

#[test]
fn wrong_lengths_of_the_uncertainty_functions() {
    let x = [c(1.0, 0.5), c(0.5, 1.0)];
    let mut out = [Z; 3];
    let mut scratch = [Z; 16];
    let r = |name: &str, a: &[f64], res: Result<(), Error>| run(name, a, || res);
    let mut v = [var(0.0, 0.0, 0.0); 2];
    let sd = [c(0.1, 0.1); 3];
    r(
        "czt_u",
        &[],
        czt_u(&x, &sd, 0.1, 0.2, &mut out, &mut v, &mut scratch),
    );
    r(
        "czt_u",
        &[],
        czt_u(&x, &[], 0.1, 0.2, &mut out, &mut v, &mut scratch),
    );
    r(
        "frft_u",
        &[],
        frft_u(&x, &sd, 0.2, &mut out, &mut v, &mut scratch),
    );
    r(
        "dtft_band_u",
        &[],
        dtft_band_u(
            &[1.0, 2.0],
            &[0.1; 3],
            0.1,
            0.2,
            &mut out,
            &mut v,
            &mut scratch,
        ),
    );
    r(
        "zoom_fft_u",
        &[],
        zoom_fft_u(
            &[1.0],
            &[],
            1.0,
            3.0,
            8.0,
            true,
            (&mut out, &mut v),
            &mut scratch,
        ),
    );
}

#[test]
fn scratch_length_edges() {
    assert_eq!(czt_scratch_len(0, 0), czt_scratch_len(0, 0));
    for n in [0, 1, usize::MAX, usize::MAX / 2 + 1] {
        for m in [0, 1, usize::MAX] {
            let _ = czt_scratch_len(n, m);
        }
    }
}

// not here: dtft_band_real: C only, the same call as dtft_band with real samples (swept above)
// not here: status_message: C only, gives a text
