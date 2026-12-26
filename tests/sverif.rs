//! SVERIF checks of release 0.1 against docs/sverif/dod.md: fresh oracle points, edges and properties.
//!
//! The fresh points come from `tools/sverif/fresh_points.py` (mpmath at 50 digits, never the crate).
//! The tolerance of a replay is `32 (n + 1) eps scale`, the widest rule of the fixture tests.

#[cfg(test)]
mod common;

use ricemath_czt::{
    Complex, Error, Float, Variance, amplitude_phase_u, band_frequencies, czt, czt_batch,
    czt_direct, czt_scratch_len, czt_spiral, czt_u, dtft_band, frft, frft_inverse, zoom_fft,
};

#[cfg(test)]
const FRESH: &str = include_str!("sverif/generated/fresh_points.tsv");

#[cfg(test)]
struct Point {
    args: Vec<&'static str>,
    oracle: Vec<f64>,
    upstream: Vec<f64>,
    scale: f64,
}

#[cfg(test)]
fn points(function: &str) -> Vec<Point> {
    let found: Vec<Point> = FRESH
        .lines()
        .skip(2)
        .filter_map(|line| {
            let c: Vec<&'static str> = line.split('\t').collect();
            (c[0] == function).then(|| Point {
                args: c[1].split(';').collect(),
                oracle: common::list(c[2]),
                upstream: if c[3] == "-" {
                    Vec::new()
                } else {
                    common::list(c[3])
                },
                scale: c[4].parse().unwrap_or(1.0),
            })
        })
        .collect();
    assert!(found.len() >= 3, "fewer than 3 fresh points for {function}");
    found
}

#[cfg(test)]
fn num<T: Float>(text: &str) -> T {
    T::from_f64(text.parse().unwrap())
}

#[cfg(test)]
fn complex_list<T: Float>(text: &str) -> Vec<Complex<T>> {
    let parts: Vec<f64> = common::list(text);
    parts
        .chunks(2)
        .map(|p| Complex::new(T::from_f64(p[0]), T::from_f64(p[1])))
        .collect()
}

#[cfg(test)]
fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

#[test]
fn fresh_points_are_not_fixture_rows() {
    for function in ["czt", "czt_spiral", "zoom_fft", "band_frequencies"] {
        let fixed: Vec<String> = common::rows(function)
            .iter()
            .map(|r| r.args.join(";"))
            .collect();
        for p in points(function) {
            assert!(!fixed.contains(&p.args.join(";")), "{function}");
        }
    }
}

#[cfg(test)]
fn zeros<T: Float>(n: usize) -> Vec<Complex<T>> {
    vec![Complex::ZERO; n]
}

#[cfg(test)]
fn flat<T: Float>(out: &[Complex<T>]) -> Vec<f64> {
    out.iter()
        .flat_map(|v| [v.re.to_f64(), v.im.to_f64()])
        .collect()
}

#[cfg(test)]
fn close<T: Float>(got: &[f64], want: &[f64], n: usize, scale: f64, what: &str) {
    assert_eq!(got.len(), want.len(), "{what}");
    let turns = f64::from(u32::try_from(n + 1).unwrap());
    let limit = 32.0 * turns * T::EPSILON.to_f64() * scale;
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() <= limit, "{what}: {g} {w} {limit}");
    }
}

