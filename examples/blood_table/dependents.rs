//! Replay inputs for the earlier zoom and band modules once fast is available.
use super::{Bits, Complex, DIRECT_INPUTS, Float, Write, io, list, variant};
use ricemath_czt::{band_frequencies, dtft_band, frft, frft_inverse, zoom_fft};

fn zoom<T: Bits>(
    w: &mut impl Write,
    parts: &[f64],
    band: (f64, f64, f64),
    include: bool,
    m: usize,
    capacity: usize,
) -> io::Result<()> {
    let (low, high, rate) = band;
    let x: Vec<T> = parts.iter().map(|&v| T::from_f64(v)).collect();
    let (low, high, rate) = (T::from_f64(low), T::from_f64(high), T::from_f64(rate));
    let mut out = vec![Complex::ZERO; m];
    let result = zoom_fft(
        &x,
        low,
        high,
        rate,
        include,
        &mut out,
        &mut vec![Complex::ZERO; capacity],
    )
    .map_or_else(variant, |()| list(&out));
    let input = x.iter().map(|&v| v.bits()).collect::<Vec<_>>().join(",");
    writeln!(
        w,
        "zoom_fft{}\t{input}\t{}\t{}\t{}\t{}\t{m}\t{capacity}\t{result}",
        T::SUFFIX,
        low.bits(),
        high.bits(),
        rate.bits(),
        u8::from(include)
    )
}

fn frequencies<T: Bits>(
    w: &mut impl Write,
    low: f64,
    high: f64,
    include: bool,
    m: usize,
) -> io::Result<()> {
    let (low, high) = (T::from_f64(low), T::from_f64(high));
    let mut out = vec![T::ZERO; m];
    let result = band_frequencies(low, high, include, &mut out).map_or_else(variant, |()| {
        out.iter().map(|&v| v.bits()).collect::<Vec<_>>().join(",")
    });
    writeln!(
        w,
        "band_frequencies{}\t{}\t{}\t{}\t{m}\t{result}",
        T::SUFFIX,
        low.bits(),
        high.bits(),
        u8::from(include)
    )
}

fn band<T: Bits>(
    w: &mut impl Write,
    name: &str,
    x: &[Complex<T>],
    start: T,
    step: T,
    m: usize,
    capacity: usize,
) -> io::Result<()> {
    let mut out = vec![Complex::ZERO; m];
    let mut scratch = vec![Complex::ZERO; capacity];
    let result = match name {
        "frft" => frft(x, step, &mut out, &mut scratch),
        "frft_inverse" => frft_inverse(x, &mut out, &mut scratch),
        "dtft_band" => dtft_band(x, start, step, &mut out, &mut scratch),
        _ => dtft_band(
            &x.iter().map(|v| v.re).collect::<Vec<_>>(),
            start,
            step,
            &mut out,
            &mut scratch,
        ),
    }
    .map_or_else(variant, |()| list(&out));
    let input = if name == "dtft_band_real" {
        x.iter().map(|v| v.re.bits()).collect::<Vec<_>>().join(",")
    } else {
        list(x)
    };
    write!(w, "{name}{}\t{input}\t", T::SUFFIX)?;
    if name == "frft" {
        write!(w, "{}\t", step.bits())?;
    }
    if name.starts_with("dtft_band") {
        write!(w, "{}\t{}\t", start.bits(), step.bits())?;
    }
    writeln!(w, "{m}\t{capacity}\t{result}")
}

