//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.

use core::fmt::Debug;
use ricemath_czt::*;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

const Z: Complex<f64> = Complex::ZERO;

fn xs() -> Vec<Complex<f64>> {
    vec![
        Complex::new(0.731, -0.294),
        Complex::new(-1.377, 0.518),
        Complex::new(0.269, 1.913),
        Complex::new(2.147, -0.836),
        Complex::new(-0.659, 0.072),
        Complex::new(1.031, 0.447),
    ]
}

fn xs32() -> Vec<Complex<f32>> {
    vec![
        Complex::new(0.731, -0.294),
        Complex::new(-1.377, 0.518),
        Complex::new(0.269, 1.913),
        Complex::new(2.147, -0.836),
        Complex::new(-0.659, 0.072),
        Complex::new(1.031, 0.447),
    ]
}

fn reals() -> Vec<f64> {
    xs().iter().map(|c| c.re).collect()
}

fn sds() -> Vec<f64> {
    vec![0.013, 0.027, 0.0071, 0.043, 0.0191, 0.0087]
}

fn zv() -> Variance<f64> {
    Variance {
        re: 0.0,
        im: 0.0,
        cov: 0.0,
    }
}

fn first_calls() -> Vec<(&'static str, String)> {
    pins! {
        czt_scratch_len(6, 5);
        czt_scratch_len(1, 1);
        czt_scratch_len(100, 37);
        Complex::new(0.3, -0.7);
        Complex::new(0.3, -0.7) + Complex::new(1.1, 0.2);
        Complex::new(0.3, -0.7) - Complex::new(1.1, 0.2);
        Complex::new(0.3, -0.7) * Complex::new(1.1, 0.2);
        <f64 as Float>::from_f64(0.1);
        <f32 as Float>::from_f64(0.1);
        <f64 as Float>::round(2.5);
        <f64 as Float>::sin_cos(0.7371);
        <f32 as Float>::sin_cos(0.7371);
        <f64 as Float>::to_f64(0.3);
        with(&[Z; 5], |out| czt(&xs(), 0.0137, 0.0731, out, &mut [Z; 64]));
        with(&[Z; 9], |out| czt(&xs(), -0.3719, 0.1273, out, &mut [Z; 64]));
        with(&[Complex::<f32>::ZERO; 5], |out| czt(&xs32(), 0.0137, 0.0731, out, &mut [Complex::ZERO; 64]));
        with(&[Z; 5], |out| czt_direct(&xs(), 0.0137, 0.0731, out));
        with(&[Z; 9], |out| czt_direct(&xs(), -0.3719, 0.1273, out));
        with(&[Complex::<f32>::ZERO; 5], |out| czt_direct(&xs32(), 0.0137, 0.0731, out));
        with(&[Z; 6], |out| czt_batch(&xs(), 2, 0.0191, 0.0833, out, &mut [Z; 128]));
        with(&[Z; 6], |out| czt_batch(&xs(), 3, -0.0291, 0.1117, out, &mut [Z; 128]));
        with(&[Z; 5], |out| czt_spiral(&xs(), Complex::new(0.93, 0.31), Complex::new(0.987, -0.043), out, &mut [Z; 64]));
        with(&[Z; 7], |out| czt_spiral(&xs(), Complex::new(1.0, 0.0), Complex::new(1.013, 0.071), out, &mut [Z; 64]));
        with(&[Complex::<f32>::ZERO; 5], |out| czt_spiral(&xs32(), Complex::new(0.93, 0.31), Complex::new(0.987, -0.043), out, &mut [Complex::ZERO; 64]));
        with(&[0.0; 5], |out| band_frequencies(1.37, 8.19, true, out));
        with(&[0.0; 5], |out| band_frequencies(1.37, 8.19, false, out));
        with(&[0.0f32; 4], |out| band_frequencies(0.37, 3.19, true, out));
        with(&[Z; 5], |out| zoom_fft(&reals(), 1.37, 3.19, 8.3, true, out, &mut [Z; 64]));
        with(&[Z; 6], |out| zoom_fft(&reals(), 0.71, 2.93, 7.7, false, out, &mut [Z; 64]));
        with(&[Z; 6], |out| frft(&xs(), 0.1731, out, &mut [Z; 64]));
        with(&[Z; 6], |out| frft(&xs(), 1.0 / 6.0, out, &mut [Z; 64]));
        with(&[Z; 6], |out| frft_inverse(&xs(), out, &mut [Z; 64]));
        with(&[Z; 5], |out| dtft_band(&xs(), 0.0137, 0.0731, out, &mut [Z; 64]));
        with(&[Z; 5], |out| dtft_band(&reals(), 0.0371, 0.0613, out, &mut [Z; 64]));
    }
    .to_vec()
}

fn other_calls() -> Vec<(&'static str, String)> {
    let sd = |n: usize| -> Vec<Complex<f64>> {
        sds()
            .iter()
            .take(n)
            .map(|&s| Complex::new(s, s * 0.5))
            .collect()
    };
    pins! {
        with(&[Z; 4], |out| with(&[zv(); 4], |v| czt_u(&xs(), &sd(6), 0.0137, 0.0731, out, v, &mut [Z; 64])));
        with(&[Z; 4], |out| with(&[zv(); 4], |v| frft_u(&xs(), &sd(6), 0.1731, out, v, &mut [Z; 64])));
        with(&[Z; 4], |out| with(&[zv(); 4], |v| dtft_band_u(&reals(), &sds(), 0.0371, 0.0613, out, v, &mut [Z; 64])));
        with(&[Z; 4], |out| with(&[zv(); 4], |v| zoom_fft_u(&reals(), &sds(), 0.71, 2.93, 7.7, true, (out, v), &mut [Z; 64])));
        amplitude_phase_u(Complex::new(3.17, -2.41), Variance { re: 0.0137, im: 0.0291, cov: 0.0031 });
        amplitude_phase_u(Complex::new(0.0, 0.0), Variance { re: 0.01, im: 0.01, cov: 0.0 });
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [first_calls(), other_calls()].concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}

// not here: dtft_band_real: C only, the same call as dtft_band with real samples (see dtft_band above)
// not here: status_message: C only, gives a text
