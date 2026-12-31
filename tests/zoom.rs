//! Band transforms against fixtures, direct sums and sine peaks.

#[cfg(test)]
mod budget;
#[cfg(test)]
mod common;

use ricemath_czt::{
    Complex, Error, Float, band_frequencies, czt_direct, czt_scratch_len, zoom_fft,
};

#[cfg(test)]
fn run<T: Float>(x: &[T], low: T, high: T, rate: T, last: bool, m: usize) -> Vec<Complex<T>> {
    let mut out = vec![Complex::ZERO; m];
    let mut scratch = vec![Complex::ZERO; x.len() + czt_scratch_len(x.len(), m).unwrap()];
    zoom_fft(x, low, high, rate, last, &mut out, &mut scratch).unwrap();
    out
}

#[cfg(test)]
fn replay<T: Float>() {
    for r in common::rows("zoom_fft") {
        assert_eq!(r.error, "");
        let number = |i: usize| T::from_f64(r.args[i].parse().unwrap());
        let parts: Vec<f64> = common::list(r.args[5]);
        let x: Vec<T> = parts.chunks(2).map(|p| T::from_f64(p[0])).collect();
        let out = run(
            &x,
            number(0),
            number(1),
            number(2),
            r.args[4] == "1",
            r.args[3].parse().unwrap(),
        );
        let scale: f64 = r.scale.parse().unwrap();
        let limit =
            32.0 * f64::from(u32::try_from(x.len() + 1).unwrap()) * T::EPSILON.to_f64() * scale;
        let expected: Vec<f64> = common::list(r.value);
        assert_eq!(expected.len(), 2 * out.len());
        for (got, want) in out
            .iter()
            .flat_map(|v| [v.re.to_f64(), v.im.to_f64()])
            .zip(expected)
        {
            assert!((got - want).abs() <= limit, "{got} {want} {limit}");
        }
    }
    for r in common::rows("band_frequencies") {
        assert_eq!(r.error, "");
        let low: f64 = r.args[0].parse().unwrap();
        let high: f64 = r.args[1].parse().unwrap();
        let mut out = vec![T::ZERO; r.args[2].parse().unwrap()];
        band_frequencies(
            T::from_f64(low),
            T::from_f64(high),
            r.args[3] == "1",
            &mut out,
        )
        .unwrap();
        let expected: Vec<f64> = common::list(r.value);
        assert_eq!(out.len(), expected.len());
        for (got, want) in out.iter().zip(expected) {
            assert!((got.to_f64() - want).abs() <= 4.0 * T::EPSILON.to_f64() * high);
        }
    }
}

#[test]
fn zoom_and_frequencies_replay_every_fixture() {
    replay::<f64>();
    replay::<f32>();
}

#[cfg(test)]
fn peaks<T: Float>() {
    for n in [63_u32, 127, 257] {
        let rate = f64::from(n);
        let frequency = 12.5;
        let x: Vec<T> = (0..n)
            .map(|i| {
                T::from_f64(libm::sin(
                    core::f64::consts::TAU * frequency * f64::from(i) / rate,
                ))
            })
            .collect();
        for last in [false, true] {
            let m = if last { 41 } else { 40 };
            let out = run(
                &x,
                T::from_f64(12.0),
                T::from_f64(13.0),
                T::from_f64(rate),
                last,
                m,
            );
            let peak = out
                .iter()
                .enumerate()
                .max_by(|(_, a), (_, b)| {
                    let power = |v: &Complex<T>| v.re.to_f64().powi(2) + v.im.to_f64().powi(2);
                    power(a).total_cmp(&power(b))
                })
                .unwrap()
                .0;
            assert_eq!(peak, 20, "n={n}, last={last}");
        }
    }
}

#[test]
fn sine_between_fft_bins_peaks_at_the_band_frequency() {
    peaks::<f64>();
    peaks::<f32>();
}