/// Run one fresh point of `function` and give the flat result and the sample count.
#[cfg(test)]
fn run<T: Float>(function: &str, p: &Point) -> (Vec<f64>, usize) {
    let a = &p.args;
    match function {
        "czt" => {
            let x = complex_list::<T>(a[3]);
            let m: usize = a[2].parse().unwrap();
            let (mut out, mut s) = (zeros(m), zeros(czt_scratch_len(x.len(), m).unwrap()));
            czt(&x, num(a[0]), num(a[1]), &mut out, &mut s).unwrap();
            (flat(&out), x.len())
        }
        "czt_spiral" => {
            let x = complex_list::<T>(a[5]);
            let m: usize = a[4].parse().unwrap();
            let (mut out, mut s) = (
                zeros(m),
                zeros(czt_scratch_len(x.len(), m).unwrap() + 2 * m),
            );
            let (ca, cw) = (
                Complex::new(num(a[0]), num(a[1])),
                Complex::new(num(a[2]), num(a[3])),
            );
            czt_spiral(&x, ca, cw, &mut out, &mut s).unwrap();
            (flat(&out), x.len())
        }
        "zoom_fft" => {
            let x: Vec<T> = complex_list::<T>(a[5]).iter().map(|v| v.re).collect();
            let m: usize = a[3].parse().unwrap();
            let (mut out, mut s) = (
                zeros(m),
                zeros(x.len() + czt_scratch_len(x.len(), m).unwrap()),
            );
            let last = a[4] == "1";
            zoom_fft(&x, num(a[0]), num(a[1]), num(a[2]), last, &mut out, &mut s).unwrap();
            (flat(&out), x.len())
        }
        "frft" => {
            let x = complex_list::<T>(a[1]);
            let (mut out, mut s) = (
                zeros(x.len()),
                zeros(czt_scratch_len(x.len(), x.len()).unwrap()),
            );
            frft(&x, num(a[0]), &mut out, &mut s).unwrap();
            (flat(&out), x.len())
        }
        "dtft_band" => {
            let x: Vec<T> = common::list::<f64>(a[3])
                .into_iter()
                .map(T::from_f64)
                .collect();
            let m: usize = a[2].parse().unwrap();
            let (mut out, mut s) = (
                zeros(m),
                zeros(x.len() + czt_scratch_len(x.len(), m).unwrap()),
            );
            dtft_band(&x, num(a[0]), num(a[1]), &mut out, &mut s).unwrap();
            (flat(&out), x.len())
        }
        _ => (Vec::new(), 0),
    }
}

#[cfg(test)]
fn replay<T: Float>(function: &str) {
    for p in points(function) {
        let (got, n) = run::<T>(function, &p);
        close::<T>(&got, &p.oracle, n + 2, p.scale, function);
    }
}

#[test]
fn fresh_points_czt() {
    replay::<f64>("czt");
    replay::<f32>("czt");
}

#[test]
fn fresh_points_czt_spiral() {
    replay::<f64>("czt_spiral");
    replay::<f32>("czt_spiral");
}

#[test]
fn fresh_points_zoom_fft() {
    replay::<f64>("zoom_fft");
    replay::<f32>("zoom_fft");
}

#[test]
fn fresh_points_frft() {
    replay::<f64>("frft");
    replay::<f32>("frft");
}

#[test]
fn fresh_points_dtft_band() {
    replay::<f64>("dtft_band");
    replay::<f32>("dtft_band");
}

#[cfg(test)]
fn bands<T: Float>() {
    for p in points("band_frequencies") {
        let a = &p.args;
        let m: usize = a[2].parse().unwrap();
        let mut out = vec![T::ZERO; m];
        let last = a[3] == "1";
        band_frequencies(num(a[0]), num(a[1]), last, &mut out).unwrap();
        let got: Vec<f64> = out.iter().map(|v| v.to_f64()).collect();
        let high: f64 = a[1].parse().unwrap();
        close::<T>(&got, &p.oracle, 3, high.max(1.0) / 32.0, "band_frequencies");
        if last && m > 1 {
            assert_eq!(out[m - 1].to_f64().to_bits(), high.to_bits());
        }
    }
}

#[test]
fn fresh_points_band_frequencies() {
    bands::<f64>();
    bands::<f32>();
}

#[test]
fn fresh_points_agree_with_upstream_when_present() {
    let found = points("czt").into_iter().chain(points("czt_spiral"));
    for p in found.filter(|p| !p.upstream.is_empty()) {
        for (u, o) in p.upstream.iter().zip(&p.oracle) {
            assert!((u - o).abs() <= 1e-12 * p.scale, "upstream {u} oracle {o}");
        }
    }
}

#[test]
fn fresh_points_header_names_the_generator() {
    let head = FRESH.lines().next().unwrap();
    assert!(head.starts_with("# generator: tools/sverif/fresh_points.py "));
    assert!(head.contains(" mpmath "));
}

