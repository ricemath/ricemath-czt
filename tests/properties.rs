//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

#[cfg(test)]
mod budget;

use ricemath_czt::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    #[cfg(test)]
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
#[cfg(test)]
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

#[cfg(test)]
fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

const Z: Complex<f64> = Complex::ZERO;

/// Samples from four numbers: eight values with a spread of sizes.
#[cfg(test)]
fn samples([a, b, c, d]: [f64; 4]) -> Vec<Complex<f64>> {
    (0..8)
        .map(|i| {
            let t = f64::from(i);
            Complex::new(a * (t + 1.0) - b * t * t, c - d * t)
        })
        .collect()
}

/// The sum of sample magnitudes, as in the fixture scale.
#[cfg(test)]
fn scale(x: &[Complex<f64>]) -> f64 {
    x.iter().map(|v| v.re.hypot(v.im)).sum::<f64>()
}

#[cfg(test)]
fn within(what: &str, got: Complex<f64>, want: Complex<f64>, bound: f64) {
    let error = (got.re - want.re).abs() + (got.im - want.im).abs();
    assert!(error <= bound, "{what}: {got:?}, not {want:?}");
}

#[test]
fn fast_czt_equals_the_direct_sum() {
    law(
        11,
        [
            (-5.0, 5.0),
            (-5.0, 5.0),
            (-5.0, 5.0),
            (-1.0, 1.0),
            (-0.3, 0.3),
        ],
        |[a, b, c, start, step]| {
            let x = samples([a, b, c, 0.7]);
            let (mut fast, mut direct) = ([Z; 11], [Z; 11]);
            czt(&x, start, step, &mut fast, &mut [Z; 128]).unwrap();
            czt_direct(&x, start, step, &mut direct).unwrap();
            for (f, d) in fast.iter().zip(&direct) {
                within(
                    "czt",
                    *f,
                    *d,
                    budget::limit::<f64>("czt_direct", x.len(), 11, scale(&x)),
                );
            }
        },
    );
}

#[test]
fn a_step_of_one_over_n_is_the_dft_and_frft_inverse_undoes_it() {
    law(
        13,
        [(-5.0, 5.0), (-5.0, 5.0), (-5.0, 5.0), (0.1, 3.0)],
        |p| {
            let x = samples(p);
            let (mut y, mut back) = ([Z; 8], [Z; 8]);
            frft(&x, 1.0 / 8.0, &mut y, &mut [Z; 128]).unwrap();
            frft_inverse(&y, &mut back, &mut [Z; 128]).unwrap();
            for (b, v) in back.iter().zip(&x) {
                within(
                    "round trip",
                    *b,
                    *v,
                    budget::limit::<f64>("frft", x.len(), 8, scale(&x)),
                );
            }
        },
    );
}

#[test]
fn the_transform_is_linear_and_scales() {
    law(
        17,
        [(-5.0, 5.0), (-5.0, 5.0), (0.1, 4.0), (-1.0, 1.0)],
        |[a, b, k, start]| {
            let x = samples([a, b, 1.3, 0.4]);
            let scaled: Vec<_> = x.iter().map(|v| Complex::new(v.re * k, v.im * k)).collect();
            let (mut y, mut ys) = ([Z; 6], [Z; 6]);
            czt(&x, start, 0.137, &mut y, &mut [Z; 128]).unwrap();
            czt(&scaled, start, 0.137, &mut ys, &mut [Z; 128]).unwrap();
            for (p, q) in y.iter().zip(&ys) {
                within(
                    "scale",
                    *q,
                    Complex::new(p.re * k, p.im * k),
                    budget::limit::<f64>("czt", x.len(), 6, k * scale(&x)),
                );
            }
        },
    );
}

