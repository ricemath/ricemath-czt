//! Uncertainty replay inputs. Results come only from the Rust library.
use super::{Bits, Complex, Write, io, list, pair, variant};
use ricemath_czt::{Variance, amplitude_phase_u, czt_u, dtft_band_u, frft_u, zoom_fft_u};

struct Case<T> {
    x: Vec<Complex<T>>,
    sd: Vec<Complex<T>>,
    p: [T; 3],
    include: bool,
    m: usize,
    vlen: usize,
    capacity: usize,
}

fn variances<T: Bits>(values: &[Variance<T>]) -> String {
    values
        .iter()
        .map(|v| format!("{},{},{}", v.re.bits(), v.im.bits(), v.cov.bits()))
        .collect::<Vec<_>>()
        .join(",")
}

fn transform<T: Bits>(w: &mut impl Write, name: &str, c: &Case<T>) -> io::Result<()> {
    let mut out = vec![Complex::ZERO; c.m];
    let mut variance = vec![
        Variance {
            re: T::ZERO,
            im: T::ZERO,
            cov: T::ZERO
        };
        c.vlen
    ];
    let mut scratch = vec![Complex::ZERO; c.capacity];
    let real = |v: &[Complex<T>]| v.iter().map(|v| v.re).collect::<Vec<_>>();
    let xr = real(&c.x);
    let sr = real(&c.sd);
    let [a, b, r] = c.p;
    let result = match name {
        "czt_u" => czt_u(&c.x, &c.sd, a, b, &mut out, &mut variance, &mut scratch),
        "frft_u" => frft_u(&c.x, &c.sd, b, &mut out, &mut variance, &mut scratch),
        "dtft_band_u" => dtft_band_u(&c.x, &c.sd, a, b, &mut out, &mut variance, &mut scratch),
        "dtft_band_u_real" => dtft_band_u(&xr, &sr, a, b, &mut out, &mut variance, &mut scratch),
        _ => zoom_fft_u(
            &xr,
            &sr,
            a,
            b,
            r,
            c.include,
            (&mut out, &mut variance),
            &mut scratch,
        ),
    }
    .map_or_else(variant, |()| {
        format!("{};{}", list(&out), variances(&variance))
    });
    let reals = |v: &[T]| v.iter().map(|v| v.bits()).collect::<Vec<_>>().join(",");
    let (x, sd) = if name == "zoom_fft_u" || name == "dtft_band_u_real" {
        (reals(&xr), reals(&sr))
    } else {
        (list(&c.x), list(&c.sd))
    };
    write!(w, "{name}{}\t{x}\t{sd}\t", T::SUFFIX)?;
    if name == "frft_u" {
        write!(w, "{}\t", b.bits())?;
    } else {
        write!(w, "{}\t{}\t", a.bits(), b.bits())?;
    }
    if name == "zoom_fft_u" {
        write!(w, "{}\t{}\t", r.bits(), u8::from(c.include))?;
    }
    writeln!(w, "{}\t{}\t{}\t{result}", c.m, c.vlen, c.capacity)
}

fn amplitude<T: Bits>(
    w: &mut impl Write,
    value: Complex<T>,
    variance: Variance<T>,
) -> io::Result<()> {
    let result = amplitude_phase_u(value, variance)
        .map_or_else(variant, |(a, p)| format!("{},{}", a.bits(), p.bits()));
    writeln!(
        w,
        "amplitude_phase_u{}\t{}\t{}\t{result}",
        T::SUFFIX,
        pair(value),
        variances(&[variance])
    )
}

fn standard<T: Bits>(n: usize, m: usize) -> Case<T> {
    Case {
        x: vec![Complex::new(T::from_f64(1.0), T::ZERO); n],
        sd: vec![Complex::new(T::from_f64(0.25), T::from_f64(0.125))],
        p: [T::ZERO, T::from_f64(0.1), T::from_f64(2.0)],
        include: false,
        m,
        vlen: m,
        capacity: 64,
    }
}

fn transform_cases_0<T: Bits>(w: &mut impl Write, name: &str) -> io::Result<()> {
    let t = T::from_f64;
    for (n, m, repeat) in [(3, 4, false), (6, 5, true), (1, 1, false), (3, 0, false)] {
        let mut c = standard::<T>(n, m);
        if repeat {
            c.sd = vec![Complex::new(t(0.25), t(0.125)); n];
        }
        c.p = [t(0.125), t(0.25), t(2.0)];
        c.capacity = 256;
        transform(w, name, &c)?;
    }
    for sigma in [
        Complex::ZERO,
        Complex::new(t(-0.0), t(-0.0)),
        Complex::new(t(0.25), t(0.25)),
    ] {
        let c = Case {
            sd: vec![sigma],
            ..standard::<T>(3, 4)
        };
        transform(w, name, &c)?;
    }
    Ok(())
}