#[test]
fn scratch_len_table() {
    for n in 1..=64_usize {
        for m in 1..=64_usize {
            assert_eq!(
                czt_scratch_len(n, m),
                Some(2 * (n + m - 1).next_power_of_two())
            );
        }
    }
    assert_eq!(czt_scratch_len(0, 5), None);
    assert_eq!(czt_scratch_len(5, 0), None);
    assert_eq!(czt_scratch_len(usize::MAX, 2), None);
}

#[cfg(test)]
fn ramp<T: Float>(n: usize) -> Vec<Complex<T>> {
    (0..n)
        .map(|i| Complex::new(T::from_f64(count(i) / 8.0 - 1.0), T::from_f64(0.25)))
        .collect()
}

#[cfg(test)]
fn run_czt<T: Float>(
    x: &[Complex<T>],
    start: T,
    step: T,
    m: usize,
) -> Result<Vec<Complex<T>>, Error> {
    let mut out = zeros(m);
    let mut s = zeros(czt_scratch_len(x.len(), m).unwrap());
    czt(x, start, step, &mut out, &mut s).map(|()| out)
}

#[test]
fn czt_range_ends_of_start_and_step() {
    let x = ramp::<f64>(4);
    assert!(run_czt(&x, 1.0, 1.0, 3).is_ok());
    assert!(run_czt(&x, -1.0, -1.0, 3).is_ok());
    let beyond = f64::from_bits(1.0_f64.to_bits() + 1);
    for (s, t) in [(beyond, 0.0), (-beyond, 0.0), (0.0, beyond), (0.0, -beyond)] {
        assert!(
            matches!(run_czt(&x, s, t, 3), Err(Error::InvalidInput { .. })),
            "{s} {t}"
        );
    }
    let x32 = ramp::<f32>(4);
    let beyond_f = f32::from_bits(1.0_f32.to_bits() + 1);
    assert!(run_czt(&x32, beyond_f, 0.0, 3).is_err());
    assert!(run_czt(&x32, 1.0, 1.0, 3).is_ok());
}

#[test]
fn non_finite_inputs_give_invalid_input() {
    let x = ramp::<f64>(4);
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            run_czt(&x, bad, 0.0, 3),
            Err(Error::InvalidInput { .. })
        ));
        assert!(matches!(
            run_czt(&x, 0.0, bad, 3),
            Err(Error::InvalidInput { .. })
        ));
        let mut xs = x.clone();
        xs[2].im = bad;
        assert!(matches!(
            run_czt(&xs, 0.0, 0.1, 3),
            Err(Error::InvalidInput { .. })
        ));
        let (mut out, mut s) = (zeros::<f64>(3), zeros::<f64>(64));
        assert!(matches!(
            frft(&x, bad, &mut zeros(4), &mut s),
            Err(Error::InvalidInput { .. })
        ));
        let one = Complex::new(1.0, 0.0);
        let r = czt_spiral(&x, Complex::new(bad, 0.0), one, &mut out, &mut s);
        assert!(matches!(r, Err(Error::InvalidInput { .. })));
        let r = czt_spiral(&x, one, Complex::new(1.0, bad), &mut out, &mut s);
        assert!(matches!(r, Err(Error::InvalidInput { .. })));
    }
}

#[test]
fn non_finite_band_inputs_give_invalid_input() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let (mut out, mut s) = (zeros::<f64>(3), zeros::<f64>(64));
        let xr = [1.0, 2.0, 3.0];
        let r = zoom_fft(&xr, bad, 4.0, 16.0, true, &mut out, &mut s);
        assert!(matches!(r, Err(Error::InvalidInput { .. })));
        let r = zoom_fft(&xr, 1.0, 4.0, bad, true, &mut out, &mut s);
        assert!(matches!(r, Err(Error::InvalidInput { .. })));
        let mut f = [0.0; 3];
        assert!(matches!(
            band_frequencies(0.0, bad, true, &mut f),
            Err(Error::InvalidInput { .. })
        ));
        assert!(matches!(
            dtft_band(&xr, bad, 0.1, &mut out, &mut s),
            Err(Error::InvalidInput { .. })
        ));
    }
}

