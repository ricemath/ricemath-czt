//! SVERIF checks of release 0.1 against docs/sverif/dod.md: fresh oracle points, edges and properties.
//!
//! The fresh points come from `tools/sverif/fresh_points.py` (mpmath at 50 digits, never the crate).
//! Fresh transform replays use their fixture rules. Other budget gaps are in the follow-ups.

#[cfg(test)]
mod budget;
#[cfg(test)]
mod common;

use ricemath_czt::{
    Complex, Error, Float, Variance, amplitude_phase_u, band_frequencies, czt, czt_batch,
    czt_direct, czt_scratch_len, czt_spiral, czt_u, dtft_band, dtft_band_u, frft, frft_inverse,
    frft_u, zoom_fft, zoom_fft_u,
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
    assert!(
        found.len() >= 20,
        "fewer than 20 fresh points for {function}"
    );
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
        assert!(!common::rows(function).is_empty());
    }
    let fixture = include_str!("fixtures/values.tsv");
    let mut seen = Vec::new();
    for line in FRESH.lines().skip(2) {
        let columns: Vec<&str> = line.split('\t').collect();
        let numbers =
            |args: &str| -> Vec<f64> { args.split(';').flat_map(common::list::<f64>).collect() };
        let input = numbers(columns[1]);
        let rounded: Vec<f32> = input.iter().map(|v| <f32 as Float>::from_f64(*v)).collect();
        assert!(
            !seen.contains(&(columns[0], rounded.clone())),
            "duplicate fresh input"
        );
        seen.push((columns[0], rounded.clone()));
        for fixed in fixture.lines().skip(2) {
            let cells: Vec<&str> = fixed.split('\t').collect();
            if cells[0] == columns[0] {
                let fixed_input = numbers(cells[1]);
                let fixed32: Vec<f32> = fixed_input
                    .iter()
                    .map(|v| <f32 as Float>::from_f64(*v))
                    .collect();
                assert_ne!(input, fixed_input, "fixture input {line}");
                assert_ne!(rounded, fixed32, "f32 fixture input {line}");
            }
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

/// Compare fresh output with the rule of the same function and dimensions.
#[cfg(test)]
fn fixture_close<T: Float>(got: &[f64], want: &[f64], n: usize, scale: f64, function: &str) {
    assert_eq!(got.len(), want.len(), "{function}");
    // Retain the old helper's cap, with its extra input-count padding removed.
    let cap = 32.0 * count(n + 1) * T::EPSILON.to_f64() * scale;
    let limit = budget::limit::<T>(function, n, got.len() / 2, scale).min(cap);
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() <= limit, "{function}: {g} {w} {limit}");
    }
}

