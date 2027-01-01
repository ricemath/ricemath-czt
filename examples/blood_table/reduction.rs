//! Rows of the three argument reduction functions for the comparison table.
#![expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::indexing_slicing,
    clippy::too_many_lines,
    reason = "Disposable table writer over fixed sequences; casts act on values built here."
)]
use std::io::{self, Write};

fn xorshift(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

// Rows of the three argument reduction functions. The result is `n:y0:y1` (or
// `n:y` for rem_pio2f) with decimal n and fixed-width bits. rem_pio2 needs
// |x| > pi/4, as its caller guarantees. rem_pio2_large rows give prec, e0 and
// the 24-bit pieces of x, as its callers build them.
pub(crate) fn reduction_cases(writer: &mut impl Write) -> io::Result<()> {
    let mut state = 0x243f_6a88_85a3_08d3_u64;
    let mut inputs: Vec<u64> = Vec::new();
    // Every threshold of the high word, with neighbors in both words and both signs.
    for high in [
        0x3fe9_21fb_u64,
        0x3ff9_21fb,
        0x4009_21fb,
        0x4002_d97c,
        0x400f_6a7a,
        0x4012_d97c,
        0x4015_fdbc,
        0x4019_21fb,
        0x401c_463b,
        0x4139_21fb,
        0x7fef_ffff,
        0x7ff0_0000,
    ] {
        for word in [
            (high << 32) - 1,
            high << 32,
            (high << 32) | 1,
            (high << 32) | 0xffff_ffff,
            ((high + 1) << 32) - 1 + 1,
            ((high + 1) << 32) | 1,
        ] {
            inputs.push(word);
            inputs.push(word | (1 << 63));
        }
    }
    // Largest finite value, infinities, NaN values and the first normal number above pi/4.
    for word in [
        0x7fef_ffff_ffff_ffff_u64,
        0x7ff0_0000_0000_0000,
        0x7ff8_0000_0000_0001,
        0x7ff0_0000_0000_0001,
        0x3fe9_21fb_5444_2d19,
        0x0010_0000_0000_0000,
    ] {
        inputs.push(word);
        inputs.push(word | (1 << 63));
    }
    // Neighbors of multiples of pi/2, where the reduction cancels.
    for k in (1..=64_u64).chain([1000, 65_536, 1_000_000, 1 << 30, 1 << 40, 1 << 52]) {
        let base = (k as f64 * core::f64::consts::FRAC_PI_2).to_bits();
        for word in [base - 1, base, base + 1] {
            inputs.push(word);
            inputs.push(word | (1 << 63));
        }
    }
    // Fixed sequence: random exponent above 1/2, random mantissa and sign.
    for _ in 0..2048 {
        let draw = xorshift(&mut state);
        let mantissa = xorshift(&mut state) & 0x000f_ffff_ffff_ffff;
        let exponent = 0x3fe + (draw >> 53) % 0x400;
        inputs.push(((draw & 1) << 63) | (exponent << 52) | mantissa);
    }
    inputs.retain(|&bits| {
        let x = f64::from_bits(bits);
        !x.is_finite() || x.abs() > core::f64::consts::FRAC_PI_4
    });
    inputs.sort_unstable();
    inputs.dedup();
    for bits in inputs {
        let (n, y0, y1) = super::rem_pio2::rem_pio2(f64::from_bits(bits));
        writeln!(
            writer,
            "rem_pio2\t{bits:016x}\t{n}:{:016x}:{:016x}",
            y0.to_bits(),
            y1.to_bits()
        )?;
    }

    let mut floats: Vec<u32> = Vec::new();
    for word in [
        0_u32,
        1,
        0x007f_ffff,
        0x0080_0000,
        0x7f7f_ffff,
        0x7f80_0000,
        0x7f80_0001,
        0x7fc0_0001,
        0x3f49_0fdb,
        0x4dc9_0fda,
        0x4dc9_0fdb,
        0x4dc9_0fdc,
        0x7f7f_fffe,
        0x7f80_0000 - 1,
    ] {
        floats.push(word);
        floats.push(word | 0x8000_0000);
    }
    for k in (1..=64_u32).chain([1000, 65_536, 1 << 20, 1 << 27]) {
        let base = (k as f32 * core::f32::consts::FRAC_PI_2).to_bits();
        for word in [base - 1, base, base + 1] {
            floats.push(word);
            floats.push(word | 0x8000_0000);
        }
    }
    for _ in 0..2048 {
        let draw = xorshift(&mut state);
        let state = draw;
        let exponent = (state >> 40) as u32 % 0xff;
        floats.push(
            (((state & 1) as u32) << 31) | (exponent << 23) | ((state >> 8) as u32 & 0x007f_ffff),
        );
    }
    floats.sort_unstable();
    floats.dedup();
    for bits in floats {
        let (n, y) = super::rem_pio2f::rem_pio2f(f32::from_bits(bits));
        writeln!(writer, "rem_pio2f\t{bits:08x}\t{n}:{:016x}", y.to_bits())?;
    }

    // Direct rows of the large routine: pieces of 24 bits, first piece in [2^23, 2^24).
    let mut rows: Vec<(usize, i32, Vec<f64>)> = Vec::new();
    let exponents = [
        -3, 0, 1, 2, 3, 4, 23, 24, 25, 26, 27, 47, 48, 49, 100, 500, 1000, 2000, 16360,
    ];
    for prec in 0..4_usize {
        for e0 in exponents {
            for pieces in 1..=3_usize {
                for first in [0x80_0000_u32, 0xff_ffff] {
                    let mut x = vec![f64::from(first)];
                    x.extend((1..pieces).map(|_| f64::from(0_u32)));
                    rows.push((prec, e0, x));
                }
            }
        }
    }
    for _ in 0..2048 {
        let mut state = xorshift(&mut state);
        let prec = (state & 3) as usize;
        let e0 = ((state >> 8) % 1100) as i32 - 3;
        let pieces = 1 + ((state >> 4) % 3) as usize;
        let mut x = vec![f64::from(0x80_0000 | ((state >> 20) as u32 & 0x7f_ffff))];
        for _ in 1..pieces {
            x.push(f64::from((xorshift(&mut state) >> 16) as u32 & 0xff_ffff));
        }
        rows.push((prec, e0, x));
    }
    rows.sort_by(|a, b| {
        (
            a.0,
            a.1,
            a.2.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
        )
            .cmp(&(
                b.0,
                b.1,
                b.2.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            ))
    });
    rows.dedup_by(|a, b| a.0 == b.0 && a.1 == b.1 && a.2 == b.2);
    for (prec, e0, x) in rows {
        let mut y = [0.0_f64; 3];
        let n = super::rem_pio2_large::rem_pio2_large(&x, &mut y, e0, prec);
        let width = [1, 2, 2, 3][prec];
        let texts: Vec<String> = y[..width]
            .iter()
            .map(|v| format!("{:016x}", v.to_bits()))
            .collect();
        let pieces: Vec<String> = x.iter().map(|v| format!("{:016x}", v.to_bits())).collect();
        writeln!(
            writer,
            "rem_pio2_large\t{prec}\t{e0}\t{}\t{n}:{}",
            pieces.join(","),
            texts.join(":")
        )?;
    }
    Ok(())
}