#[test]
fn out_is_unchanged_after_an_error() {
    let x = ramp::<f64>(5);
    let sentinel = Complex::new(7.5, -2.25);
    let mut out = vec![sentinel; 4];
    let mut s = zeros::<f64>(64);
    assert!(czt(&x, f64::NAN, 0.0, &mut out, &mut s).is_err());
    assert!(out.iter().all(|v| *v == sentinel));
    assert!(czt(&x, 0.0, 0.1, &mut out, &mut s[..3]).is_err());
    assert!(out.iter().all(|v| *v == sentinel));
    let zero = Complex::new(0.0, 0.0);
    assert!(czt_spiral(&x, zero, Complex::new(1.0, 0.0), &mut out, &mut s).is_err());
    assert!(out.iter().all(|v| *v == sentinel));
    assert!(frft(&x, 2.0, &mut out, &mut s).is_err());
    assert!(out.iter().all(|v| *v == sentinel));
    assert!(zoom_fft(&[1.0, 2.0], 4.0, 1.0, 16.0, true, &mut out, &mut s).is_err());
    assert!(out.iter().all(|v| *v == sentinel));
    let mut f = [9.0_f64; 3];
    assert!(band_frequencies(2.0, 1.0, true, &mut f).is_err());
    assert_eq!(f, [9.0; 3]);
    assert!(czt_direct(&x, f64::NAN, 0.0, &mut out).is_err());
    assert!(out.iter().all(|v| *v == sentinel));
}

#[test]
fn short_scratch_gives_length_with_the_minimum() {
    let x = ramp::<f64>(5);
    let need = czt_scratch_len(5, 4).unwrap();
    let mut out = zeros::<f64>(4);
    let mut s = zeros::<f64>(need - 1);
    match czt(&x, 0.0, 0.1, &mut out, &mut s) {
        Err(Error::Length {
            expected, found, ..
        }) => assert_eq!((expected, found), (need, need - 1)),
        other => panic!("{other:?}"),
    }
    let mut s = zeros::<f64>(need - 1);
    let r = frft(&x, 0.1, &mut zeros(5), &mut s);
    assert!(matches!(r, Err(Error::Length { .. })), "{r:?}");
    let xr = [1.0, 2.0, 3.0, 4.0, 5.0];
    let want = xr.len() + czt_scratch_len(5, 4).unwrap();
    match dtft_band(&xr, 0.0, 0.1, &mut out, &mut zeros(want - 1)) {
        Err(Error::Length {
            expected, found, ..
        }) => assert_eq!((expected, found), (want, want - 1)),
        other => panic!("{other:?}"),
    }
    let one = Complex::new(1.0, 0.0);
    match czt_spiral(&x, one, one, &mut out, &mut zeros(3)) {
        Err(Error::Length {
            expected, found, ..
        }) => assert_eq!((expected, found), (4, 3)),
        other => panic!("{other:?}"),
    }
    let r = zoom_fft(&xr, 1.0, 2.0, 16.0, true, &mut out, &mut zeros(3));
    assert!(matches!(r, Err(Error::Length { .. })), "{r:?}");
}

#[test]
fn spiral_rejects_zero_and_reports_overflow() {
    let x = ramp::<f64>(200);
    let (mut out, mut s) = (zeros::<f64>(8), zeros::<f64>(4096));
    let (zero, one) = (Complex::new(0.0, 0.0), Complex::new(1.0, 0.0));
    assert!(matches!(
        czt_spiral(&x, zero, one, &mut out, &mut s),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        czt_spiral(&x, one, zero, &mut out, &mut s),
        Err(Error::InvalidInput { .. })
    ));
    let big = Complex::new(1.0e3, 0.0);
    let r = czt_spiral(&x, one, big, &mut out, &mut s);
    assert!(matches!(r, Err(Error::Overflow { .. })), "{r:?}");
    let x32 = ramp::<f32>(50);
    let (mut o32, mut s32) = (zeros::<f32>(8), zeros::<f32>(4096));
    let r = czt_spiral(
        &x32,
        Complex::new(1.0, 0.0),
        Complex::new(10.0, 0.0),
        &mut o32,
        &mut s32,
    );
    assert!(matches!(r, Err(Error::Overflow { .. })), "{r:?}");
}

