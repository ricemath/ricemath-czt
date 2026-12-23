//! temp
#![allow(trivial_numeric_casts, unused_macros)]
use ricemath_czt::*;
use std::fmt::Write;

macro_rules! mkbits {
    ($t:ty, $bits:expr, $out:expr) => {{
        type T = $t;
        let hex = |v: &[T]| -> String {
            let mut s = String::new();
            for x in v {
                for b in x.to_le_bytes() {
                    write!(s, "{:02x}", b).unwrap();
                }
            }
            s
        };
        let cx = |v: &[(f64, f64)]| -> Vec<Complex<T>> {
            v.iter().map(|p| Complex::new(p.0 as T, p.1 as T)).collect()
        };
        let flat = |v: &[Complex<T>]| -> Vec<T> { v.iter().flat_map(|c| [c.re, c.im]).collect() };
        let flatv = |v: &[Variance<T>]| -> Vec<T> {
            v.iter().flat_map(|c| [c.re, c.im, c.cov]).collect()
        };
        let cin: [Vec<(f64, f64)>; 2] = [
            vec![(1.0, 0.0), (2.0, -1.0), (0.5, 0.25), (-1.0, 2.0)],
            vec![(0.0, 1.0), (1.0, 1.0), (3.0, 0.0)],
        ];
        let rin: [Vec<f64>; 2] = [vec![1.0, 2.0, -0.5, 0.25], vec![0.5, -1.0, 2.0]];
        let z = Complex::<T>::ZERO;
        let zv = Variance::<T> {
            re: 0.0,
            im: 0.0,
            cov: 0.0,
        };
        for i in 0..2 {
            let x = cx(&cin[i]);
            let xr: Vec<T> = rin[i].iter().map(|v| *v as T).collect();
            let sd = [Complex::new(0.1 as T, 0.2 as T)];
            let sdr = [0.1 as T];
            let mut o = [z; 4];
            let mut v = [zv; 4];
            let mut sc = vec![z; 200];
            let mut p = |name: &str, h: String| {
                $out.push_str(&format!("    '{}:{}:{}' => '{}',\n", name, $bits, i, h));
            };
            czt_direct(&x, 0.1 as T, 0.2 as T, &mut o).unwrap();
            p("czt_direct", hex(&flat(&o)));
            czt(&x, 0.1 as T, 0.2 as T, &mut o, &mut sc).unwrap();
            p("czt", hex(&flat(&o)));
            let mut xb = x.clone();
            xb.extend(x.clone());
            let mut o8 = [z; 8];
            czt_batch(&xb, x.len(), 0.0 as T, 0.25 as T, &mut o8, &mut sc).unwrap();
            p("czt_batch", hex(&flat(&o8)));
            frft(&x, 0.2 as T, &mut o, &mut sc).unwrap();
            p("frft", hex(&flat(&o)));
            let mut oi = vec![z; x.len()];
            frft_inverse(&x, &mut oi, &mut sc).unwrap();
            p("frft_inverse", hex(&flat(&oi)));
            dtft_band(&x, 0.1 as T, 0.2 as T, &mut o, &mut sc).unwrap();
            p("dtft_band", hex(&flat(&o)));
            let mut o3 = [z; 3];
            czt_spiral(
                &x,
                Complex::new(0.5 as T, 0.5 as T),
                Complex::new(0.9 as T, 0.1 as T),
                &mut o3,
                &mut sc,
            )
            .unwrap();
            p("czt_spiral", hex(&flat(&o3)));
            let mut f5 = [0.0 as T; 5];
            band_frequencies(0.0 as T, 0.5 as T, false, &mut f5).unwrap();
            p("band_frequencies", hex(&f5));
            zoom_fft(&xr, 0.1 as T, 0.4 as T, 1.0 as T, false, &mut o, &mut sc).unwrap();
            p("zoom_fft", hex(&flat(&o)));
            czt_u(&x, &sd, 0.1 as T, 0.2 as T, &mut o, &mut v, &mut sc).unwrap();
            p("czt_u", hex(&flat(&o)) + &hex(&flatv(&v)));
            frft_u(&x, &sd, 0.2 as T, &mut o, &mut v, &mut sc).unwrap();
            p("frft_u", hex(&flat(&o)) + &hex(&flatv(&v)));
            dtft_band_u(&x, &sd, 0.1 as T, 0.2 as T, &mut o, &mut v, &mut sc).unwrap();
            p("dtft_band_u", hex(&flat(&o)) + &hex(&flatv(&v)));
            zoom_fft_u(
                &xr,
                &sdr,
                0.1 as T,
                0.4 as T,
                1.0 as T,
                false,
                (&mut o, &mut v),
                &mut sc,
            )
            .unwrap();
            p("zoom_fft_u", hex(&flat(&o)) + &hex(&flatv(&v)));
            let (a, ph) = amplitude_phase_u(
                Complex::new(3.0 as T, 4.0 as T),
                Variance {
                    re: 0.01 as T,
                    im: 0.02 as T,
                    cov: 0.001 as T,
                },
            )
            .unwrap();
            p("amplitude_phase_u", hex(&[a, ph]));
        }
    }};
}

#[test]
fn mkbits_test() {
    let mut s = String::new();
    mkbits!(f64, 64, s);
    mkbits!(f32, 32, s);
    std::fs::write("target/perl_bits.txt", s).unwrap();
}