#[test]
fn a_real_signal_has_a_conjugate_spectrum() {
    law(19, [(-5.0, 5.0), (-5.0, 5.0), (-5.0, 5.0)], |[a, b, c]| {
        let x: Vec<f64> = samples([a, b, c, 0.5]).iter().map(|v| v.re).collect();
        let (mut up, mut down) = ([Z; 5], [Z; 5]);
        dtft_band(&x, 0.05, 0.11, &mut up, &mut [Z; 128]).unwrap();
        dtft_band(&x, -0.05, -0.11, &mut down, &mut [Z; 128]).unwrap();
        let bound = budget::limit::<f64>(
            "dtft_band",
            x.len(),
            5,
            x.iter().map(|v| v.abs()).sum::<f64>(),
        );
        for (u, d) in up.iter().zip(&down) {
            within("conjugate", *d, Complex::new(u.re, -u.im), bound);
        }
    });
}

#[test]
fn band_frequencies_rise_and_end_at_the_edges() {
    law(23, [(0.0, 50.0), (0.5, 80.0)], |[low, width]| {
        let high = low + width;
        let mut f = [0.0; 7];
        band_frequencies(low, high, true, &mut f).unwrap();
        assert!(f.windows(2).all(|w| w[0] < w[1]), "order {f:?}");
        assert_eq!(f[0], low);
        assert_eq!(f[6], high);
    });
}

#[test]
fn zoom_fft_of_a_constant_is_the_constant_at_zero() {
    law(29, [(0.5, 5.0), (4.0, 20.0)], |[level, rate]| {
        let x = [level; 8];
        let mut out = [Z; 3];
        zoom_fft(&x, 0.0, rate / 16.0, rate, false, &mut out, &mut [Z; 128]).unwrap();
        close(
            "dc",
            out[0].re,
            8.0 * level,
            budget::limit::<f64>("zoom_fft", x.len(), 3, 1.0),
        );
    });
}

#[test]
fn a_unit_circle_spiral_equals_the_czt() {
    law(
        31,
        [(-5.0, 5.0), (-5.0, 5.0), (-0.9, 0.9), (-0.3, 0.3)],
        |[a, b, start, step]| {
            let x = samples([a, b, 0.9, 0.2]);
            let (mut y, mut s) = ([Z; 6], [Z; 6]);
            czt(&x, start, step, &mut y, &mut [Z; 128]).unwrap();
            let (sa, ca) = (start * core::f64::consts::TAU).sin_cos();
            let (sw, cw) = (step * core::f64::consts::TAU).sin_cos();
            czt_spiral(
                &x,
                Complex::new(ca, sa),
                Complex::new(cw, -sw),
                &mut s,
                &mut [Z; 128],
            )
            .unwrap();
            for (p, q) in y.iter().zip(&s) {
                within(
                    "spiral",
                    *q,
                    *p,
                    budget::limit::<f64>("czt", x.len(), 6, scale(&x)),
                );
            }
        },
    );
}

#[test]
fn uncertainty_is_the_square_of_the_scaled_sample_deviation() {
    law(37, [(0.01, 1.0), (-5.0, 5.0)], |[sd, value]| {
        let (mut y, mut v) = (
            [Z; 1],
            [Variance {
                re: 0.0,
                im: 0.0,
                cov: 0.0,
            }; 1],
        );
        czt_u(
            &[Complex::new(value, 0.0)],
            &[Complex::new(sd, sd)],
            0.0,
            0.1,
            &mut y,
            &mut v,
            &mut [Z; 8],
        )
        .unwrap();
        close("variance", v[0].re, sd * sd, 1e-12);
        close("variance", v[0].im, sd * sd, 1e-12);
    });
}

#[test]
fn amplitude_deviation_scales_with_the_inverse_amplitude() {
    law(41, [(1.0, 5.0), (1.0, 5.0), (0.01, 0.2)], |[re, im, sd]| {
        let var = Variance {
            re: sd * sd,
            im: sd * sd,
            cov: 0.0,
        };
        let (a, p) = amplitude_phase_u(Complex::new(re, im), var).unwrap();
        let (a2, p2) = amplitude_phase_u(Complex::new(2.0 * re, 2.0 * im), var).unwrap();
        close("amplitude", a, sd, 1e-9);
        close("phase", p2, p / 2.0, 1e-9);
        close("amplitude 2", a2, sd, 1e-9);
    });
}