#[test]
fn spiral_underflow_gives_no_nan() {
    let x = ramp::<f64>(200);
    let (mut out, mut s) = (zeros::<f64>(40), zeros::<f64>(4096));
    let half = Complex::new(0.01, 0.0);
    let r = czt_spiral(&x, Complex::new(1.0, 0.0), half, &mut out, &mut s);
    assert!(r.is_ok(), "{r:?}");
    assert!(flat(&out).iter().all(|v| !v.is_nan()));
}

#[test]
fn zoom_band_boundaries() {
    let x = [1.0_f64, 2.0, 3.0, 4.0];
    let (mut out, mut s) = (zeros::<f64>(4), zeros::<f64>(64));
    let mut z = |low, high, rate| zoom_fft(&x, low, high, rate, false, &mut out, &mut s);
    assert!(z(0.0, 16.0, 16.0).is_ok());
    assert!(z(-0.5, 8.0, 16.0).is_err());
    assert!(z(4.0, 4.0, 16.0).is_err());
    assert!(z(8.0, 4.0, 16.0).is_err());
    assert!(z(0.0, 17.0, 16.0).is_err());
    assert!(z(0.0, 8.0, 0.0).is_err());
    assert!(z(0.0, 8.0, -16.0).is_err());
    let mut f = [0.0; 4];
    assert!(band_frequencies(0.0, 1.0, true, &mut f).is_ok());
    assert!(band_frequencies(-0.25, 1.0, true, &mut f).is_err());
    assert!(band_frequencies(1.0, 1.0, true, &mut f).is_err());
    assert!(band_frequencies(0.0, 1.0, true, &mut []).is_ok());
}

#[test]
fn band_frequencies_single_point_and_grid() {
    let mut one = [9.0_f64];
    band_frequencies(1.5, 3.0, true, &mut one).unwrap();
    assert_eq!(one[0].to_bits(), 1.5_f64.to_bits());
    let mut g = [0.0_f64; 7];
    band_frequencies(0.0, 3.0, false, &mut g).unwrap();
    assert!(g.windows(2).all(|w| w[0] < w[1]) && g[6] < 3.0);
    band_frequencies(0.0, 3.0, true, &mut g).unwrap();
    assert!(g.windows(2).all(|w| w[0] < w[1]) && g[6].to_bits() == 3.0_f64.to_bits());
}

#[test]
fn empty_x_is_an_error() {
    let (mut out, mut s) = (zeros::<f64>(3), zeros::<f64>(64));
    assert!(czt_direct(&[], 0.0, 0.1, &mut out).is_err());
    assert!(czt(&[], 0.0, 0.1, &mut out, &mut s).is_err());
    assert!(zoom_fft(&[], 0.0, 1.0, 4.0, true, &mut out, &mut s).is_err());
}

#[test]
fn batch_shape_errors_and_row_bits() {
    let x = ramp::<f64>(12);
    let mut s = zeros::<f64>(256);
    let mut out = zeros::<f64>(12);
    assert!(czt_batch(&x, 5, 0.0, 0.1, &mut out, &mut s).is_err());
    assert!(czt_batch(&x, 0, 0.0, 0.1, &mut out, &mut s).is_err());
    assert!(czt_batch(&x, 4, 0.0, 0.1, &mut zeros(10), &mut s).is_err());
    czt_batch(&x, 4, 0.125, 0.1, &mut out, &mut s).unwrap();
    for r in 0..3 {
        let row = run_czt(&x[4 * r..4 * r + 4], 0.125, 0.1, 4).unwrap();
        let same = row
            .iter()
            .zip(&out[4 * r..4 * r + 4])
            .all(|(a, b)| a.re.to_bits() == b.re.to_bits() && a.im.to_bits() == b.im.to_bits());
        assert!(same, "row {r}");
    }
}