/// Run one fresh point of `function` and give the flat result and the sample count.
#[cfg(test)]
fn run<T: Float>(function: &str, p: &Point) -> (Vec<f64>, usize) {
    let a = &p.args;
    match function {
        "czt" | "czt_batch" => {
            let x = complex_list::<T>(a[3]);
            let m: usize = a[2].parse().unwrap();
            let (mut out, mut s) = (zeros(m), zeros(czt_scratch_len(x.len(), m).unwrap()));
            if function == "czt_batch" {
                s.resize(s.len() + x.len() + m, Complex::ZERO);
                czt_batch(&x, x.len(), num(a[0]), num(a[1]), &mut out, &mut s).unwrap();
            } else {
                czt(&x, num(a[0]), num(a[1]), &mut out, &mut s).unwrap();
            }
            (flat(&out), x.len())
        }
        "czt_direct" => {
            let x = complex_list::<T>(a[3]);
            let m: usize = a[2].parse().unwrap();
            let mut out = zeros(m);
            czt_direct(&x, num(a[0]), num(a[1]), &mut out).unwrap();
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
        _ => run_extra::<T>(function, p),
    }
}

#[cfg(test)]
fn run_extra<T: Float>(function: &str, p: &Point) -> (Vec<f64>, usize) {
    let a = &p.args;
    match function {
        "frft_inverse" => {
            let x = complex_list::<T>(a[0]);
            let mut out = zeros(x.len());
            let mut scratch = zeros(czt_scratch_len(x.len(), x.len()).unwrap());
            frft_inverse(&x, &mut out, &mut scratch).unwrap();
            (flat(&out), x.len())
        }
        "amplitude_phase_u" => {
            let (amp, phase) = amplitude_phase_u::<T>(
                Complex::new(num(a[0]), num(a[1])),
                Variance {
                    re: num(a[2]),
                    im: num(a[3]),
                    cov: num(a[4]),
                },
            )
            .unwrap();
            (vec![amp.to_f64(), phase.to_f64()], 1)
        }
        _ => (Vec::new(), 0),
    }
}

#[cfg(test)]
fn replay<T: Float>(function: &str) {
    for p in points(function) {
        let (got, n) = run::<T>(function, &p);
        if function == "amplitude_phase_u" {
            close::<T>(&got, &p.oracle, n, p.scale, function);
        } else {
            fixture_close::<T>(&got, &p.oracle, n, p.scale, function);
        }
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
        let limit = budget::limit::<T>("band_frequencies", 0, m, high);
        for (g, w) in got.iter().zip(&p.oracle) {
            assert!((g - w).abs() <= limit, "band_frequencies: {g} {w} {limit}");
        }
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
        let limit = budget::limit::<f64>("frft_inverse", n, n, abs_sum(&x)).min(1e-11);
        for (p, q) in back.iter().zip(&x) {
            assert!(
                (p.re - q.re).abs() < limit && (p.im - q.im).abs() < limit,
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
    let limit = budget::limit::<f64>("czt", x.len(), 9, abs_sum(&x));
    let a = run_czt(&x, -0.4, 0.013, 9).unwrap();
    // periodicity
    let b = run_czt(&x, 0.6, 0.013, 9).unwrap();
    assert!(
        a.iter()
            .zip(&b)
            .all(|(p, q)| (p.re - q.re).abs() < limit && (p.im - q.im).abs() < limit)
    );
    // output k equals output 0 at start + k step
    let k = 5;
    let one = run_czt(&x, -0.4 + 5.0 * 0.013, 0.013, 1).unwrap();
    assert!((a[k].re - one[0].re).abs() < limit && (a[k].im - one[0].im).abs() < limit);
    // zero padding
    let mut padded = x.clone();
    padded.extend(zeros::<f64>(7));
    let c = run_czt(&padded, -0.4, 0.013, 9).unwrap();
    assert!(
        a.iter()
            .zip(&c)
            .all(|(p, q)| (p.re - q.re).abs() < limit && (p.im - q.im).abs() < limit)
    );
    // conjugate symmetry for real x
    let real: Vec<Complex<f64>> = x.iter().map(|v| Complex::new(v.re, 0.0)).collect();
    let p = run_czt(&real, 0.2, 0.05, 6).unwrap();
    let q = run_czt(&real, -0.2, -0.05, 6).unwrap();
    assert!(
        p.iter()
            .zip(&q)
            .all(|(u, v)| (u.re - v.re).abs() < limit && (u.im + v.im).abs() < limit)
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

// ---- Finding F6: the statements that the first check skipped ----

#[test]
fn fresh_points_czt_direct() {
    replay::<f64>("czt_direct");
    replay::<f32>("czt_direct");
}

/// D2.4: czt with n and m unequal (m < n, m > n, 1 and 9) on the rows of `czt_direct`.
#[test]
fn fresh_points_czt_direct_rows_through_czt() {
    for p in points("czt_direct") {
        let (got, n) = run::<f64>("czt", &p);
        fixture_close::<f64>(&got, &p.oracle, n, p.scale, "czt");
        let (got, n) = run::<f32>("czt", &p);
        fixture_close::<f32>(&got, &p.oracle, n, p.scale, "czt");
    }
}

/// The defining sum in f64 with exact reduction of the phase: flat re, im per output.
#[cfg(test)]
fn defining(x: &[Complex<f64>], start: f64, step: f64, m: usize) -> (Vec<f64>, f64) {
    let scale: f64 = x.iter().map(|v| v.re.hypot(v.im)).sum();
    let mut out = Vec::new();
    for k in 0..m {
        let f = start + count(k) * step;
        let (mut re, mut im) = (0.0, 0.0);
        for (n, v) in x.iter().enumerate() {
            let phase = (count(n) * f).fract();
            let (s, c) = (-2.0 * core::f64::consts::PI * phase).sin_cos();
            re += v.re * c - v.im * s;
            im += v.re * s + v.im * c;
        }
        out.extend([re, im]);
    }
    (out, scale.max(1.0))
}

#[test]
fn direct_dft_case_n_1_to_40() {
    for n in 1..=40_usize {
        let x = ramp::<f64>(n);
        let mut out = zeros::<f64>(n);
        czt_direct(&x, 0.0, 1.0 / count(n), &mut out).unwrap();
        let (want, scale) = defining(&x, 0.0, 1.0 / count(n), n);
        fixture_close::<f64>(&flat(&out), &want, n, scale, "czt_direct");
    }
}

#[test]
fn czt_unequal_and_large_shapes_match_the_defining_sum() {
    for (n, m) in [(5, 17), (17, 5), (64, 64), (65, 64), (1, 1), (1, 9), (9, 1)] {
        let x = ramp::<f64>(n);
        let got = run_czt(&x, -0.3, 0.0171, m).unwrap();
        let (want, scale) = defining(&x, -0.3, 0.0171, m);
        fixture_close::<f64>(&flat(&got), &want, n, scale, "czt");
    }
}

#[cfg(test)]
fn batch_bits<T: Float>() {
    let x = ramp::<T>(12);
    let (mut out, mut s) = (zeros::<T>(15), zeros::<T>(512));
    let (start, step) = (T::from_f64(0.125), T::from_f64(0.0625));
    czt_batch(&x, 4, start, step, &mut out, &mut s).unwrap();
    for r in 0..3 {
        let row = run_czt(&x[4 * r..4 * r + 4], start, step, 5).unwrap();
        assert_eq!(flat(&row), flat(&out[5 * r..5 * r + 5]), "row {r}");
        let same = row.iter().zip(&out[5 * r..]).all(|(a, b)| {
            a.re.to_f64().to_bits() == b.re.to_f64().to_bits()
                && a.im.to_f64().to_bits() == b.im.to_f64().to_bits()
        });
        assert!(same, "row {r}");
    }
}

#[test]
fn batch_rows_have_the_bits_of_czt_f64_and_f32() {
    batch_bits::<f64>();
    batch_bits::<f32>();
}

#[cfg(test)]
fn frft_inverse_checks<T: Float>() {
    for n in 1..=64_usize {
        let x = ramp::<T>(n);
        let len = czt_scratch_len(n, n).unwrap();
        let mut inv = zeros::<T>(n);
        frft_inverse(&x, &mut inv, &mut zeros(4 * len)).unwrap();
        let by_czt = {
            let mut o = zeros::<T>(n);
            czt(
                &x,
                T::ZERO,
                T::from_f64(-1.0 / count(n)),
                &mut o,
                &mut zeros(len),
            )
            .unwrap();
            flat(&o).iter().map(|v| v / count(n)).collect::<Vec<f64>>()
        };
        fixture_close::<T>(&flat(&inv), &by_czt, n, 2.0, "frft_inverse");
        let mut fwd = zeros::<T>(n);
        frft(&x, T::from_f64(1.0 / count(n)), &mut fwd, &mut zeros(len)).unwrap();
        let mut back = zeros::<T>(n);
        frft_inverse(&fwd, &mut back, &mut zeros(4 * len)).unwrap();
        fixture_close::<T>(&flat(&back), &flat(&x), n, 2.0, "frft_inverse");
    }
}

#[test]
fn frft_inverse_equals_czt_and_round_trips() {
    frft_inverse_checks::<f64>();
    frft_inverse_checks::<f32>();
}

#[test]
fn dtft_band_complex_samples_match_the_defining_sum() {
    for n in [3_usize, 9, 20] {
        let x = ramp::<f64>(n);
        let mut out = zeros::<f64>(6);
        let mut s = zeros::<f64>(n + czt_scratch_len(n, 6).unwrap());
        dtft_band(&x, 0.0625, -0.03125, &mut out, &mut s).unwrap();
        let (want, scale) = defining(&x, 0.0625, -0.03125, 6);
        fixture_close::<f64>(&flat(&out), &want, n, scale, "dtft_band");
    }
}

/// The result of one call of a function with its output buffers.
#[cfg(test)]
struct Call<T: Float> {
    result: Result<(), Error>,
    unchanged: bool,
    out: Vec<Complex<T>>,
    var: Vec<Variance<T>>,
}

#[cfg(test)]
fn sentinel<T: Float>() -> (Complex<T>, Variance<T>) {
    let v = T::from_f64(7.5);
    (
        Complex::new(v, v),
        Variance {
            re: v,
            im: v,
            cov: v,
        },
    )
}

#[cfg(test)]
fn finish<T: Float>(
    result: Result<(), Error>,
    out: Vec<Complex<T>>,
    var: Vec<Variance<T>>,
) -> Call<T> {
    let (so, sv) = sentinel::<T>();
    let unchanged = out.iter().all(|v| *v == so) && var.iter().all(|v| *v == sv);
    Call {
        result,
        unchanged,
        out,
        var,
    }
}

#[cfg(test)]
type Buffers<T> = (Vec<Complex<T>>, Vec<Variance<T>>, Vec<Complex<T>>);

#[cfg(test)]
fn buffers<T: Float>(m: usize) -> Buffers<T> {
    let (so, sv) = sentinel::<T>();
    (vec![so; m], vec![sv; m], zeros(512))
}

type CallFn<T> = fn(&[Complex<T>], &[Complex<T>], [T; 3], usize) -> Call<T>;

#[cfg(test)]
fn call_direct<T: Float>(x: &[Complex<T>], _sd: &[Complex<T>], p: [T; 3], m: usize) -> Call<T> {
    let (mut out, var, _) = buffers::<T>(m);
    let r = czt_direct(x, p[0], p[1], &mut out);
    finish(r, out, var[..0].to_vec())
}

#[cfg(test)]
fn call_batch<T: Float>(x: &[Complex<T>], _sd: &[Complex<T>], p: [T; 3], m: usize) -> Call<T> {
    let (mut out, var, mut s) = buffers::<T>(m * (x.len() / 2));
    let r = czt_batch(x, 2, p[0], p[1], &mut out, &mut s);
    finish(r, out, var[..0].to_vec())
}

#[cfg(test)]
fn call_czt_u<T: Float>(x: &[Complex<T>], sd: &[Complex<T>], p: [T; 3], m: usize) -> Call<T> {
    let (mut out, mut var, mut s) = buffers::<T>(m);
    let r = czt_u(x, sd, p[0], p[1], &mut out, &mut var, &mut s);
    finish(r, out, var)
}

#[cfg(test)]
fn call_frft_u<T: Float>(x: &[Complex<T>], sd: &[Complex<T>], p: [T; 3], _m: usize) -> Call<T> {
    let (mut out, mut var, mut s) = buffers::<T>(x.len());
    let r = frft_u(x, sd, p[0], &mut out, &mut var, &mut s);
    finish(r, out, var)
}

#[cfg(test)]
fn call_dtft_u<T: Float>(x: &[Complex<T>], sd: &[Complex<T>], p: [T; 3], m: usize) -> Call<T> {
    let (mut out, mut var, mut s) = buffers::<T>(m);
    let xr: Vec<T> = x.iter().map(|v| v.re).collect();
    let sr: Vec<T> = sd.iter().map(|v| v.re).collect();
    let r = dtft_band_u(&xr, &sr, p[0], p[1], &mut out, &mut var, &mut s);
    finish(r, out, var)
}

#[cfg(test)]
fn call_zoom_u<T: Float>(x: &[Complex<T>], sd: &[Complex<T>], p: [T; 3], m: usize) -> Call<T> {
    let (mut out, mut var, mut s) = buffers::<T>(m);
    let xr: Vec<T> = x.iter().map(|v| v.re).collect();
    let sr: Vec<T> = sd.iter().map(|v| v.re).collect();
    let r = zoom_fft_u(
        &xr,
        &sr,
        p[0],
        p[1],
        p[2],
        true,
        (&mut out, &mut var),
        &mut s,
    );
    finish(r, out, var)
}

/// Name, function, its float parameters, uses `std_dev`, real samples only.
#[cfg(test)]
type Entry<T> = (&'static str, CallFn<T>, [T; 3], usize, bool, bool);

#[cfg(test)]
fn table<T: Float>() -> Vec<Entry<T>> {
    let z = T::ZERO;
    let h = T::from_f64;
    vec![
        (
            "czt_direct",
            call_direct::<T>,
            [h(0.1), h(0.05), z],
            2,
            false,
            false,
        ),
        (
            "czt_batch",
            call_batch::<T>,
            [h(0.1), h(0.05), z],
            2,
            false,
            false,
        ),
        (
            "czt_u",
            call_czt_u::<T>,
            [h(0.1), h(0.05), z],
            2,
            true,
            false,
        ),
        ("frft_u", call_frft_u::<T>, [h(0.1), z, z], 1, true, false),
        (
            "dtft_band_u",
            call_dtft_u::<T>,
            [h(0.1), h(0.05), z],
            2,
            true,
            true,
        ),
        (
            "zoom_fft_u",
            call_zoom_u::<T>,
            [h(1.0), h(4.0), h(16.0)],
            3,
            true,
            true,
        ),
    ]
}

type Case<T> = (String, Vec<Complex<T>>, Vec<Complex<T>>, [T; 3]);

#[cfg(test)]
fn non_finite_new_functions<T: Float>() {
    let x = ramp::<T>(4);
    let sd = vec![Complex::new(T::from_f64(0.25), T::from_f64(0.25)); 4];
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let bad = T::from_f64(bad);
        for (name, f, params, used, uses_sd, real) in table::<T>() {
            let good = f(&x, &sd, params, 3);
            assert!(good.result.is_ok(), "{name} good {:?}", good.result);
            let mut cases: Vec<Case<T>> = Vec::new();
            for j in 0..4 {
                let mut bx = x.clone();
                bx[j].re = bad;
                cases.push((format!("x[{j}].re"), bx, sd.clone(), params));
                if !real {
                    let mut bx = x.clone();
                    bx[j].im = bad;
                    cases.push((format!("x[{j}].im"), bx, sd.clone(), params));
                }
            }
            if uses_sd {
                let mut b = sd.clone();
                b[1].re = bad;
                cases.push(("std_dev.re".into(), x.clone(), b, params));
                if !real {
                    let mut b = sd.clone();
                    b[2].im = bad;
                    cases.push(("std_dev.im".into(), x.clone(), b, params));
                }
            }
            for i in 0..used {
                let mut q = params;
                q[i] = bad;
                cases.push((format!("param {i}"), x.clone(), sd.clone(), q));
            }
            for (what, bx, bsd, q) in cases {
                let c = f(&bx, &bsd, q, 3);
                assert!(
                    matches!(c.result, Err(Error::InvalidInput { .. })),
                    "{name} {what} {:?}",
                    c.result
                );
                assert!(c.unchanged, "{name} {what}: out changed");
            }
        }
    }
}

#[test]
fn non_finite_inputs_of_direct_batch_and_u_functions() {
    non_finite_new_functions::<f64>();
    non_finite_new_functions::<f32>();
}

#[cfg(test)]
fn short_scratch_new_functions<T: Float>() {
    let n = 5;
    let m = 4;
    let need = czt_scratch_len(n, m).unwrap() + n + m;
    let x = ramp::<T>(n);
    let sd = [Complex::new(T::from_f64(0.25), T::from_f64(0.25))];
    let xr: Vec<T> = x.iter().map(|v| v.re).collect();
    let sr = [T::from_f64(0.25)];
    let (h, tenth) = (T::from_f64(0.125), T::from_f64(0.0625));
    let (mut out, mut var) = (zeros::<T>(m), vec![sentinel::<T>().1; m]);
    let need_n = czt_scratch_len(n, n).unwrap() + 2 * n;
    for short in [true, false] {
        let take = |need: usize| if short { need - 1 } else { need };
        let mut s = zeros::<T>(take(need));
        let rows = czt_batch(&x, n, h, tenth, &mut out, &mut s);
        let mut s = zeros::<T>(take(need));
        let a = czt_u(&x, &sd, h, tenth, &mut out, &mut var, &mut s);
        let mut s = zeros::<T>(take(need));
        let c = dtft_band_u(&xr, &sr, h, tenth, &mut out, &mut var, &mut s);
        let mut s = zeros::<T>(take(need));
        let sixteen = T::from_f64(16.0);
        let d = zoom_fft_u(
            &xr,
            &sr,
            T::ONE,
            T::from_f64(4.0),
            sixteen,
            true,
            (&mut out, &mut var),
            &mut s,
        );
        let (mut o5, mut v5) = (zeros::<T>(n), vec![sentinel::<T>().1; n]);
        let mut s = zeros::<T>(take(need_n));
        let b = frft_u(&x, &sd, h, &mut o5, &mut v5, &mut s);
        let want = [(rows, need), (a, need), (c, need), (d, need), (b, need_n)];
        for (i, (r, expected)) in want.into_iter().enumerate() {
            if short {
                match r {
                    Err(Error::Length {
                        name: "scratch",
                        expected: e,
                        found,
                    }) => {
                        assert_eq!((e, found), (expected, expected - 1), "function {i}");
                    }
                    other => panic!("function {i}: {other:?}"),
                }
            } else {
                assert!(r.is_ok(), "function {i}: {r:?}");
            }
        }
    }
}

#[test]
fn short_scratch_of_batch_and_u_functions() {
    short_scratch_new_functions::<f64>();
    short_scratch_new_functions::<f32>();
}

#[test]
fn batch_shape_errors_name_the_argument() {
    let x = ramp::<f64>(12);
    let mut s = zeros::<f64>(256);
    let name = |r: Result<(), Error>| match r {
        Err(Error::InvalidInput { name, .. } | Error::Length { name, .. }) => name,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        name(czt_batch(&x, 5, 0.0, 0.1, &mut zeros(12), &mut s)),
        "x"
    );
    assert_eq!(
        name(czt_batch(&x, 0, 0.0, 0.1, &mut zeros(12), &mut s)),
        "n"
    );
    assert_eq!(
        name(czt_batch(&x, 4, 0.0, 0.1, &mut zeros(10), &mut s)),
        "out"
    );
}

#[test]
fn std_dev_rules_of_the_four_u_functions() {
    let x = ramp::<f64>(4);
    let c = |a: f64, b: f64| Complex::new(a, b);
    let bad_lists = [
        vec![c(-1.0, 0.1)],
        vec![c(0.1, f64::NAN)],
        vec![c(f64::INFINITY, 0.1)],
        vec![c(0.1, 0.1); 2],
    ];
    for (name, f, params, _, uses_sd, real) in table::<f64>() {
        if !uses_sd {
            continue;
        }
        for (i, sd) in bad_lists.iter().enumerate() {
            if real && i == 1 {
                continue; // real samples read the real part only
            }
            let r = f(&x, sd, params, 3);
            match r.result {
                Err(
                    Error::InvalidInput {
                        name: "std_dev", ..
                    }
                    | Error::Length {
                        name: "std_dev", ..
                    },
                ) => {}
                other => panic!("{name}: {other:?}"),
            }
            assert!(r.unchanged, "{name}");
        }
        let neg_zero = f(&x, &[c(-0.0, -0.0)], params, 3);
        assert!(neg_zero.result.is_ok(), "{name} -0.0");
        let zero = f(&x, &[c(0.0, 0.0)], params, 3);
        assert!(zero.result.is_ok());
        assert!(
            zero.var
                .iter()
                .all(|v| v.re == 0.0 && v.im == 0.0 && v.cov == 0.0),
            "{name}: zero std_dev must give zero variances"
        );
    }
}

#[test]
fn zero_input_gives_exact_zero_for_every_function() {
    let x = zeros::<f64>(6);
    let sd = [Complex::new(0.5, 0.25)];
    for (name, f, params, _, _, _) in table::<f64>() {
        let r = f(&x, &sd, params, 3);
        assert!(r.result.is_ok(), "{name}");
        assert!(r.out.iter().all(|v| v.re == 0.0 && v.im == 0.0), "{name}");
    }
    let one = Complex::new(1.0, 0.0);
    let (mut out, mut s) = (zeros::<f64>(4), zeros::<f64>(64));
    czt_spiral(&x, one, one, &mut out, &mut s).unwrap();
    assert!(out.iter().all(|v| v.re == 0.0 && v.im == 0.0));
    let (mut z, mut s) = (zeros::<f64>(4), zeros::<f64>(64));
    zoom_fft(&[0.0; 5], 1.0, 4.0, 16.0, true, &mut z, &mut s).unwrap();
    assert!(z.iter().all(|v| v.re == 0.0 && v.im == 0.0));
    let (mut f, mut s) = (zeros::<f64>(5), zeros::<f64>(64));
    frft(&x, 0.25, &mut f, &mut s).unwrap();
    assert!(f.iter().all(|v| v.re == 0.0 && v.im == 0.0));
    dtft_band(&[0.0; 5], 0.1, 0.2, &mut z, &mut s).unwrap();
    assert!(z.iter().all(|v| v.re == 0.0 && v.im == 0.0));
}

#[test]
fn display_of_invalid_input_names_the_argument_and_the_rule() {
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
    let e = run_czt(&ramp::<f64>(3), f64::NAN, 0.0, 2).unwrap_err();
    let mut b = Buf([0; 128], 0);
    write!(b, "{e}").unwrap();
    let text = core::str::from_utf8(&b.0[..b.1]).unwrap();
    assert!(text.contains("start") && text.contains("cycles"), "{text}");
}

#[test]
fn subnormal_inputs_give_a_finite_result_that_matches_the_sum() {
    let tiny = f64::from_bits(1);
    let x: Vec<Complex<f64>> = (1..=4)
        .map(|k| Complex::new(tiny * count(k), 0.0))
        .collect();
    let mut out = zeros::<f64>(3);
    czt_direct(&x, tiny, tiny, &mut out).unwrap();
    for v in &out {
        assert!(
            v.re.to_bits() == (tiny * 10.0).to_bits() && v.im.to_bits() == 0,
            "{v:?}"
        );
    }
    let got = run_czt(&x, tiny, tiny, 3).unwrap();
    for v in &got {
        assert!(v.re.is_finite() && v.im.is_finite());
        assert!((v.re - tiny * 10.0).abs() <= tiny * 4.0, "{v:?}");
    }
    let tiny32 = f32::from_bits(1);
    let x32: Vec<Complex<f32>> = (1..=4_u8)
        .map(|k| Complex::new(tiny32 * 2.0 * f32::from(k), 0.0))
        .collect();
    let got = run_czt(&x32, tiny32, tiny32, 3).unwrap();
    for v in &got {
        assert!(
            v.re.is_finite() && (v.re - tiny32 * 20.0).abs() <= tiny32 * 4.0,
            "{v:?}"
        );
    }
}

#[cfg(test)]
fn random_signal(seed: &mut u64, n: usize) -> Vec<Complex<f64>> {
    let mut next = || {
        *seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        f64::from(u32::try_from(*seed >> 40).unwrap()) / 8_388_608.0 - 1.0
    };
    (0..n).map(|_| Complex::new(next(), next())).collect()
}

#[cfg(test)]
fn abs_sum(x: &[Complex<f64>]) -> f64 {
    x.iter().map(|v| v.re.hypot(v.im)).sum::<f64>().max(1.0)
}

#[cfg(test)]
fn direct_out(x: &[Complex<f64>], start: f64, step: f64, m: usize) -> Vec<Complex<f64>> {
    let mut out = zeros(m);
    czt_direct(x, start, step, &mut out).unwrap();
    out
}

#[test]
fn linearity_of_czt_direct_spiral_frft_and_dtft_band() {
    let mut seed = 20_261_226_u64;
    let (n, m) = (12_usize, 7_usize);
    let (start, step) = (0.0625, 0.023_437_5);
    let x = random_signal(&mut seed, n);
    let y = random_signal(&mut seed, n);
    let (a, b) = (Complex::new(0.5, 0.25), Complex::new(-1.25, 0.75));
    let mix: Vec<Complex<f64>> = x.iter().zip(&y).map(|(p, q)| a * *p + b * *q).collect();
    let scale = abs_sum(&x).min(abs_sum(&y)).min(abs_sum(&mix));
    let tol = budget::limit::<f64>("czt_direct", n, m, scale);
    let near = |p: &[Complex<f64>], q: &[Complex<f64>], what: &str| {
        for (u, v) in p.iter().zip(q) {
            assert!(
                (u.re - v.re).abs() <= tol && (u.im - v.im).abs() <= tol,
                "{what}: {u:?} {v:?}"
            );
        }
    };
    let combine = |p: &[Complex<f64>], q: &[Complex<f64>]| -> Vec<Complex<f64>> {
        p.iter().zip(q).map(|(u, v)| a * *u + b * *v).collect()
    };
    near(
        &run_czt(&mix, start, step, m).unwrap(),
        &combine(
            &run_czt(&x, start, step, m).unwrap(),
            &run_czt(&y, start, step, m).unwrap(),
        ),
        "czt",
    );
    near(
        &direct_out(&mix, start, step, m),
        &combine(
            &direct_out(&x, start, step, m),
            &direct_out(&y, start, step, m),
        ),
        "direct",
    );
    let mut s = zeros::<f64>(256);
    let mut run_frft = |v: &[Complex<f64>]| {
        let mut o = zeros::<f64>(n);
        frft(v, 0.125, &mut o, &mut s).unwrap();
        o
    };
    near(
        &run_frft(&mix),
        &combine(&run_frft(&x), &run_frft(&y)),
        "frft",
    );
    let sp = |v: &[Complex<f64>]| {
        let mut o = zeros::<f64>(m);
        let (ca, cw) = (Complex::new(0.8, 0.6), Complex::new(0.6, -0.8));
        czt_spiral(v, ca, cw, &mut o, &mut zeros(256)).unwrap();
        o
    };
    near(&sp(&mix), &combine(&sp(&x), &sp(&y)), "spiral");
    let dt = |v: &[Complex<f64>]| {
        let mut o = zeros::<f64>(m);
        dtft_band(v, start, step, &mut o, &mut zeros(256)).unwrap();
        o
    };
    near(&dt(&mix), &combine(&dt(&x), &dt(&y)), "dtft_band");
}

#[test]
fn zoom_fft_is_linear() {
    let mut seed = 20_261_226_u64;
    let m = 7_usize;
    let x = random_signal(&mut seed, 12);
    let y = random_signal(&mut seed, 12);
    let (a, b) = (Complex::new(0.5, 0.25), Complex::new(-1.25, 0.75));
    let scale = x
        .iter()
        .map(|v| v.re.abs())
        .sum::<f64>()
        .min(y.iter().map(|v| v.re.abs()).sum());
    let tol = budget::limit::<f64>("zoom_fft", x.len(), m, scale);
    let near = |p: &[Complex<f64>], q: &[Complex<f64>]| {
        for (u, v) in p.iter().zip(q) {
            assert!(
                (u.re - v.re).abs() <= tol && (u.im - v.im).abs() <= tol,
                "{u:?} {v:?}"
            );
        }
    };
    let band = |v: &[Complex<f64>]| {
        let (re, mut o) = (
            v.iter().map(|c| c.re).collect::<Vec<f64>>(),
            zeros::<f64>(m),
        );
        zoom_fft(&re, 1.0, 5.0, 16.0, false, &mut o, &mut zeros(256)).unwrap();
        o
    };
    let (xr, yr): (Vec<_>, Vec<_>) = (
        x.iter().map(|c| Complex::new(c.re, 0.0)).collect(),
        y.iter().map(|c| Complex::new(c.re, 0.0)).collect(),
    );
    let (ar, br) = (a.re, b.re);
    let mixr: Vec<Complex<f64>> = xr
        .iter()
        .zip(&yr)
        .map(|(p, q)| Complex::new(ar * p.re + br * q.re, 0.0))
        .collect();
    let (bx, by) = (band(&xr), band(&yr));
    let want: Vec<Complex<f64>> = bx
        .iter()
        .zip(&by)
        .map(|(p, q)| Complex::new(ar * p.re + br * q.re, ar * p.im + br * q.im))
        .collect();
    near(&band(&mixr), &want);
}

#[test]
fn parseval_impulse_shift_and_round_trip() {
    let mut seed = 20_261_226_u64;
    let (n, m) = (12_usize, 7_usize);
    let (start, step) = (0.0625, 0.023_437_5);
    let x = random_signal(&mut seed, n);
    let tol = budget::limit::<f64>("czt", n, m, abs_sum(&x));
    // D4.2 Parseval for the DFT case
    let out = run_czt(&x, 0.0, 1.0 / count(n), n).unwrap();
    let lhs: f64 = out.iter().map(|v| v.re * v.re + v.im * v.im).sum();
    let rhs: f64 = count(n) * x.iter().map(|v| v.re * v.re + v.im * v.im).sum::<f64>();
    assert!((lhs - rhs).abs() <= 1e-12 * rhs, "parseval {lhs} {rhs}");

    // D4.3 impulse and D4.4 shift
    let tau = 2.0 * core::f64::consts::PI;
    for j in [0, 1, n - 1] {
        let mut d = zeros::<f64>(n);
        d[j] = Complex::new(1.0, 0.0);
        let out = run_czt(&d, start, step, m).unwrap();
        for (k, v) in out.iter().enumerate() {
            let (s, c) = (-tau * (count(j) * (start + count(k) * step)).fract()).sin_cos();
            assert!(
                (v.re - c).abs() < 1e-13 && (v.im - s).abs() < 1e-13,
                "impulse {j} {k}"
            );
            assert!((v.re.hypot(v.im) - 1.0).abs() < 1e-13);
        }
    }
    let mut shifted = vec![Complex::ZERO];
    shifted.extend_from_slice(&x);
    let (base, moved) = (
        run_czt(&x, start, step, m).unwrap(),
        run_czt(&shifted, start, step, m).unwrap(),
    );
    for (k, (p, q)) in base.iter().zip(&moved).enumerate() {
        let (s, c) = (-tau * (start + count(k) * step)).sin_cos();
        let want = *p * Complex::new(c, s);
        assert!(
            (q.re - want.re).abs() <= tol && (q.im - want.im).abs() <= tol,
            "shift {k}"
        );
    }

    // D4.12 round trip
    let fwd = run_czt(&x, 0.0, 1.0 / count(n), n).unwrap();
    let back = run_czt(&fwd, 0.0, -1.0 / count(n), n).unwrap();
    for (p, q) in x.iter().zip(&back) {
        assert!((p.re - q.re / count(n)).abs() < 1e-13 && (p.im - q.im / count(n)).abs() < 1e-13);
    }
}

#[test]
fn adjacent_zoom_bands_equal_the_union() {
    let xr: Vec<f64> = ramp::<f64>(9).iter().map(|v| v.re).collect();
    let (mut whole, mut s) = (zeros::<f64>(8), zeros::<f64>(256));
    zoom_fft(&xr, 0.0, 8.0, 16.0, false, &mut whole, &mut s).unwrap();
    let (mut lo, mut hi) = (zeros::<f64>(4), zeros::<f64>(4));
    zoom_fft(&xr, 0.0, 4.0, 16.0, false, &mut lo, &mut s).unwrap();
    zoom_fft(&xr, 4.0, 8.0, 16.0, false, &mut hi, &mut s).unwrap();
    let joined: Vec<Complex<f64>> = lo.iter().chain(&hi).copied().collect();
    fixture_close::<f64>(&flat(&joined), &flat(&whole), 9, 9.0, "zoom_fft");
}

#[test]
fn unit_circle_spiral_equals_czt() {
    let tau = 2.0 * core::f64::consts::PI;
    for (start, step, n, m) in [(0.125, 0.0625, 7_usize, 6_usize), (-0.25, 0.1875, 9, 5)] {
        let x = ramp::<f64>(n);
        let (sa, ca) = (tau * start).sin_cos();
        let (sw, cw) = (-tau * step).sin_cos();
        let mut out = zeros::<f64>(m);
        let mut s = zeros::<f64>(256);
        czt_spiral(
            &x,
            Complex::new(ca, sa),
            Complex::new(cw, sw),
            &mut out,
            &mut s,
        )
        .unwrap();
        let by_czt = run_czt(&x, start, step, m).unwrap();
        fixture_close::<f64>(&flat(&out), &flat(&by_czt), n, abs_sum(&x), "czt_spiral");
    }
}

/// Oracle variances of the sum with kernel angle 2 pi j (start + k step): flat re, im, cov.
#[cfg(test)]
fn variance_sum(sd: &[Complex<f64>], n: usize, start: f64, step: f64, m: usize) -> Vec<f64> {
    let mut out = Vec::new();
    for k in 0..m {
        let f = start + count(k) * step;
        let (mut vr, mut vi, mut cv) = (0.0, 0.0, 0.0);
        for j in 0..n {
            let s = if sd.len() == 1 { sd[0] } else { sd[j] };
            let (sn, c) = (2.0 * core::f64::consts::PI * (count(j) * f).fract()).sin_cos();
            vr += s.re * s.re * c * c + s.im * s.im * sn * sn;
            vi += s.re * s.re * sn * sn + s.im * s.im * c * c;
            cv += (s.im * s.im - s.re * s.re) * sn * c;
        }
        out.extend([vr, vi, cv]);
    }
    out
}

#[cfg(test)]
fn flat_var<T: Float>(v: &[Variance<T>]) -> Vec<f64> {
    v.iter()
        .flat_map(|q| [q.re.to_f64(), q.im.to_f64(), q.cov.to_f64()])
        .collect()
}

#[cfg(test)]
fn fresh_variances<T: Float>(function: &str) {
    for p in points(function) {
        let a = &p.args;
        let x = complex_list::<T>(a[3]);
        let sd = complex_list::<T>(a[4]);
        let m: usize = a[2].parse().unwrap();
        let mut out = zeros(m);
        let mut s = zeros(czt_scratch_len(x.len(), m).unwrap() + x.len() + m);
        let mut var = vec![sentinel::<T>().1; m];
        let (start, step) = (num(a[0]), num(a[1]));
        match function {
            "frft_u" => frft_u(&x, &sd, step, &mut out, &mut var, &mut s).unwrap(),
            "dtft_band_u" => dtft_band_u(&x, &sd, start, step, &mut out, &mut var, &mut s).unwrap(),
            "zoom_fft_u" => {
                let real: Vec<T> = x.iter().map(|v| v.re).collect();
                let sigma: Vec<T> = sd.iter().map(|v| v.re).collect();
                let high = T::from_f64(start.to_f64() + count(m) * step.to_f64());
                zoom_fft_u(
                    &real,
                    &sigma,
                    start,
                    high,
                    T::ONE,
                    false,
                    (&mut out, &mut var),
                    &mut s,
                )
                .unwrap();
            }
            _ => czt_u(&x, &sd, start, step, &mut out, &mut var, &mut s).unwrap(),
        }
        let mut got = flat(&out);
        got.extend(flat_var(&var));
        close::<T>(&got, &p.oracle, x.len() + 2, p.scale, function);
    }
}

#[test]
fn fresh_points_czt_u_variances() {
    for function in ["czt_u", "frft_u", "dtft_band_u", "zoom_fft_u"] {
        fresh_variances::<f64>(function);
        fresh_variances::<f32>(function);
    }
}

#[test]
fn fresh_points_inverse_batch_and_amplitude() {
    for function in ["frft_inverse", "czt_batch", "amplitude_phase_u"] {
        replay::<f64>(function);
        replay::<f32>(function);
    }
}

#[test]
fn u_functions_have_the_bits_of_the_plain_ones_and_the_oracle_variances() {
    let n = 6;
    let x = ramp::<f64>(n);
    let sd: Vec<Complex<f64>> = (0..n)
        .map(|j| Complex::new(0.125 * count(j + 1), 0.0625))
        .collect();
    let xr: Vec<f64> = x.iter().map(|v| v.re).collect();
    let sr: Vec<f64> = sd.iter().map(|v| v.re).collect();
    let sr_c: Vec<Complex<f64>> = sr.iter().map(|v| Complex::new(*v, 0.0)).collect();
    let same = |a: &[Complex<f64>], b: &[Complex<f64>], what: &str| {
        let ok = a
            .iter()
            .zip(b)
            .all(|(p, q)| p.re.to_bits() == q.re.to_bits() && p.im.to_bits() == q.im.to_bits());
        assert!(ok && a.len() == b.len(), "{what}");
    };
    let sentinel_var = |m: usize| vec![sentinel::<f64>().1; m];
    let near = |got: &[Variance<f64>], want: Vec<f64>, what: &str| {
        let scale: f64 = sd.iter().map(|s| s.re * s.re + s.im * s.im).sum();
        for (g, w) in flat_var(got).iter().zip(&want) {
            assert!((g - w).abs() <= 1e-12 * scale, "{what}: {g} {w}");
        }
    };
    // czt_u
    let (mut o, mut v, mut s) = (zeros::<f64>(5), sentinel_var(5), zeros::<f64>(256));
    czt_u(&x, &sd, 0.125, 0.0625, &mut o, &mut v, &mut s).unwrap();
    same(&o, &run_czt(&x, 0.125, 0.0625, 5).unwrap(), "czt_u");
    near(&v, variance_sum(&sd, n, 0.125, 0.0625, 5), "czt_u");
    // frft_u
    let (mut o, mut v) = (zeros::<f64>(n), sentinel_var(n));
    frft_u(&x, &sd, 0.125, &mut o, &mut v, &mut s).unwrap();
    let mut plain = zeros::<f64>(n);
    frft(&x, 0.125, &mut plain, &mut s).unwrap();
    same(&o, &plain, "frft_u");
    near(&v, variance_sum(&sd, n, 0.0, 0.125, n), "frft_u");
    // dtft_band_u, real samples
    let (mut o, mut v) = (zeros::<f64>(5), sentinel_var(5));
    dtft_band_u(&xr, &sr, 0.125, 0.0625, &mut o, &mut v, &mut s).unwrap();
    let mut plain = zeros::<f64>(5);
    dtft_band(&xr, 0.125, 0.0625, &mut plain, &mut s).unwrap();
    same(&o, &plain, "dtft_band_u");
    near(&v, variance_sum(&sr_c, n, 0.125, 0.0625, 5), "dtft_band_u");
    // zoom_fft_u, one std_dev for all samples
    let one = [0.25];
    let one_c = [Complex::new(0.25, 0.0)];
    let (mut o, mut v) = (zeros::<f64>(5), sentinel_var(5));
    zoom_fft_u(&xr, &one, 1.0, 5.0, 16.0, true, (&mut o, &mut v), &mut s).unwrap();
    let mut plain = zeros::<f64>(5);
    zoom_fft(&xr, 1.0, 5.0, 16.0, true, &mut plain, &mut s).unwrap();
    same(&o, &plain, "zoom_fft_u");
    let scale: f64 = 0.0625 * count(n);
    let want = variance_sum(&one_c, n, 1.0 / 16.0, 4.0 / 16.0 / 4.0, 5);
    for (g, w) in flat_var(&v).iter().zip(&want) {
        assert!((g - w).abs() <= 1e-12 * scale, "zoom_fft_u: {g} {w}");
    }
}

#[test]
fn variances_scale_with_the_square_and_add_over_samples() {
    let n = 6;
    let x = ramp::<f64>(n);
    let sd: Vec<Complex<f64>> = (0..n)
        .map(|j| Complex::new(0.125 * count(j + 1), 0.0625))
        .collect();
    let mut s = zeros::<f64>(256);
    let run_u = |sd: &[Complex<f64>], s: &mut [Complex<f64>]| {
        let (mut o, mut v) = (zeros::<f64>(5), vec![sentinel::<f64>().1; 5]);
        czt_u(&x, sd, 0.125, 0.0625, &mut o, &mut v, s).unwrap();
        v
    };
    let base = run_u(&sd, &mut s);
    for c in [2.0, 0.5, 0.3, 7.0] {
        let scaled: Vec<Complex<f64>> = sd
            .iter()
            .map(|v| Complex::new(v.re * c, v.im * c))
            .collect();
        let got = run_u(&scaled, &mut s);
        for (g, b) in got.iter().zip(&base) {
            for (p, q) in [(g.re, b.re), (g.im, b.im), (g.cov, b.cov)] {
                assert!(
                    (p - c * c * q).abs() <= 1e-12 * c * c * (b.re + b.im),
                    "c {c}"
                );
            }
        }
    }
    // additive over samples: impulses of one sample each
    let mut sum = [Variance {
        re: 0.0,
        im: 0.0,
        cov: 0.0,
    }; 5];
    for j in 0..n {
        let mut one = vec![Complex::new(0.0, 0.0); n];
        one[j] = sd[j];
        for (t, v) in sum.iter_mut().zip(run_u(&one, &mut s)) {
            t.re += v.re;
            t.im += v.im;
            t.cov += v.cov;
        }
    }
    for (t, b) in sum.iter().zip(&base) {
        let tol = 1e-12 * (b.re + b.im);
        assert!(
            (t.re - b.re).abs() <= tol
                && (t.im - b.im).abs() <= tol
                && (t.cov - b.cov).abs() <= tol
        );
    }
}

#[cfg(test)]
fn monte_carlo(v: Complex<f64>, q: Variance<f64>) -> (f64, f64) {
    let mut seed = 99_u64;
    let mut uniform = || {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from(u32::try_from(seed >> 40).unwrap()) + 0.5) / 16_777_216.0
    };
    let draws = 40_000_u32;
    let rho = q.cov / (q.re * q.im).sqrt();
    let (mut sa, mut sa2, mut sp, mut sp2) = (0.0, 0.0, 0.0, 0.0);
    let phase0 = v.im.atan2(v.re);
    for _ in 0..draws {
        let (u1, u2) = (uniform(), uniform());
        let rad = (-2.0 * u1.ln()).sqrt();
        let (e2, e1) = (2.0 * core::f64::consts::PI * u2).sin_cos();
        let (g1, g2) = (rad * e1, rad * e2);
        let dr = q.re.sqrt() * g1;
        let di = q.im.sqrt() * (rho * g1 + (1.0 - rho * rho).sqrt() * g2);
        let amp = (v.re + dr).hypot(v.im + di);
        let mut ph = (v.im + di).atan2(v.re + dr) - phase0;
        ph -= (ph / (2.0 * core::f64::consts::PI)).round() * 2.0 * core::f64::consts::PI;
        sa += amp;
        sa2 += amp * amp;
        sp += ph;
        sp2 += ph * ph;
    }
    let nn = f64::from(draws);
    let sd_a = ((sa2 - sa * sa / nn) / (nn - 1.0)).sqrt();
    let sd_p = ((sp2 - sp * sp / nn) / (nn - 1.0)).sqrt();
    (sd_a, sd_p)
}

#[test]
fn amplitude_phase_first_order_and_limit() {
    let cases = [
        (
            Complex::new(10.0_f64, 0.0),
            Variance {
                re: 0.01,
                im: 0.04,
                cov: 0.0,
            },
        ),
        (
            Complex::new(3.0, 4.0),
            Variance {
                re: 0.04,
                im: 0.09,
                cov: 0.03,
            },
        ),
        (
            Complex::new(-2.0, 5.0),
            Variance {
                re: 0.02,
                im: 0.01,
                cov: -0.01,
            },
        ),
    ];
    for (v, q) in cases {
        let (a, p) = amplitude_phase_u(v, q).unwrap();
        let r2 = v.re * v.re + v.im * v.im;
        let var_a = (v.re * v.re * q.re + v.im * v.im * q.im + 2.0 * v.re * v.im * q.cov) / r2;
        let var_p =
            (v.im * v.im * q.re + v.re * v.re * q.im - 2.0 * v.re * v.im * q.cov) / (r2 * r2);
        assert!(
            (a - var_a.sqrt()).abs() < 1e-14 && (p - var_p.sqrt()).abs() < 1e-14,
            "{v:?}"
        );
        // Monte Carlo with a fixed seed: the spread is within 3 sigma of its own error
        let (sd_a, sd_p) = monte_carlo(v, q);
        assert!(
            (sd_a - a).abs() <= 3.0 * a / (2.0 * 40_000.0_f64).sqrt() + 0.01 * a,
            "amp {sd_a} {a}"
        );
        assert!(
            (sd_p - p).abs() <= 3.0 * p / (2.0 * 40_000.0_f64).sqrt() + 0.01 * p,
            "phase {sd_p} {p}"
        );
    }
    // D4.17: nonnegative, and both go to 0 with the variance
    let mut last = (f64::INFINITY, f64::INFINITY);
    for e in [1.0e-6, 1.0e-12, 1.0e-20, 1.0e-30, 0.0] {
        let (a, p) = amplitude_phase_u(
            Complex::new(3.0, 4.0),
            Variance {
                re: e,
                im: e,
                cov: 0.0,
            },
        )
        .unwrap();
        assert!(a >= 0.0 && p >= 0.0 && a <= last.0 && p <= last.1, "{e}");
        last = (a, p);
    }
    assert_eq!(last, (0.0, 0.0));
}

#[test]
fn large_phase_matches_fresh_oracle() {
    for p in points("large_phase") {
        let n: usize = p.args[0].parse().unwrap();
        assert!([4096, 65536].contains(&n));
        large_phase::<f64>(&p, n);
        large_phase::<f32>(&p, n);
    }
}

#[cfg(test)]
fn large_phase<T: Float>(p: &Point, n: usize) {
    let mut x = zeros::<T>(n);
    let indices: Vec<usize> = p.args[4].split(',').map(|v| v.parse().unwrap()).collect();
    for (j, value) in indices.into_iter().zip(complex_list::<T>(p.args[5])) {
        x[j] = value;
    }
    let m = p.args[3].parse().unwrap();
    let got = run_czt(&x, num(p.args[1]), num(p.args[2]), m).unwrap();
    fixture_close::<T>(&flat(&got), &p.oracle, n, p.scale, "czt");
}

/// Call every slice-output transform with the same bounded input and buffer controls.
#[cfg(test)]
fn edge_call<T: Float>(
    name: &str,
    x: &[Complex<T>],
    sd: &[Complex<T>],
    p: [T; 3],
    m: usize,
    work: usize,
) -> Call<T> {
    let (so, sv) = sentinel::<T>();
    let mut out = vec![so; m];
    let mut var = vec![sv; m];
    let mut scratch = zeros::<T>(work);
    let xr: Vec<T> = x.iter().map(|v| v.re).collect();
    let sr: Vec<T> = sd.iter().map(|v| v.re).collect();
    let one = Complex::new(T::ONE, T::ZERO);
    let r = match name {
        "czt_direct" => czt_direct(x, p[0], p[1], &mut out),
        "czt" => czt(x, p[0], p[1], &mut out, &mut scratch),
        "czt_batch" => czt_batch(x, x.len().max(1), p[0], p[1], &mut out, &mut scratch),
        "czt_spiral" => czt_spiral(x, one, Complex::new(p[0], p[1]), &mut out, &mut scratch),
        "frft" => frft(x, p[0], &mut out, &mut scratch),
        "frft_inverse" => frft_inverse(x, &mut out, &mut scratch),
        "dtft_band_real" => dtft_band(&xr, p[0], p[1], &mut out, &mut scratch),
        "dtft_band_complex" => dtft_band(x, p[0], p[1], &mut out, &mut scratch),
        "zoom_fft" => zoom_fft(&xr, p[0], p[1], p[2], true, &mut out, &mut scratch),
        "czt_u" => czt_u(x, sd, p[0], p[1], &mut out, &mut var, &mut scratch),
        "frft_u" => frft_u(x, sd, p[0], &mut out, &mut var, &mut scratch),
        "dtft_band_u_real" => dtft_band_u(&xr, &sr, p[0], p[1], &mut out, &mut var, &mut scratch),
        "dtft_band_u_complex" => dtft_band_u(x, sd, p[0], p[1], &mut out, &mut var, &mut scratch),
        "zoom_fft_u" => zoom_fft_u(
            &xr,
            &sr,
            p[0],
            p[1],
            p[2],
            true,
            (&mut out, &mut var),
            &mut scratch,
        ),
        "band_frequencies" => {
            let mut grid = vec![so.re; m];
            let r = band_frequencies(p[0], p[1], true, &mut grid);
            for (v, re) in out.iter_mut().zip(grid) {
                v.re = re;
            }
            r
        }
        _ => panic!("unknown transform {name}"),
    };
    finish(r, out, var)
}

#[cfg(test)]
const EDGE_TRANSFORMS: [&str; 15] = [
    "czt_direct",
    "czt",
    "czt_batch",
    "czt_spiral",
    "frft",
    "frft_inverse",
    "dtft_band_real",
    "dtft_band_complex",
    "zoom_fft",
    "czt_u",
    "frft_u",
    "dtft_band_u_real",
    "dtft_band_u_complex",
    "zoom_fft_u",
    "band_frequencies",
];

#[cfg(test)]
fn empty_output_checks<T: Float>() {
    let x = ramp::<T>(2);
    let sd = [Complex::ZERO];
    let p = [T::from_f64(0.125), T::from_f64(0.25), T::ONE];
    for name in EDGE_TRANSFORMS {
        let r = edge_call(name, &x, &sd, p, 0, 0);
        if name == "frft_inverse" {
            assert_eq!(
                r.result,
                Err(Error::Length {
                    name: "out",
                    expected: 2,
                    found: 0
                })
            );
        } else {
            assert_eq!(r.result, Ok(()), "{name}");
        }
        assert!(r.unchanged, "{name}");
        let r = edge_call(name, &[], &sd, p, 0, 0);
        if name == "band_frequencies" {
            assert_eq!(r.result, Ok(()));
        } else {
            assert!(
                matches!(r.result, Err(Error::Length { name: "x", .. })),
                "{name}: {:?}",
                r.result
            );
        }
        if name == "frft_inverse" {
            continue;
        }
        let mut bad = p;
        bad[0] = T::from_f64(f64::NAN);
        let r = edge_call(name, &x, &sd, bad, 0, 0);
        assert!(
            matches!(r.result, Err(Error::InvalidInput { .. })),
            "{name}: {:?}",
            r.result
        );
        assert!(r.unchanged, "{name}");
        if name != "band_frequencies" {
            let bad_x = [Complex::new(T::from_f64(f64::INFINITY), T::ZERO); 2];
            let r = edge_call(name, &bad_x, &sd, p, 0, 0);
            assert!(
                matches!(r.result, Err(Error::InvalidInput { name: "x", .. })),
                "{name}: {:?}",
                r.result
            );
        }
    }
}

#[test]
fn every_transform_checks_empty_output_before_returning() {
    empty_output_checks::<f64>();
    empty_output_checks::<f32>();
}

#[cfg(test)]
fn bounded_edges<T: Float>() {
    let mut seed = 20_261_226_u64;
    for trial in 0..128 {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        let n = 1 + usize::try_from((seed >> 32) % 8).unwrap();
        let m = usize::try_from((seed >> 40) % 9).unwrap();
        let mut x = ramp::<T>(n);
        let mut sd = vec![Complex::ZERO];
        let mut p = [T::from_f64(0.125), T::from_f64(0.25), T::ONE];
        let work = if trial % 6 == 0 { 0 } else { 128 };
        match trial % 6 {
            1 => x[0].re = T::from_f64(f64::NAN),
            2 => p[0] = T::from_f64(f64::INFINITY),
            3 => sd[0].re = -T::ONE,
            4 => sd.clear(),
            _ => (),
        }
        for name in EDGE_TRANSFORMS {
            let m = if name == "frft_inverse" { n } else { m };
            let r = edge_call(name, &x, &sd, p, m, work);
            if trial % 6 == 5 {
                assert_eq!(r.result, Ok(()), "valid input: {name} {trial}");
            }
            match r.result {
                Ok(()) => {
                    assert!(flat(&r.out).iter().all(|v| v.is_finite()), "{name} {trial}");
                    assert!(
                        flat_var(&r.var).iter().all(|v| v.is_finite()),
                        "{name} {trial}"
                    );
                    let invalid = (trial % 6 == 1 && name != "band_frequencies")
                        || (trial % 6 == 2 && name != "frft_inverse")
                        || ((trial % 6 == 3 || trial % 6 == 4) && name.contains("_u"));
                    assert!(!invalid, "accepted invalid input: {name} {trial}");
                }
                Err(Error::InvalidInput { .. } | Error::Length { .. }) => {
                    assert!(r.unchanged, "{name} {trial}");
                }
                other => panic!("unexpected {name} {trial}: {other:?}"),
            }
        }
    }
}

#[test]
fn bounded_fuzz_of_every_transform_has_no_panic() {
    bounded_edges::<f64>();
    bounded_edges::<f32>();
}

#[test]
fn write_error_display_propagates_a_failing_formatter() {
    use core::fmt::Write;
    struct Reject;
    impl Write for Reject {
        fn write_str(&mut self, _: &str) -> core::fmt::Result {
            Err(core::fmt::Error)
        }
    }
    assert_eq!(Error::Write.to_string(), "the writer reported an error");
    assert_eq!(write!(Reject, "{}", Error::Write), Err(core::fmt::Error));
}

// D7.11: the unpacked crate must be its own workspace root when TMPDIR is under target/.
// The gate script is not in the published package, so the test returns there.
#[test]
fn package_test_is_isolated_from_the_enclosing_workspace() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tools/gate.sh");
    let Ok(gate) = std::fs::read_to_string(path) else {
        return;
    };
    let unpack = gate.find("extractall").expect("unpack step");
    let root = gate
        .find("[workspace]")
        .expect("unpacked manifest becomes a workspace root");
    let run = gate
        .find("cargo test --offline) > \"$PKG_OUT\"")
        .expect("package test run");
    assert!(unpack < root && root < run);
    assert!(gate.contains("unpacked/ricemath-czt-*/Cargo.toml"));
    assert!(gate.contains("cargo package --no-verify"));
}

// Bindings are repository checks. The source package has no language wrappers.
#[test]
fn fresh_points_bindings_match_rust_and_oracle() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gate.sh").is_file() {
        return;
    }
    let mut input = String::new();
    for function in [
        "czt_direct",
        "czt",
        "czt_batch",
        "czt_spiral",
        "band_frequencies",
        "zoom_fft",
        "frft",
        "frft_inverse",
        "dtft_band",
        "dtft_band_complex",
        "czt_u",
        "frft_u",
        "dtft_band_u",
        "dtft_band_real_u",
        "zoom_fft_u",
        "amplitude_phase_u",
    ] {
        let source = match function {
            "dtft_band_complex" => "czt",
            "dtft_band_real_u" => "zoom_fft_u",
            other => other,
        };
        for p in points(source).into_iter().take(20) {
            binding_row::<f64>(&mut input, function, &p, 64);
            binding_row::<f32>(&mut input, function, &p, 32);
        }
    }
    let mut child = Command::new("python3")
        .args([
            "-I",
            "-c",
            BINDING_REPLAY,
            root.to_str().unwrap(),
            GO_REPLAY,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(
        result.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        String::from_utf8_lossy(&result.stdout)
            .contains("640 binding rows; five-surface errors and Go bounds passed")
    );
}

#[cfg(test)]
fn binding_row<T: Float>(text: &mut String, function: &str, p: &Point, precision: u32) {
    use core::fmt::Write;
    let (got, n) = binding_value::<T>(function, p);
    let scale = if function == "band_frequencies" {
        p.args[1].parse::<f64>().unwrap().max(1.0) / 32.0
    } else {
        p.scale
    };
    close::<T>(&got, &p.oracle, n + 2, scale, function);
    let values = |v: &[f64]| {
        v.iter()
            .map(|x| format!("{x:.17e}"))
            .collect::<Vec<_>>()
            .join(",")
    };
    writeln!(
        text,
        "{function}\t{precision}\t{}\t{}\t{}\t{}\t{}",
        p.args.join(";"),
        values(&got),
        values(&p.oracle),
        32.0 * count(n + 3) * T::EPSILON.to_f64() * scale,
        if function == "czt" {
            czt_scratch_len(n, got.len() / 2).unwrap()
        } else {
            0
        }
    )
    .unwrap();
}

#[cfg(test)]
fn binding_value<T: Float>(function: &str, p: &Point) -> (Vec<f64>, usize) {
    let a = &p.args;
    if function == "band_frequencies" {
        let mut out = vec![T::ZERO; a[2].parse().unwrap()];
        band_frequencies(num(a[0]), num(a[1]), a[3] == "1", &mut out).unwrap();
        return (out.iter().map(|v| v.to_f64()).collect(), 3);
    }
    if function == "dtft_band_complex" {
        let x = complex_list::<T>(a[3]);
        let mut out = zeros(a[2].parse().unwrap());
        let mut scratch = zeros(256);
        dtft_band(&x, num(a[0]), num(a[1]), &mut out, &mut scratch).unwrap();
        return (flat(&out), x.len());
    }
    if !function.ends_with("_u") || function == "amplitude_phase_u" {
        return run::<T>(function, p);
    }
    let x = complex_list::<T>(a[3]);
    let sd = complex_list::<T>(a[4]);
    let m: usize = a[2].parse().unwrap();
    let mut out = zeros(m);
    let mut scratch = zeros(256);
    let mut variance = vec![sentinel::<T>().1; m];
    let (start, step) = (num(a[0]), num(a[1]));
    match function {
        "czt_u" => czt_u(&x, &sd, start, step, &mut out, &mut variance, &mut scratch).unwrap(),
        "frft_u" => frft_u(&x, &sd, step, &mut out, &mut variance, &mut scratch).unwrap(),
        "dtft_band_u" => {
            dtft_band_u(&x, &sd, start, step, &mut out, &mut variance, &mut scratch).unwrap();
        }
        _ => {
            let real: Vec<T> = x.iter().map(|v| v.re).collect();
            let sigma: Vec<T> = sd.iter().map(|v| v.re).collect();
            if function == "dtft_band_real_u" {
                dtft_band_u(
                    &real,
                    &sigma,
                    start,
                    step,
                    &mut out,
                    &mut variance,
                    &mut scratch,
                )
                .unwrap();
            } else {
                let high = T::from_f64(start.to_f64() + count(m) * step.to_f64());
                zoom_fft_u(
                    &real,
                    &sigma,
                    start,
                    high,
                    T::ONE,
                    false,
                    (&mut out, &mut variance),
                    &mut scratch,
                )
                .unwrap();
            }
        }
    }
    let mut got = flat(&out);
    got.extend(flat_var(&variance));
    (got, x.len())
}

#[cfg(test)]
const BINDING_REPLAY: &str = r"
import ctypes as C
import json
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile

root = Path(sys.argv[1])
sys.path.insert(0, str(root / 'python'))
import pyrmathczt as py

# Load the release artifact explicitly, separate from the Python package loader.
lib = C.CDLL(str(root / 'target/release/libricemath_czt_capi.so'))
rows = [line.split('\t') for line in sys.stdin.read().splitlines()]

def numbers(s):
    return [float(v) for v in s.split(',')] if s else []

def pairs(s):
    v = numbers(s)
    return [complex(*v[i:i+2]) for i in range(0, len(v), 2)]

def case(row):
    name, bits, args = row[:3]
    a = args.split(';')
    v = [float(t) if ',' not in t else 0 for t in a]
    m, x, sd = 1, [], []
    params = []
    if name == 'amplitude_phase_u':
        params = v
    elif name == 'band_frequencies':
        m, params = int(v[2]), [v[0], v[1], int(v[3])]
    elif name == 'czt_spiral':
        m, x, params = int(v[4]), pairs(a[5]), [complex(*v[:2]), complex(*v[2:4])]
    elif name == 'zoom_fft':
        m, x = int(v[3]), [z.real for z in pairs(a[5])]
        params = [*v[:3], int(v[4])]
    elif name == 'frft_inverse':
        x = pairs(a[0]); m = len(x)
    elif name == 'frft':
        x = pairs(a[1]); m = len(x); params = [v[0]]
    else:
        m = int(v[2]); params = v[:2]
        x = numbers(a[3]) if name == 'dtft_band' else pairs(a[3])
        if name.endswith('_u'):
            sd = pairs(a[4])
            if name in ('zoom_fft_u', 'dtft_band_real_u'):
                x, sd = [z.real for z in x], [z.real for z in sd]
            if name == 'zoom_fft_u':
                params = [v[0], v[0] + m*v[1], 1.0, 0]
            if name == 'frft_u':
                params = [v[1]]
    return name, int(bits), x, sd, m, params

def flatten(result, uncertain=False):
    if uncertain:
        values, variance = result
        return flatten(values) + [v for triple in variance for v in triple]
    return [p for z in result for p in ((z.real, z.imag) if isinstance(z, complex) else (z,))]

def python_call(c):
    name, bits, x, sd, m, p = c
    fn = getattr(py, {'dtft_band_complex':'dtft_band', 'dtft_band_real_u':'dtft_band_u'}.get(name, name))
    if name == 'amplitude_phase_u':
        return list(fn(complex(*p[:2]), tuple(p[2:]), precision=bits))
    args = [x] if x else []
    if sd: args += [sd]
    if name == 'czt_batch': args += [len(x)]
    if name in ('band_frequencies', 'zoom_fft', 'zoom_fft_u'):
        p = [*p[:-1], bool(p[-1])]
    args += p
    if name not in ('frft', 'frft_inverse', 'frft_u'): args += [m]
    return flatten(fn(*args, precision=bits), bool(sd))

def c_call(c):
    name, bits, x, sd, m, p = c
    real = C.c_double if bits == 64 else C.c_float
    class Z(C.Structure):
        _fields_ = [('re', real), ('im', real)]
    class V(C.Structure):
        _fields_ = [('re', real), ('im', real), ('cov', real)]
    class D(C.Structure):
        _fields_ = [('kind', C.c_int32), ('name', C.c_char*32), ('reason', C.c_char*64)]
    symbol = {'dtft_band':'dtft_band_real', 'dtft_band_complex':'dtft_band', 'dtft_band_real_u':'dtft_band_real_u'}.get(name, name)
    fn = getattr(lib, 'rm_czt_' + symbol + ('_f32' if bits == 32 else ''))
    args = []
    def array(values):
        t = Z if isinstance(values[0], complex) else real
        return (t*len(values))(*[Z(z.real,z.imag) if t is Z else z for z in values])
    if x: args += [array(x), C.c_size_t(len(x))]
    if sd: args += [array(sd), C.c_size_t(len(sd))]
    if name == 'czt_batch': args += [C.c_size_t(len(x))]
    if name == 'amplitude_phase_u':
        amp, phase = real(), real()
        args = [Z(*p[:2]), V(*p[2:]), C.pointer(amp), C.pointer(phase)]
    else:
        for i, value in enumerate(p):
            if isinstance(value, complex): args += [Z(value.real, value.imag)]
            elif name in ('band_frequencies','zoom_fft','zoom_fft_u') and i == len(p)-1:
                args += [C.c_int32(value)]
            else: args += [real(value)]
        out = ((real if name == 'band_frequencies' else Z)*m)()
        args += [out, C.c_size_t(m)]
        if sd:
            variance = (V*m)(); args += [variance, C.c_size_t(m)]
        if name not in ('band_frequencies', 'czt_direct'):
            args += [(Z*256)(), C.c_size_t(256)]
    detail = D(); args += [C.pointer(detail)]
    fn.argtypes = [type(arg) for arg in args]; fn.restype = C.c_int32
    status = fn(*args)
    assert status == 0, (name,bits,status,detail.name,detail.reason)
    if name == 'amplitude_phase_u': return [amp.value,phase.value]
    values = [v for z in out for v in ([z.re,z.im] if name != 'band_frequencies' else [z])]
    if sd: values += [v for q in variance for v in (q.re,q.im,q.cov)]
    return values

def check(got, row, surface, exact):
    want, oracle = numbers(row[3]), numbers(row[4])
    bound = float(row[5]); bits = int(row[1])
    assert len(got) == len(want) == len(oracle), (surface,row[:3],len(got),len(want))
    for i,(g,w,o) in enumerate(zip(got,want,oracle,strict=True)):
        assert abs(g-w) <= bound and abs(g-o) <= bound, (surface,row[0],bits,i,g,w,o,bound)
        if exact:
            fmt = '<d' if bits == 64 else '<f'
            assert struct.pack(fmt,g) == struct.pack(fmt,w), (surface,row[0],bits,i,g,w)

for row in rows:
    c = case(row)
    if row[0] == 'czt':
        size = C.c_size_t()
        detail = C.create_string_buffer(100)
        fn = lib.rm_czt_czt_scratch_len
        fn.argtypes = [C.c_size_t, C.c_size_t, C.POINTER(C.c_size_t), C.c_void_p]
        fn.restype = C.c_int32
        assert fn(len(c[2]), c[4], C.byref(size), detail) == 0
        assert size.value == py.czt_scratch_len(len(c[2]), c[4]) == int(row[6])
    check(c_call(c),row,'C',True)
    check(python_call(c),row,'Python',True)

# Go source is test code. No expected values are stored in temporary files.
with tempfile.TemporaryDirectory(prefix='czt-binding-') as temp:
    source = Path(temp)/'main.go'
    source.write_text(sys.argv[2])
    env = dict(os.environ, GOTOOLCHAIN='local', GOPROXY='off', GOWORK='off', CGO_ENABLED='1')
    # Compile first: a cold Go cache must not consume the replay's time budget.
    binary = Path(temp)/('replay.exe' if os.name == 'nt' else 'replay')
    build = subprocess.run(['go','build','-o',str(binary),str(source)],
                           cwd=root/'go',env=env,text=True,capture_output=True,check=False)
    assert build.returncode == 0, (build.stdout,build.stderr)
    run = subprocess.run([str(binary)],cwd=root/'go',env=env,
                         input='\n'.join('\t'.join(r) for r in rows)+'\n',text=True,capture_output=True,check=False,timeout=45)
    assert run.returncode == 0, (run.stdout,run.stderr)
    output = run.stdout.splitlines()
    assert output[-1] == 'Go error variants passed', output[-1:]
    assert len(output) == 2*len(rows)+1, len(output)
    for i,row in enumerate(rows):
        check(json.loads(output[2*i],parse_int=float),row,'Go pure',False)
        check(json.loads(output[2*i+1],parse_int=float),row,'Go cgo',True)
# The Go bound is an empirical regression budget, not a bit equality claim.
# A displaced component must fail the same checker used for every pure Go row.
for bits in (32, 64):
    row = next(r for r in rows if r[0] == 'czt' and int(r[1]) == bits)
    displaced = numbers(row[3])
    displaced[0] += 4 * float(row[5])
    try:
        check(displaced, row, 'Go bound negative control', False)
    except AssertionError:
        pass
    else:
        raise AssertionError('Go bound accepted a displaced component')

# Shared errors: invalid start, empty signal, and a spiral outside the range.
expected = ['InvalidInput', 'Length', 'Overflow']
for bits in (32, 64):
    calls = [lambda: py.czt([1, 2], float('nan'), 0, 2, precision=bits),
             lambda: py.czt([], 0, 0, 2, precision=bits),
             lambda: py.czt_spiral([1]*200, 1, 1000, 2, precision=bits)]
    kinds = []
    for call in calls:
        try:
            call()
        except py.CztError as error:
            assert error.name and error.reason
            kinds.append(error.kind)
        else:
            raise AssertionError('Python accepted an invalid call')
    assert kinds == expected, (bits, kinds)
    # Python owns scratch; a valid call verifies the managed-buffer route.
    assert len(py.czt([1, 2], 0, 0, 2, precision=bits)) == 2
    real = C.c_double if bits == 64 else C.c_float
    class Z(C.Structure):
        _fields_ = [('re', real), ('im', real)]
    class D(C.Structure):
        _fields_ = [('kind', C.c_int32), ('name', C.c_char*32), ('reason', C.c_char*64)]
    suffix = '_f32' if bits == 32 else ''
    x, out, scratch, detail = (Z*200)(*[Z(1,0)]*200), (Z*2)(), (Z*512)(), D()
    fn = getattr(lib, 'rm_czt_czt' + suffix)
    fn.argtypes = [C.POINTER(Z), C.c_size_t, real, real, C.POINTER(Z), C.c_size_t,
                   C.POINTER(Z), C.c_size_t, C.POINTER(D)]
    fn.restype = C.c_int32
    for n, start, length, status in [(2, float('nan'), 512, 1), (0, 0, 512, 2),
                                      (2, 0, 0, 2)]:
        assert fn(x,n,start,0,out,2,scratch,length,C.byref(detail)) == status
        assert detail.kind == status and detail.name and detail.reason
    spiral = getattr(lib, 'rm_czt_czt_spiral' + suffix)
    spiral.argtypes = [C.POINTER(Z), C.c_size_t, Z, Z, C.POINTER(Z), C.c_size_t,
                       C.POINTER(Z), C.c_size_t, C.POINTER(D)]
    spiral.restype = C.c_int32
    assert spiral(x,200,Z(1,0),Z(1000,0),out,2,scratch,512,C.byref(detail)) == 3
    assert detail.kind == 3
node = subprocess.run(['node', str(root/'tools/sverif/errors.mjs')],
                      text=True,capture_output=True,check=False,timeout=15)
assert node.returncode == 0, (node.stdout,node.stderr)
assert json.loads(node.stdout) == [[bits,*expected] for bits in (32,64)]
print(f'{len(rows)} binding rows; five-surface errors and Go bounds passed')
";

#[cfg(test)]
const GO_REPLAY: &str = r#"
package main
import (
 "bufio"
 "encoding/json"
 "errors"
 "fmt"
 "math"
 "os"
 "strconv"
 "strings"
 czt "ricemath.com/czt"
 native "ricemath.com/czt/cgo"
)
func must(err error) { if err!=nil { panic(err) } }
func demand(ok bool) { if !ok { panic("Go error variant mismatch") } }
func pure64(a []string, name string) []float64 {
    num := func(s string) float64 { v,e:=strconv.ParseFloat(s,64); must(e); return float64(v) }
    scalar := func(i int) float64 { return num(a[i]) }
    integer := func(i int) int { v,e:=strconv.Atoi(a[i]); must(e); return v }
    pair := func(s string) []czt.Complex[float64] {
        v:=strings.Split(s,","); out:=make([]czt.Complex[float64],len(v)/2)
        for i:=range out { out[i]=czt.Complex[float64]{Re:num(v[2*i]),Im:num(v[2*i+1])} }; return out
    }
    var x,sd []czt.Complex[float64]
    var real, sigma []float64
    var samples, deviations []czt.Real[float64]
    m:=1
    switch name {
    case "czt_spiral": x=pair(a[5]); m=integer(4)
    case "zoom_fft": x=pair(a[5]); m=integer(3)
    case "frft": x=pair(a[1]); m=len(x)
    case "frft_inverse": x=pair(a[0]); m=len(x)
    case "band_frequencies": m=integer(2)
    case "amplitude_phase_u":
    default:
        m=integer(2)
        if name=="dtft_band" {
            for _,v:=range strings.Split(a[3],",") { x=append(x,czt.Complex[float64]{Re:num(v)}) }
        } else { x=pair(a[3]) }
        if strings.HasSuffix(name,"_u") { sd=pair(a[4]) }
    }
    for _,v:=range x { real=append(real,v.Re); samples=append(samples,czt.Real[float64]{Value:v.Re}) }
    for _,v:=range sd { sigma=append(sigma,v.Re); deviations=append(deviations,czt.Real[float64]{Value:v.Re}) }
    out:=make([]czt.Complex[float64],m); scratch:=make([]czt.Complex[float64],256)
    variance:=make([]czt.Variance[float64],m); frequencies:=make([]float64,m)
    var err error
    switch name {
    case "czt_direct": err=czt.Direct(x,scalar(0),scalar(1),out)
    case "czt": err=czt.Czt(x,scalar(0),scalar(1),out,scratch)
    case "czt_batch": err=czt.Batch(x,len(x),scalar(0),scalar(1),out,scratch)
    case "czt_spiral": err=czt.Spiral(x,czt.Complex[float64]{Re:scalar(0),Im:scalar(1)},czt.Complex[float64]{Re:scalar(2),Im:scalar(3)},out,scratch)
    case "band_frequencies": err=czt.BandFrequencies(scalar(0),scalar(1),a[3]=="1",frequencies)
    case "zoom_fft": err=czt.ZoomFft(real,scalar(0),scalar(1),scalar(2),a[4]=="1",out,scratch)
    case "frft": err=czt.Frft(x,scalar(0),out,scratch)
    case "frft_inverse": err=czt.FrftInverse(x,out,scratch)
    case "dtft_band": err=czt.DtftBand[float64](samples,scalar(0),scalar(1),out,scratch)
    case "dtft_band_complex": err=czt.DtftBand(x,scalar(0),scalar(1),out,scratch)
    case "czt_u": err=czt.U(x,sd,scalar(0),scalar(1),out,variance,scratch)
    case "frft_u": err=czt.FrftU(x,sd,scalar(1),out,variance,scratch)
    case "dtft_band_u": err=czt.DtftBandU(x,sd,scalar(0),scalar(1),out,variance,scratch)
    case "dtft_band_real_u": err=czt.DtftBandU[float64](samples,deviations,scalar(0),scalar(1),out,variance,scratch)
    case "zoom_fft_u": err=czt.ZoomFftU(real,sigma,scalar(0),float64(float64(scalar(0))+float64(m)*float64(scalar(1))),1,false,out,variance,scratch)
    case "amplitude_phase_u":
        amp,phase,e:=czt.AmplitudePhaseU(czt.Complex[float64]{Re:scalar(0),Im:scalar(1)},czt.Variance[float64]{Re:scalar(2),Im:scalar(3),Cov:scalar(4)})
        must(e); return []float64{float64(amp),float64(phase)}
    default: panic(name)
    }
    must(err)
    result:=[]float64{}
    if name=="band_frequencies" { for _,v:=range frequencies {result=append(result,float64(v))}; return result }
    for _,z:=range out {result=append(result,float64(z.Re),float64(z.Im))}
    if len(sd)>0 { for _,v:=range variance {result=append(result,float64(v.Re),float64(v.Im),float64(v.Cov))} }
    return result
}
func native64(a []string, name string) []float64 {
    num := func(s string) float64 { v,e:=strconv.ParseFloat(s,64); must(e); return float64(v) }
    scalar := func(i int) float64 { return num(a[i]) }
    integer := func(i int) int { v,e:=strconv.Atoi(a[i]); must(e); return v }
    pair := func(s string) []czt.Complex[float64] {
        v:=strings.Split(s,","); out:=make([]czt.Complex[float64],len(v)/2)
        for i:=range out { out[i]=czt.Complex[float64]{Re:num(v[2*i]),Im:num(v[2*i+1])} }; return out
    }
    var x,sd []czt.Complex[float64]
    var real, sigma []float64
    var samples, deviations []czt.Real[float64]
    m:=1
    switch name {
    case "czt_spiral": x=pair(a[5]); m=integer(4)
    case "zoom_fft": x=pair(a[5]); m=integer(3)
    case "frft": x=pair(a[1]); m=len(x)
    case "frft_inverse": x=pair(a[0]); m=len(x)
    case "band_frequencies": m=integer(2)
    case "amplitude_phase_u":
    default:
        m=integer(2)
        if name=="dtft_band" {
            for _,v:=range strings.Split(a[3],",") { x=append(x,czt.Complex[float64]{Re:num(v)}) }
        } else { x=pair(a[3]) }
        if strings.HasSuffix(name,"_u") { sd=pair(a[4]) }
    }
    for _,v:=range x { real=append(real,v.Re); samples=append(samples,czt.Real[float64]{Value:v.Re}) }
    for _,v:=range sd { sigma=append(sigma,v.Re); deviations=append(deviations,czt.Real[float64]{Value:v.Re}) }
    out:=make([]czt.Complex[float64],m); scratch:=make([]czt.Complex[float64],256)
    variance:=make([]czt.Variance[float64],m); frequencies:=make([]float64,m)
    var err error
    switch name {
    case "czt_direct": err=native.Direct(x,scalar(0),scalar(1),out)
    case "czt": err=native.Czt(x,scalar(0),scalar(1),out,scratch)
    case "czt_batch": err=native.Batch(x,len(x),scalar(0),scalar(1),out,scratch)
    case "czt_spiral": err=native.Spiral(x,czt.Complex[float64]{Re:scalar(0),Im:scalar(1)},czt.Complex[float64]{Re:scalar(2),Im:scalar(3)},out,scratch)
    case "band_frequencies": err=native.BandFrequencies(scalar(0),scalar(1),a[3]=="1",frequencies)
    case "zoom_fft": err=native.ZoomFft(real,scalar(0),scalar(1),scalar(2),a[4]=="1",out,scratch)
    case "frft": err=native.Frft(x,scalar(0),out,scratch)
    case "frft_inverse": err=native.FrftInverse(x,out,scratch)
    case "dtft_band": err=native.DtftBandReal(samples,scalar(0),scalar(1),out,scratch)
    case "dtft_band_complex": err=native.DtftBand(x,scalar(0),scalar(1),out,scratch)
    case "czt_u": err=native.U(x,sd,scalar(0),scalar(1),out,variance,scratch)
    case "frft_u": err=native.FrftU(x,sd,scalar(1),out,variance,scratch)
    case "dtft_band_u": err=native.DtftBandU(x,sd,scalar(0),scalar(1),out,variance,scratch)
    case "dtft_band_real_u": err=native.DtftBandRealU(samples,deviations,scalar(0),scalar(1),out,variance,scratch)
    case "zoom_fft_u": err=native.ZoomFftU(real,sigma,scalar(0),float64(float64(scalar(0))+float64(m)*float64(scalar(1))),1,false,out,variance,scratch)
    case "amplitude_phase_u":
        amp,phase,e:=native.AmplitudePhaseU(czt.Complex[float64]{Re:scalar(0),Im:scalar(1)},czt.Variance[float64]{Re:scalar(2),Im:scalar(3),Cov:scalar(4)})
        must(e); return []float64{float64(amp),float64(phase)}
    default: panic(name)
    }
    must(err)
    result:=[]float64{}
    if name=="band_frequencies" { for _,v:=range frequencies {result=append(result,float64(v))}; return result }
    for _,z:=range out {result=append(result,float64(z.Re),float64(z.Im))}
    if len(sd)>0 { for _,v:=range variance {result=append(result,float64(v.Re),float64(v.Im),float64(v.Cov))} }
    return result
}
func pure32(a []string, name string) []float64 {
    num := func(s string) float32 { v,e:=strconv.ParseFloat(s,64); must(e); return float32(v) }
    scalar := func(i int) float32 { return num(a[i]) }
    integer := func(i int) int { v,e:=strconv.Atoi(a[i]); must(e); return v }
    pair := func(s string) []czt.Complex[float32] {
        v:=strings.Split(s,","); out:=make([]czt.Complex[float32],len(v)/2)
        for i:=range out { out[i]=czt.Complex[float32]{Re:num(v[2*i]),Im:num(v[2*i+1])} }; return out
    }
    var x,sd []czt.Complex[float32]
    var real, sigma []float32
    var samples, deviations []czt.Real[float32]
    m:=1
    switch name {
    case "czt_spiral": x=pair(a[5]); m=integer(4)
    case "zoom_fft": x=pair(a[5]); m=integer(3)
    case "frft": x=pair(a[1]); m=len(x)
    case "frft_inverse": x=pair(a[0]); m=len(x)
    case "band_frequencies": m=integer(2)
    case "amplitude_phase_u":
    default:
        m=integer(2)
        if name=="dtft_band" {
            for _,v:=range strings.Split(a[3],",") { x=append(x,czt.Complex[float32]{Re:num(v)}) }
        } else { x=pair(a[3]) }
        if strings.HasSuffix(name,"_u") { sd=pair(a[4]) }
    }
    for _,v:=range x { real=append(real,v.Re); samples=append(samples,czt.Real[float32]{Value:v.Re}) }
    for _,v:=range sd { sigma=append(sigma,v.Re); deviations=append(deviations,czt.Real[float32]{Value:v.Re}) }
    out:=make([]czt.Complex[float32],m); scratch:=make([]czt.Complex[float32],256)
    variance:=make([]czt.Variance[float32],m); frequencies:=make([]float32,m)
    var err error
    switch name {
    case "czt_direct": err=czt.Direct(x,scalar(0),scalar(1),out)
    case "czt": err=czt.Czt(x,scalar(0),scalar(1),out,scratch)
    case "czt_batch": err=czt.Batch(x,len(x),scalar(0),scalar(1),out,scratch)
    case "czt_spiral": err=czt.Spiral(x,czt.Complex[float32]{Re:scalar(0),Im:scalar(1)},czt.Complex[float32]{Re:scalar(2),Im:scalar(3)},out,scratch)
    case "band_frequencies": err=czt.BandFrequencies(scalar(0),scalar(1),a[3]=="1",frequencies)
    case "zoom_fft": err=czt.ZoomFft(real,scalar(0),scalar(1),scalar(2),a[4]=="1",out,scratch)
    case "frft": err=czt.Frft(x,scalar(0),out,scratch)
    case "frft_inverse": err=czt.FrftInverse(x,out,scratch)
    case "dtft_band": err=czt.DtftBand[float32](samples,scalar(0),scalar(1),out,scratch)
    case "dtft_band_complex": err=czt.DtftBand(x,scalar(0),scalar(1),out,scratch)
    case "czt_u": err=czt.U(x,sd,scalar(0),scalar(1),out,variance,scratch)
    case "frft_u": err=czt.FrftU(x,sd,scalar(1),out,variance,scratch)
    case "dtft_band_u": err=czt.DtftBandU(x,sd,scalar(0),scalar(1),out,variance,scratch)
    case "dtft_band_real_u": err=czt.DtftBandU[float32](samples,deviations,scalar(0),scalar(1),out,variance,scratch)
    case "zoom_fft_u": err=czt.ZoomFftU(real,sigma,scalar(0),float32(float64(scalar(0))+float64(m)*float64(scalar(1))),1,false,out,variance,scratch)
    case "amplitude_phase_u":
        amp,phase,e:=czt.AmplitudePhaseU(czt.Complex[float32]{Re:scalar(0),Im:scalar(1)},czt.Variance[float32]{Re:scalar(2),Im:scalar(3),Cov:scalar(4)})
        must(e); return []float64{float64(amp),float64(phase)}
    default: panic(name)
    }
    must(err)
    result:=[]float64{}
    if name=="band_frequencies" { for _,v:=range frequencies {result=append(result,float64(v))}; return result }
    for _,z:=range out {result=append(result,float64(z.Re),float64(z.Im))}
    if len(sd)>0 { for _,v:=range variance {result=append(result,float64(v.Re),float64(v.Im),float64(v.Cov))} }
    return result
}
func native32(a []string, name string) []float64 {
    num := func(s string) float32 { v,e:=strconv.ParseFloat(s,64); must(e); return float32(v) }
    scalar := func(i int) float32 { return num(a[i]) }
    integer := func(i int) int { v,e:=strconv.Atoi(a[i]); must(e); return v }
    pair := func(s string) []czt.Complex[float32] {
        v:=strings.Split(s,","); out:=make([]czt.Complex[float32],len(v)/2)
        for i:=range out { out[i]=czt.Complex[float32]{Re:num(v[2*i]),Im:num(v[2*i+1])} }; return out
    }
    var x,sd []czt.Complex[float32]
    var real, sigma []float32
    var samples, deviations []czt.Real[float32]
    m:=1
    switch name {
    case "czt_spiral": x=pair(a[5]); m=integer(4)
    case "zoom_fft": x=pair(a[5]); m=integer(3)
    case "frft": x=pair(a[1]); m=len(x)
    case "frft_inverse": x=pair(a[0]); m=len(x)
    case "band_frequencies": m=integer(2)
    case "amplitude_phase_u":
    default:
        m=integer(2)
        if name=="dtft_band" {
            for _,v:=range strings.Split(a[3],",") { x=append(x,czt.Complex[float32]{Re:num(v)}) }
        } else { x=pair(a[3]) }
        if strings.HasSuffix(name,"_u") { sd=pair(a[4]) }
    }
    for _,v:=range x { real=append(real,v.Re); samples=append(samples,czt.Real[float32]{Value:v.Re}) }
    for _,v:=range sd { sigma=append(sigma,v.Re); deviations=append(deviations,czt.Real[float32]{Value:v.Re}) }
    out:=make([]czt.Complex[float32],m); scratch:=make([]czt.Complex[float32],256)
    variance:=make([]czt.Variance[float32],m); frequencies:=make([]float32,m)
    var err error
    switch name {
    case "czt_direct": err=native.DirectF32(x,scalar(0),scalar(1),out)
    case "czt": err=native.CztF32(x,scalar(0),scalar(1),out,scratch)
    case "czt_batch": err=native.BatchF32(x,len(x),scalar(0),scalar(1),out,scratch)
    case "czt_spiral": err=native.SpiralF32(x,czt.Complex[float32]{Re:scalar(0),Im:scalar(1)},czt.Complex[float32]{Re:scalar(2),Im:scalar(3)},out,scratch)
    case "band_frequencies": err=native.BandFrequenciesF32(scalar(0),scalar(1),a[3]=="1",frequencies)
    case "zoom_fft": err=native.ZoomFftF32(real,scalar(0),scalar(1),scalar(2),a[4]=="1",out,scratch)
    case "frft": err=native.FrftF32(x,scalar(0),out,scratch)
    case "frft_inverse": err=native.FrftInverseF32(x,out,scratch)
    case "dtft_band": err=native.DtftBandRealF32(samples,scalar(0),scalar(1),out,scratch)
    case "dtft_band_complex": err=native.DtftBandF32(x,scalar(0),scalar(1),out,scratch)
    case "czt_u": err=native.UF32(x,sd,scalar(0),scalar(1),out,variance,scratch)
    case "frft_u": err=native.FrftUF32(x,sd,scalar(1),out,variance,scratch)
    case "dtft_band_u": err=native.DtftBandUF32(x,sd,scalar(0),scalar(1),out,variance,scratch)
    case "dtft_band_real_u": err=native.DtftBandRealUF32(samples,deviations,scalar(0),scalar(1),out,variance,scratch)
    case "zoom_fft_u": err=native.ZoomFftUF32(real,sigma,scalar(0),float32(float64(scalar(0))+float64(m)*float64(scalar(1))),1,false,out,variance,scratch)
    case "amplitude_phase_u":
        amp,phase,e:=native.AmplitudePhaseUF32(czt.Complex[float32]{Re:scalar(0),Im:scalar(1)},czt.Variance[float32]{Re:scalar(2),Im:scalar(3),Cov:scalar(4)})
        must(e); return []float64{float64(amp),float64(phase)}
    default: panic(name)
    }
    must(err)
    result:=[]float64{}
    if name=="band_frequencies" { for _,v:=range frequencies {result=append(result,float64(v))}; return result }
    for _,z:=range out {result=append(result,float64(z.Re),float64(z.Im))}
    if len(sd)>0 { for _,v:=range variance {result=append(result,float64(v.Re),float64(v.Im),float64(v.Cov))} }
    return result
}

func errorVariants() {
 x:=[]czt.Complex[float64]{{Re:1},{Re:2}}
 out:=make([]czt.Complex[float64],2); scratch:=make([]czt.Complex[float64],256)
 for _,f:=range []func([]czt.Complex[float64],float64,float64,[]czt.Complex[float64],[]czt.Complex[float64])error{czt.Czt[float64],native.Czt} {
  err:=f(x,math.NaN(),0,out,scratch); var invalid *czt.InvalidInputError
  demand(errors.Is(err,czt.ErrInvalidInput) && errors.As(err,&invalid) && invalid.Name=="start")
  err=f(nil,0,0,out,scratch); var empty *czt.LengthError
  demand(errors.Is(err,czt.ErrLength) && errors.As(err,&empty) && empty.Name=="x")
  err=f(x,0,0.125,out,nil); var length *czt.LengthError
  demand(errors.Is(err,czt.ErrLength) && errors.As(err,&length) && length.Name=="scratch")
 }
 for _,f:=range []func([]czt.Complex[float64],czt.Complex[float64],czt.Complex[float64],[]czt.Complex[float64],[]czt.Complex[float64])error{czt.Spiral[float64],native.Spiral} {
  input:=make([]czt.Complex[float64],200); for i:=range input {input[i].Re=1}
  err:=f(input,czt.Complex[float64]{Re:1},czt.Complex[float64]{Re:1e3},out,scratch)
  var overflow *czt.OverflowError
  demand(errors.Is(err,czt.ErrOverflow) && errors.As(err,&overflow) && overflow.Function=="czt_spiral")
 }
 // No numerical API takes a writer. Exercise its public error value explicitly.
 err:=fmt.Errorf("wrapped: %w",&czt.WriteError{}); var write *czt.WriteError
 demand(errors.Is(err,czt.ErrWrite) && errors.As(err,&write))
}
func errorVariants32() {
 x:=[]czt.Complex[float32]{{Re:1},{Re:2}}
 out:=make([]czt.Complex[float32],2); scratch:=make([]czt.Complex[float32],256)
 for _,f:=range []func([]czt.Complex[float32],float32,float32,[]czt.Complex[float32],[]czt.Complex[float32])error{czt.Czt[float32],native.CztF32} {
  err:=f(x,float32(math.NaN()),0,out,scratch); var invalid *czt.InvalidInputError
  demand(errors.Is(err,czt.ErrInvalidInput) && errors.As(err,&invalid) && invalid.Name=="start")
  err=f(nil,0,0,out,scratch); var empty *czt.LengthError
  demand(errors.Is(err,czt.ErrLength) && errors.As(err,&empty) && empty.Name=="x")
  err=f(x,0,0.125,out,nil); var length *czt.LengthError
  demand(errors.Is(err,czt.ErrLength) && errors.As(err,&length) && length.Name=="scratch")
 }
 for _,f:=range []func([]czt.Complex[float32],czt.Complex[float32],czt.Complex[float32],[]czt.Complex[float32],[]czt.Complex[float32])error{czt.Spiral[float32],native.SpiralF32} {
  input:=make([]czt.Complex[float32],200); for i:=range input {input[i].Re=1}
  err:=f(input,czt.Complex[float32]{Re:1},czt.Complex[float32]{Re:1e3},out,scratch)
  var overflow *czt.OverflowError
  demand(errors.Is(err,czt.ErrOverflow) && errors.As(err,&overflow) && overflow.Function=="czt_spiral")
 }
 // No numerical API takes a writer. Exercise its public error value explicitly.
 err:=fmt.Errorf("wrapped: %w",&czt.WriteError{}); var write *czt.WriteError
 demand(errors.Is(err,czt.ErrWrite) && errors.As(err,&write))
}
func main() {
 scan:=bufio.NewScanner(os.Stdin); scan.Buffer(make([]byte,4096),1024*1024)
 encoder:=json.NewEncoder(os.Stdout)
 for scan.Scan() {
  row:=strings.Split(scan.Text(),"\t"); a:=strings.Split(row[2],";")
  if row[0]=="czt" {
   n:=len(strings.Split(a[3],","))/2; m,e:=strconv.Atoi(a[2]); must(e)
   want,e:=strconv.Atoi(row[6]); must(e)
   size,ok:=czt.ScratchLen(n,m); demand(ok && size==want)
   size,ok=native.ScratchLen(n,m); demand(ok && size==want)
  }
  if row[1]=="64" {must(encoder.Encode(pure64(a,row[0])));must(encoder.Encode(native64(a,row[0])))} else {must(encoder.Encode(pure32(a,row[0])));must(encoder.Encode(native32(a,row[0])))}
 }
 must(scan.Err()); errorVariants();errorVariants32();fmt.Println("Go error variants passed")
}
"#;

#[test]
fn rechecked_overflow_findings_require_the_overflow_variant() {
    // The original regressions also permit a finite success; verify the error itself.
    let x32 = vec![Complex::new(1.0e36_f32, 0.0); 1000];
    let (mut out32, mut scratch32) = (zeros::<f32>(4), zeros::<f32>(4096));
    assert!(matches!(
        czt(&x32, 0.0, 0.0, &mut out32, &mut scratch32),
        Err(Error::Overflow { .. })
    ));
    let x64 = vec![Complex::new(f64::MAX, 0.0); 2];
    let (mut out64, mut scratch64) = (zeros::<f64>(2), zeros::<f64>(64));
    assert!(matches!(
        czt(&x64, 0.0, 0.0, &mut out64, &mut scratch64),
        Err(Error::Overflow { .. })
    ));
    assert!(matches!(
        czt_direct(&x64, 0.0, 0.0, &mut out64),
        Err(Error::Overflow { .. })
    ));
}