#[test]
fn other_sizes_agree_with_direct_sums_and_frequency_grid() {
    for n in [1_u32, 7, 23, 67] {
        let x: Vec<f64> = (0..n).map(|i| libm::cos(f64::from(i))).collect();
        let complex: Vec<_> = x.iter().map(|&v| Complex::new(v, 0.0)).collect();
        for m in [1, 2, 3, 19, 37] {
            for last in [false, true] {
                let got = run(&x, 0.7, 6.0, 8.0, last, m);
                let mut frequencies = vec![0.0; m];
                band_frequencies(0.7, 6.0, last, &mut frequencies).unwrap();
                for (&frequency, value) in frequencies.iter().zip(&got) {
                    let mut direct = [Complex::ZERO];
                    czt_direct(&complex, frequency / 8.0, 0.0, &mut direct).unwrap();
                    let scale = x.iter().map(|v| v.abs()).sum();
                    let limit = budget::limit::<f64>("zoom_fft", x.len(), m, scale).min(1e-11);
                    assert!((value.re - direct[0].re).abs() < limit);
                    assert!((value.im - direct[0].im).abs() < limit);
                }
                assert_eq!(frequencies[0], 0.7);
                if last && m > 1 {
                    assert_eq!(frequencies[m - 1], 6.0);
                }
                if !last {
                    assert!(frequencies[m - 1] < 6.0);
                }
            }
        }
    }
}

#[cfg(test)]
fn named(error: Error, name: &str) {
    match error {
        Error::InvalidInput { name: got, .. } | Error::Length { name: got, .. } => {
            assert_eq!(got, name);
        }
        other => panic!("unexpected error: {other}"),
    }
}

#[test]
fn invalid_arguments_name_the_rule_and_keep_output() {
    let sentinel = Complex::new(7.0, -2.0);
    let mut out = [sentinel; 3];
    let mut scratch = [Complex::ZERO; 17];
    for (low, high, rate, name) in [
        (-1.0, 2.0, 4.0, "low"),
        (f64::NAN, 2.0, 4.0, "low"),
        (1.0, 1.0, 4.0, "high"),
        (2.0, 1.0, 4.0, "high"),
        (1.0, f64::INFINITY, 4.0, "high"),
        (1.0, f64::NAN, 4.0, "high"),
        (1.0, 2.0, 0.0, "rate"),
        (1.0, 2.0, -1.0, "rate"),
        (1.0, 2.0, f64::NAN, "rate"),
        (1.0, 2.0, f64::INFINITY, "rate"),
        (1.0, 2.0, 1.0, "high"),
    ] {
        named(
            zoom_fft(&[1.0], low, high, rate, true, &mut out, &mut scratch).unwrap_err(),
            name,
        );
        assert_eq!(out, [sentinel; 3]);
    }
    for x in [&[][..], &[f64::NAN][..], &[f64::INFINITY][..]] {
        named(
            zoom_fft(x, 0.0, 1.0, 1.0, false, &mut out, &mut scratch).unwrap_err(),
            "x",
        );
        assert_eq!(out, [sentinel; 3]);
    }
    for len in 0..9 {
        named(
            zoom_fft(&[1.0], 0.0, 1.0, 1.0, true, &mut out, &mut scratch[..len]).unwrap_err(),
            "scratch",
        );
        assert_eq!(out, [sentinel; 3]);
    }
    zoom_fft(&[1.0], 0.0, 1.0, 1.0, true, &mut out, &mut scratch[..9]).unwrap();
    zoom_fft(&[1.0], 0.0, 1.0, 1.0, true, &mut [], &mut []).unwrap();
    for (low, high, name) in [
        (-1.0, 2.0, "low"),
        (f64::INFINITY, 2.0, "low"),
        (0.0, f64::NAN, "high"),
        (0.0, 0.0, "high"),
    ] {
        let mut frequencies = [7.0; 3];
        named(
            band_frequencies(low, high, true, &mut frequencies).unwrap_err(),
            name,
        );
        assert_eq!(frequencies, [7.0; 3]);
    }
    band_frequencies(0.0, 1.0, true, &mut []).unwrap();
}