#[test]
fn large_sums_that_fit_are_right() {
    let x64 = vec![Complex::new(1.0e30_f64, 0.0); 1000];
    let (mut o64, mut s64) = (zeros::<f64>(4), zeros::<f64>(4096));
    assert!(czt(&x64, 0.0, 0.0, &mut o64, &mut s64).is_ok());
    assert!((o64[0].re - 1.0e33).abs() < 1.0e22);
    let x32 = vec![Complex::new(1.0e30_f32, 0.0); 1000];
    let (mut o32, mut s32) = (zeros::<f32>(4), zeros::<f32>(4096));
    assert!(czt(&x32, 0.0, 0.0, &mut o32, &mut s32).is_ok());
    assert!(flat(&o32).iter().all(|v| v.is_finite()));
}

#[test]
#[ignore = "SVERIF F1: czt of f32 samples whose sum leaves the f32 range returns Ok with NaN, not Overflow"]
fn f1_czt_f32_sum_out_of_range_is_overflow() {
    let x = vec![Complex::new(1.0e36_f32, 0.0); 1000];
    let (mut out, mut s) = (zeros::<f32>(4), zeros::<f32>(4096));
    let r = czt(&x, 0.0, 0.0, &mut out, &mut s);
    let bad = flat(&out).iter().any(|v| !v.is_finite());
    assert!(
        matches!(r, Err(Error::Overflow { .. })) || (r.is_ok() && !bad),
        "{r:?} {:?}",
        out[0]
    );
}

#[test]
#[ignore = "SVERIF F2: czt of [MAX, MAX] returns Ok with a non-finite value, not Overflow"]
fn f2_czt_max_samples_overflow() {
    let big = vec![Complex::new(f64::MAX, 0.0); 2];
    let (mut o, mut s) = (zeros::<f64>(2), zeros::<f64>(64));
    let r = czt(&big, 0.0, 0.0, &mut o, &mut s);
    assert!(
        matches!(r, Err(Error::Overflow { .. }))
            || (r.is_ok() && flat(&o).iter().all(|v| v.is_finite())),
        "{r:?} {:?}",
        o[0]
    );
}

#[test]
#[ignore = "SVERIF F3: czt_direct of [MAX, MAX] returns Ok with a non-finite value, not Overflow"]
fn f3_czt_direct_max_samples_overflow() {
    let big = vec![Complex::new(f64::MAX, 0.0); 2];
    let mut o = zeros::<f64>(2);
    let r = czt_direct(&big, 0.0, 0.0, &mut o);
    assert!(
        matches!(r, Err(Error::Overflow { .. }))
            || (r.is_ok() && flat(&o).iter().all(|v| v.is_finite())),
        "{r:?} {:?}",
        o[0]
    );
}

#[test]
fn zero_input_gives_zero_output() {
    let x = zeros::<f64>(9);
    let out = run_czt(&x, 0.3, -0.2, 5).unwrap();
    assert!(flat(&out).iter().all(|v| *v == 0.0));
}

#[test]
fn n_and_m_of_one_give_the_sample() {
    let x = [Complex::new(0.75_f64, -0.5)];
    for (start, step) in [(0.0, 0.0), (0.3, -0.7), (-1.0, 1.0)] {
        let out = run_czt(&x, start, step, 1).unwrap();
        assert!((out[0].re - 0.75).abs() < 1e-15 && (out[0].im + 0.5).abs() < 1e-15);
    }
}

#[test]
fn bluestein_size_boundaries_match_the_direct_sum() {
    for (n, m) in [
        (8, 8),
        (9, 8),
        (9, 9),
        (16, 16),
        (17, 16),
        (17, 17),
        (512, 513),
        (513, 512),
        (513, 513),
    ] {
        let x = ramp::<f64>(n);
        let fast = run_czt(&x, 0.125, 0.0071, m).unwrap();
        let mut slow = zeros::<f64>(m);
        czt_direct(&x, 0.125, 0.0071, &mut slow).unwrap();
        for (f, d) in fast.iter().zip(&slow) {
            let worst = (f.re - d.re).abs().max((f.im - d.im).abs());
            let size: f64 = x.iter().map(|v| v.re.hypot(v.im)).sum();
            let limit = 16.0 * (count(n) + 1.0) * f64::EPSILON * size;
            assert!(worst < limit, "n {n} m {m} {worst} {f:?} {d:?}");
        }
    }
}

