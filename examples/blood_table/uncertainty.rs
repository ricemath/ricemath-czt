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

fn transform_cases_0<T: Bits>(w: &mut impl Write, name: &str) -> io::Result<()> {
    let t = T::from_f64;
    let z = Complex::ZERO;
    let one = Complex::new(t(1.0), t(0.0));
    let sd = Complex::new(t(0.25), t(0.125));
    // Normal, broadcast, repeated, signed zero, singleton and empty output.
    for (n, m, repeat, include) in [
        (3, 4, false, false),
        (6, 5, true, true),
        (1, 1, false, true),
        (3, 0, false, false),
    ] {
        let c = Case {
            x: vec![one; n],
            sd: vec![sd; if repeat { n } else { 1 }],
            p: [t(0.125), t(0.25), t(2.0)],
            include,
            m,
            vlen: m,
            capacity: 256,
        };
        transform(w, name, &c)?;
    }
    for sigma in [
        z,
        Complex::new(t(-0.0), t(-0.0)),
        Complex::new(t(0.25), t(0.25)),
    ] {
        transform(
            w,
            name,
            &Case {
                x: vec![one; 3],
                sd: vec![sigma],
                p: [t(0.0), t(0.1), t(2.0)],
                include: false,
                m: 4,
                vlen: 4,
                capacity: 64,
            },
        )?;
    }
    Ok(())
}

fn transform_cases_1<T: Bits>(w: &mut impl Write, name: &str) -> io::Result<()> {
    let t = T::from_f64;
    let z = Complex::ZERO;
    let one = Complex::new(t(1.0), t(0.0));
    let sd = Complex::new(t(0.25), t(0.125));
    // Each uncertainty error and competing errors in the documented order.
    for bad in [
        vec![],
        vec![z; 2],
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
                x: vec![one; 3],
                sd: bad,
                p: [t(0.0), t(0.1), t(2.0)],
                include: false,
                m: 4,
                vlen: 4,
                capacity: 64,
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
                x: vec![one; n],
                sd: vec![sd],
                p: [t(0.0), t(0.1), t(2.0)],
                include: false,
                m,
                vlen,
                capacity,
            },
        )?;
    }
    Ok(())
}

fn transform_cases_2<T: Bits>(w: &mut impl Write, name: &str) -> io::Result<()> {
    let t = T::from_f64;
    let one = Complex::new(t(1.0), t(0.0));
    let sd = Complex::new(t(0.25), t(0.125));
    for bad in [
        T::NAN,
        t(f64::INFINITY),
        t(f64::NEG_INFINITY),
        t(-1.5),
        t(1.5),
    ] {
        for slot in 0..2 {
            let mut p = [t(0.0), t(0.1), t(2.0)];
            if let Some(value) = p.get_mut(slot) {
                *value = bad;
            }
            transform(
                w,
                name,
                &Case {
                    x: vec![one; 3],
                    sd: vec![sd],
                    p,
                    include: false,
                    m: 4,
                    vlen: 4,
                    capacity: 64,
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
                sd: vec![sd],
                p: [t(0.0), t(0.1), t(2.0)],
                include: false,
                m: 4,
                vlen: 4,
                capacity: 64,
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
                x: vec![one; 3],
                sd: vec![sd],
                p,
                include: true,
                m: 4,
                vlen: 4,
                capacity: 64,
            },
        )?;
    }
    Ok(())
}

fn transform_cases_3<T: Bits>(w: &mut impl Write, name: &str) -> io::Result<()> {
    let t = T::from_f64;
    let one = Complex::new(t(1.0), t(0.0));
    let sd = Complex::new(t(0.25), t(0.125));
    // Finite input overflow in the value transform or squared uncertainties.
    for (x, sigma) in [
        (vec![Complex::new(T::MAX, T::MAX); 3], sd),
        (vec![one; 3], Complex::new(T::MAX, T::MAX)),
    ] {
        transform(
            w,
            name,
            &Case {
                x,
                sd: vec![sigma],
                p: [t(0.0), t(0.1), t(2.0)],
                include: false,
                m: 4,
                vlen: 4,
                capacity: 64,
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