fn precision<T: Bits>(w: &mut impl Write) -> io::Result<()> {
    for (low, high, _rate, include, m) in [
        (1.0, 3.0, 16.0, true, 9),
        (0.0, 8.0, 16.0, false, 16),
        (2.5, 2.75, 32.0, true, 5),
    ] {
        frequencies::<T>(w, low, high, include, m)?;
    }
    // The fixture families use the same sample sets; select one per four CZT grids.
    for input in DIRECT_INPUTS.chunks_exact(4) {
        let Some(&(parts, ..)) = input.first() else {
            continue;
        };
        let real: Vec<_> = parts
            .chunks_exact(2)
            .filter_map(|p| p.first().copied())
            .collect();
        for (low, high, rate, include, m) in [
            (1.0, 3.0, 16.0, true, 9),
            (0.0, 8.0, 16.0, false, 16),
            (2.5, 2.75, 32.0, true, 5),
        ] {
            zoom::<T>(w, &real, (low, high, rate), include, m, 512)?;
        }
    }
    for (low, high, rate) in [
        (-1.0, 2.0, 4.0),
        (f64::NAN, 2.0, 4.0),
        (1.0, 1.0, 4.0),
        (2.0, 1.0, 4.0),
        (1.0, f64::INFINITY, 4.0),
        (1.0, f64::NAN, 4.0),
        (1.0, 2.0, 0.0),
        (1.0, 2.0, -1.0),
        (1.0, 2.0, f64::NAN),
        (1.0, 2.0, f64::INFINITY),
        (1.0, 5.0, 4.0),
    ] {
        zoom::<T>(w, &[1.0], (low, high, rate), true, 3, 32)?;
    }
    for (low, high) in [
        (-1.0, 2.0),
        (f64::NAN, 2.0),
        (1.0, 1.0),
        (2.0, 1.0),
        (1.0, f64::INFINITY),
        (1.0, f64::NAN),
    ] {
        frequencies::<T>(w, low, high, false, 3)?;
    }
    for m in [0, 1, 2, 19, 37] {
        for include in [false, true] {
            zoom::<T>(w, &[1.0, -1.0, 2.0], (0.7, 6.0, 8.0), include, m, 512)?;
        }
    }
    zoom::<T>(w, &[], (1.0, 2.0, 4.0), true, 3, 32)?;
    zoom::<T>(w, &[f64::NAN], (1.0, 2.0, 4.0), true, 3, 32)?;
    zoom::<T>(w, &[1.0], (1.0, 2.0, 4.0), true, 3, 0)?;
    for m in [0, 1, 2] {
        frequencies::<T>(w, 1.0, 3.0, true, m)?;
    }
    band_cases::<T>(w)
}

fn band_cases<T: Bits>(w: &mut impl Write) -> io::Result<()> {
    let one = Complex::new(T::ONE, T::ZERO);
    for name in ["frft", "frft_inverse", "dtft_band", "dtft_band_real"] {
        let mut shapes = std::collections::BTreeSet::new();
        for (n, m, start, step, capacity) in [
            (2, 2, 0.0, 0.5, 64),
            (3, 3, 0.13, -0.17, 64),
            (1, 1, 1.0, -1.0, 64),
            (0, 2, 0.0, 0.5, 64),
            (2, 3, 0.0, 0.5, 64),
            (2, 2, 0.0, f64::NAN, 64),
            (2, 2, 0.0, 1.5, 64),
            (2, 2, 0.0, 0.5, 0),
            (2, 0, 0.0, 0.5, 0),
        ] {
            if name == "frft_inverse" && !shapes.insert((n, m, capacity)) {
                continue;
            }
            band(
                w,
                name,
                &vec![one; n],
                T::from_f64(start),
                T::from_f64(step),
                m,
                capacity,
            )?;
        }
        band(
            w,
            name,
            &[Complex::new(T::NAN, T::ZERO)],
            T::ZERO,
            T::ZERO,
            1,
            64,
        )?;
        band(
            w,
            name,
            &[Complex::new(T::MAX, T::ZERO); 2],
            T::ZERO,
            T::ZERO,
            2,
            64,
        )?;
    }
    Ok(())
}

pub(super) fn cases(w: &mut impl Write) -> io::Result<()> {
    precision::<f64>(w)?;
    precision::<f32>(w)
}