#[test]
fn frft_is_czt_and_round_trips() {
    for n in 1..=64_usize {
        let x = ramp::<f64>(n);
        let alpha = 1.0 / f64::from(u32::try_from(n).unwrap());
        let (mut a, mut s) = (zeros::<f64>(n), zeros::<f64>(2 * 256));
        frft(&x, alpha, &mut a, &mut s).unwrap();
        let b = run_czt(&x, 0.0, alpha, n).unwrap();
        assert!(
            a.iter()
                .zip(&b)
                .all(|(p, q)| p.re.to_bits() == q.re.to_bits()),
            "n {n}"
        );
        let mut back = zeros::<f64>(n);
        frft_inverse(&a, &mut back, &mut s).unwrap();
        for (p, q) in back.iter().zip(&x) {
            assert!(
                (p.re - q.re).abs() < 1e-11 && (p.im - q.im).abs() < 1e-11,
                "n {n}"
            );
        }
    }
    let mut short = zeros::<f64>(2);
    let r = frft_inverse(&ramp::<f64>(3), &mut short, &mut zeros(64));
    assert!(matches!(r, Err(Error::Length { .. })));
}

#[test]
fn czt_properties() {
    let x = ramp::<f64>(13);
    let a = run_czt(&x, -0.4, 0.013, 9).unwrap();
    // periodicity
    let b = run_czt(&x, 0.6, 0.013, 9).unwrap();
    assert!(
        a.iter()
            .zip(&b)
            .all(|(p, q)| (p.re - q.re).abs() < 1e-10 && (p.im - q.im).abs() < 1e-10)
    );
    // output k equals output 0 at start + k step
    let k = 5;
    let one = run_czt(&x, -0.4 + 5.0 * 0.013, 0.013, 1).unwrap();
    assert!((a[k].re - one[0].re).abs() < 1e-10 && (a[k].im - one[0].im).abs() < 1e-10);
    // zero padding
    let mut padded = x.clone();
    padded.extend(zeros::<f64>(7));
    let c = run_czt(&padded, -0.4, 0.013, 9).unwrap();
    assert!(
        a.iter()
            .zip(&c)
            .all(|(p, q)| (p.re - q.re).abs() < 1e-10 && (p.im - q.im).abs() < 1e-10)
    );
    // conjugate symmetry for real x
    let real: Vec<Complex<f64>> = x.iter().map(|v| Complex::new(v.re, 0.0)).collect();
    let p = run_czt(&real, 0.2, 0.05, 6).unwrap();
    let q = run_czt(&real, -0.2, -0.05, 6).unwrap();
    assert!(
        p.iter()
            .zip(&q)
            .all(|(u, v)| (u.re - v.re).abs() < 1e-10 && (u.im + v.im).abs() < 1e-10)
    );
}

#[test]
fn dirty_scratch_does_not_change_the_bits() {
    let x = ramp::<f64>(11);
    let clean = run_czt(&x, 0.1, 0.07, 6).unwrap();
    for fill in [Complex::new(1.0, 1.0), Complex::new(f64::NAN, f64::NAN)] {
        let mut s = vec![fill; czt_scratch_len(11, 6).unwrap()];
        let mut out = zeros::<f64>(6);
        czt(&x, 0.1, 0.07, &mut out, &mut s).unwrap();
        assert!(
            out.iter()
                .zip(&clean)
                .all(|(p, q)| p.re.to_bits() == q.re.to_bits() && p.im.to_bits() == q.im.to_bits())
        );
    }
}

