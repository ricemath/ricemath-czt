//! Native fast and dependent-module comparison cases. No expected results are stored.
use super::{Bits, Complex, DIRECT_INPUTS, Float, Write, io, list, variant};
use ricemath_czt::{czt, czt_batch, czt_scratch_len};

fn fast<T: Bits>(
    w: &mut impl Write,
    x: &[Complex<T>],
    n: Option<usize>,
    start: T,
    step: T,
    m: usize,
    capacity: usize,
) -> io::Result<()> {
    let mut out = vec![Complex::ZERO; m];
    let mut scratch = vec![Complex::ZERO; capacity];
    let name = if n.is_some() { "czt_batch" } else { "czt" };
    let result = match n {
        Some(n) => czt_batch(x, n, start, step, &mut out, &mut scratch),
        None => czt(x, start, step, &mut out, &mut scratch),
    };
    let result = result.map_or_else(variant, |()| list(&out));
    write!(w, "{name}{}\t{}\t", T::SUFFIX, list(x))?;
    if let Some(n) = n {
        write!(w, "{n}\t")?;
    }
    writeln!(
        w,
        "{}\t{}\t{m}\t{capacity}\t{result}",
        start.bits(),
        step.bits()
    )
}

fn precision<T: Bits>(w: &mut impl Write) -> io::Result<()> {
    for &(parts, start, step, m) in DIRECT_INPUTS {
        let x: Vec<_> = parts
            .chunks_exact(2)
            .filter_map(|p| match p {
                &[re, im] => Some(Complex::new(T::from_f64(re), T::from_f64(im))),
                _ => None,
            })
            .collect();
        fast(
            w,
            &x,
            None,
            T::from_f64(start),
            T::from_f64(step),
            m,
            czt_scratch_len(x.len(), m).unwrap_or(0),
        )?;
    }
    let one = Complex::new(T::ONE, T::ZERO);
    let zero = T::ZERO;
    fast(w, &[], None, T::NAN, T::NAN, 3, 0)?;
    for bad in [
        T::NAN,
        T::from_f64(f64::INFINITY),
        T::from_f64(f64::NEG_INFINITY),
    ] {
        for x in [Complex::new(bad, zero), Complex::new(zero, bad)] {
            fast(w, &[x], None, T::NAN, T::NAN, 3, 8)?;
        }
    }
    for bad in [
        T::NAN,
        T::from_f64(f64::INFINITY),
        T::from_f64(f64::NEG_INFINITY),
        T::from_f64(-1.5),
        T::from_f64(1.5),
    ] {
        fast(w, &[one], None, bad, T::NAN, 3, 8)?;
        fast(w, &[one], None, zero, bad, 3, 8)?;
    }
    fast(w, &[Complex::new(T::MAX, zero); 2], None, zero, zero, 3, 8)?;
    fast(w, &[one], None, zero, zero, 0, 0)?;
    for bound in [-1.0, 1.0, -0.0] {
        fast(
            w,
            &[one],
            None,
            T::from_f64(bound),
            T::from_f64(bound),
            2,
            8,
        )?;
    }
    fast(w, &[one, one], None, T::TINY, T::TINY, 2, 8)?;
    fast(w, &[one, one], None, zero, T::from_f64(0.5), 2, 8)?;
    fast(w, &[one], None, zero, T::from_f64(0.5), 2, 3)?;
    batch_cases::<T>(w)?;
    length_edges::<T>(w)
}

fn batch_cases<T: Bits>(w: &mut impl Write) -> io::Result<()> {
    let one = Complex::new(T::ONE, T::ZERO);
    let zero = T::ZERO;
    for n in [0, 2, 4] {
        fast(w, &[one; 3], Some(n), zero, zero, 4, 64)?;
    }
    fast(w, &[one; 3], Some(1), zero, zero, 4, 64)?;
    fast(w, &[one; 3], Some(3), zero, zero, 4, 0)?;
    fast(w, &[one; 3], Some(3), zero, zero, 0, 0)?;
    for (n, m, start, step) in [(2, 2, 0.0, 0.5), (3, 5, 0.13, -0.17), (1, 1, 1.0, -1.0)] {
        fast(
            w,
            &vec![one; n * 2],
            Some(n),
            T::from_f64(start),
            T::from_f64(step),
            m * 2,
            128,
        )?;
    }
    fast(w, &[one; 2], Some(1), T::NAN, zero, 2, 16)?;
    fast(w, &[one; 2], Some(1), zero, T::NAN, 2, 16)?;
    fast(w, &[Complex::new(T::NAN, zero)], Some(1), zero, zero, 1, 16)?;
    fast(
        w,
        &[Complex::new(T::MAX, zero); 4],
        Some(2),
        zero,
        zero,
        4,
        16,
    )?;
    Ok(())
}

fn length_edges<T: Bits>(w: &mut impl Write) -> io::Result<()> {
    for n in (1..=70u32).chain([4096]) {
        let mut state = (if n == 4096 { 7u32 } else { n })
            .wrapping_mul(2_654_435_761)
            .wrapping_add(12_345);
        let mut next = || {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            f64::from(state >> 8) / f64::from(1u32 << 24) - 0.5
        };
        let x: Vec<_> = (0..n)
            .map(|_| Complex::new(T::from_f64(next()), T::from_f64(next())))
            .collect();
        if n == 4096 {
            fast(
                w,
                &x,
                None,
                T::from_f64(0.1),
                T::from_f64(0.0002),
                4096,
                czt_scratch_len(x.len(), 4096).unwrap_or(0),
            )?;
        } else {
            for (start, step, m) in [(0.0, 0.015_625, 70), (-0.3, 0.0123, 9), (0.4, -0.37, 33)] {
                fast(
                    w,
                    &x,
                    None,
                    T::from_f64(start),
                    T::from_f64(step),
                    m,
                    czt_scratch_len(x.len(), m).unwrap_or(0),
                )?;
            }
        }
    }
    Ok(())
}

pub(super) fn cases(w: &mut impl Write) -> io::Result<()> {
    for (n, m) in [
        (5, 4),
        (0, 2),
        (1, 0),
        (usize::MAX, 2),
        (1, 1),
        (1usize << 62, 1),
        ((1usize << 62) + 1, 1),
    ] {
        let result =
            czt_scratch_len(n, m).map_or_else(|| "None".to_string(), |v| format!("Some:{v}"));
        writeln!(w, "czt_scratch_len\t{n}\t{m}\t{result}")?;
    }
    precision::<f64>(w)?;
    precision::<f32>(w)
}