fn transform_cases_1<T: Bits>(w: &mut impl Write, name: &str) -> io::Result<()> {
    let t = T::from_f64;
    for sd in [
        vec![],
        vec![Complex::ZERO; 2],
        vec![Complex::new(t(-1.0), t(0.0))],
        vec![Complex::new(T::NAN, t(0.0))],
        vec![Complex::new(t(f64::INFINITY), t(0.0))],
        vec![Complex::new(t(0.0), t(-1.0))],
        vec![Complex::new(t(0.0), T::NAN)],
        vec![Complex::new(t(0.0), t(f64::INFINITY))],
    ] {
        transform(
            w,
            name,
            &Case {
                sd,
                ..standard::<T>(3, 4)
            },
        )?;
    }
    for (n, m, vlen, capacity) in [
        (3, 4, 3, 64),
        (3, 4, 4, 0),
        (3, 4, 4, 22),
        (0, 4, 4, 0),
        (0, 0, 0, 0),
        (1, 1, 1, 4),
        (3, 0, 1, 0),
        (3, 0, 0, 0),
    ] {
        transform(
            w,
            name,
            &Case {
                vlen,
                capacity,
                ..standard::<T>(n, m)
            },
        )?;
    }
    Ok(())
}

fn transform_cases_2<T: Bits>(w: &mut impl Write, name: &str) -> io::Result<()> {
    let t = T::from_f64;
    for bad in [
        T::NAN,
        t(f64::INFINITY),
        t(f64::NEG_INFINITY),
        t(-1.5),
        t(1.5),
    ] {
        for p in [[bad, t(0.1), t(2.0)], [t(0.0), bad, t(2.0)]] {
            transform(
                w,
                name,
                &Case {
                    p,
                    ..standard::<T>(3, 4)
                },
            )?;
        }
    }
    for bad in [T::NAN, t(f64::INFINITY)] {
        transform(
            w,
            name,
            &Case {
                x: vec![Complex::new(bad, t(0.0))],
                ..standard::<T>(1, 4)
            },
        )?;
    }
    for p in [
        [t(0.0), t(1.0), t(0.0)],
        [t(1.0), t(1.0), t(2.0)],
        [t(0.0), t(3.0), t(2.0)],
        [t(-1.0), t(-1.0), t(2.0)],
    ] {
        transform(
            w,
            name,
            &Case {
                p,
                include: true,
                ..standard::<T>(3, 4)
            },
        )?;
    }
    Ok(())
}

fn transform_cases_3<T: Bits>(w: &mut impl Write, name: &str) -> io::Result<()> {
    let sd = standard::<T>(1, 1).sd;
    let one = Complex::new(T::from_f64(1.0), T::ZERO);
    for (x, sd) in [
        (vec![Complex::new(T::MAX, T::MAX); 3], sd),
        (vec![one; 3], vec![Complex::new(T::MAX, T::MAX)]),
    ] {
        transform(
            w,
            name,
            &Case {
                x,
                sd,
                ..standard::<T>(3, 4)
            },
        )?;
    }
    Ok(())
}

fn amplitude_cases<T: Bits>(w: &mut impl Write) -> io::Result<()> {
    let t = T::from_f64;
    let z = Complex::ZERO;
    for v in [1.0, 12.5, 30.0, 1e-12, 0.0] {
        amplitude(
            w,
            Complex::new(t(3.0), t(4.0)),
            Variance {
                re: t(v),
                im: t(v),
                cov: t(0.0),
            },
        )?;
    }
    for value in [
        Complex::new(t(4.0), t(0.0)),
        Complex::new(t(10.0), t(0.0)),
        z,
        Complex::new(T::NAN, t(0.0)),
        Complex::new(t(0.0), t(f64::INFINITY)),
        Complex::new(T::MAX, T::MAX),
        Complex::new(T::TINY, t(0.0)),
    ] {
        amplitude(
            w,
            value,
            Variance {
                re: t(0.01),
                im: t(0.04),
                cov: t(0.0),
            },
        )?;
    }
    for (re, im, cov) in [
        (-1.0, 0.0, 0.0),
        (0.0, -1.0, 0.0),
        (0.0, 0.0, 1.0),
        (1.0, 1.0, 1.0),
        (1.0, 1.0, -1.0),
        (1.0, 1.0, 1.5),
        (f64::NAN, 1.0, 0.0),
        (1.0, f64::NAN, 0.0),
        (1.0, 1.0, f64::NAN),
        (f64::INFINITY, 1.0, 0.0),
        (1.0, f64::INFINITY, 0.0),
        (1.0, 1.0, f64::INFINITY),
    ] {
        amplitude(
            w,
            Complex::new(t(3.0), t(4.0)),
            Variance {
                re: t(re),
                im: t(im),
                cov: t(cov),
            },
        )?;
    }
    Ok(())
}

fn precision<T: Bits>(w: &mut impl Write) -> io::Result<()> {
    for name in ["czt_u", "frft_u", "dtft_band_u", "dtft_band_u_real"] {
        transform_cases_0::<T>(w, name)?;
        transform_cases_1::<T>(w, name)?;
        transform_cases_2::<T>(w, name)?;
        transform_cases_3::<T>(w, name)?;
    }
    amplitude_cases::<T>(w)
}

pub(super) fn cases(w: &mut impl Write) -> io::Result<()> {
    let mut rows = Vec::new();
    precision::<f64>(&mut rows)?;
    precision::<f32>(&mut rows)?;
    let mut seen = std::collections::BTreeSet::new();
    for row in rows.split(|&b| b == b'\n').filter(|row| !row.is_empty()) {
        if seen.insert(row) {
            w.write_all(row)?;
            w.write_all(b"\n")?;
        }
    }
    Ok(())
}