#[test]
fn uncertainty_checks() {
    let x = ramp::<f64>(6);
    let (mut out, mut var, mut s) = (
        zeros::<f64>(4),
        vec![
            Variance {
                re: 0.0,
                im: 0.0,
                cov: 0.0
            };
            4
        ],
        zeros::<f64>(256),
    );
    let s64 = |v: f64| [Complex::new(v, v)];
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        let r = czt_u(&x, &s64(bad), 0.0, 0.1, &mut out, &mut var, &mut s);
        assert!(
            matches!(
                r,
                Err(Error::InvalidInput {
                    name: "std_dev",
                    ..
                })
            ),
            "{bad} {r:?}"
        );
    }
    let r = czt_u(
        &x,
        &[Complex::new(0.1, 0.1); 2],
        0.0,
        0.1,
        &mut out,
        &mut var,
        &mut s,
    );
    assert!(r.is_err());
    czt_u(&x, &s64(-0.0), 0.0, 0.1, &mut out, &mut var, &mut s).unwrap();
    assert!(
        var.iter()
            .all(|v| v.re == 0.0 && v.im == 0.0 && v.cov == 0.0)
    );
    // broadcast equals the repeated value, bit for bit
    czt_u(&x, &s64(0.25), 0.0, 0.1, &mut out, &mut var, &mut s).unwrap();
    let mut var2 = var.clone();
    let mut out2 = zeros::<f64>(4);
    czt_u(
        &x,
        &[Complex::new(0.25, 0.25); 6],
        0.0,
        0.1,
        &mut out2,
        &mut var2,
        &mut s,
    )
    .unwrap();
    assert!(
        var.iter()
            .zip(&var2)
            .all(|(p, q)| p.re.to_bits() == q.re.to_bits() && p.im.to_bits() == q.im.to_bits())
    );
    assert!(var.iter().all(|v| v.re >= 0.0 && v.im >= 0.0));
    // the value has the bits of czt
    let plain = run_czt(&x, 0.0, 0.1, 4).unwrap();
    assert!(
        out.iter()
            .zip(&plain)
            .all(|(p, q)| p.re.to_bits() == q.re.to_bits())
    );
}

#[test]
fn amplitude_phase_border() {
    let value = Complex::new(3.0_f64, 4.0);
    let at = |v: f64| {
        amplitude_phase_u(
            value,
            Variance {
                re: v,
                im: v,
                cov: 0.0,
            },
        )
    };
    assert!(at(1.0).is_ok());
    assert!(at(12.5).is_err());
    assert!(at(30.0).is_err());
    let (amp, phase) = at(1.0e-12).unwrap();
    assert!(amp >= 0.0 && phase >= 0.0 && amp < 1e-5 && phase < 1e-5);
    let real = amplitude_phase_u(
        Complex::new(4.0_f64, 0.0),
        Variance {
            re: 0.01,
            im: 0.01,
            cov: 0.0,
        },
    )
    .unwrap();
    assert!((real.1 - 0.1 / 4.0).abs() < 1e-3, "{real:?}");
}

#[test]
fn error_display_names_the_parts() {
    use core::fmt::Write;
    struct Buf([u8; 128], usize);
    impl Write for Buf {
        fn write_str(&mut self, s: &str) -> core::fmt::Result {
            let end = self.1 + s.len();
            self.0[self.1..end].copy_from_slice(s.as_bytes());
            self.1 = end;
            Ok(())
        }
    }
    let mut b = Buf([0; 128], 0);
    write!(
        b,
        "{}",
        Error::Length {
            name: "scratch",
            expected: 8,
            found: 3
        }
    )
    .unwrap();
    let text = core::str::from_utf8(&b.0[..b.1]).unwrap();
    assert!(
        text.contains("scratch") && text.contains('8') && text.contains('3'),
        "{text}"
    );
    let mut b = Buf([0; 128], 0);
    write!(
        b,
        "{}",
        Error::Overflow {
            function: "czt_spiral"
        }
    )
    .unwrap();
    assert!(
        core::str::from_utf8(&b.0[..b.1])
            .unwrap()
            .contains("czt_spiral")
    );
}
