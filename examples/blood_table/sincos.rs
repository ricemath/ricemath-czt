//! Fixed bit sequences for both sine/cosine outputs, including reduction edges.
use std::io::{self, Write};

pub(super) fn boundaries_f64() -> Vec<u64> {
    let mut values = vec![
        0,
        1,
        0x000f_ffff_ffff_ffff,
        0x7fef_ffff_ffff_ffff,
        0x7ff0_0000_0000_0000,
        0x7ff8_0000_0000_0001,
        0x7ff0_0000_0000_0001,
    ];
    for high in [
        0x0010_0000_u64,
        0x3e46_a09e,
        0x3fe9_21fb,
        0x3ff9_21fb,
        0x4002_d97c,
        0x4009_21fb,
        0x400f_6a7a,
        0x4012_d97c,
        0x4015_fdbc,
        0x4019_21fb,
        0x401c_463b,
        0x4139_21fb,
        0x7ff0_0000,
    ] {
        let b = high << 32;
        values.extend([b - 1, b, b + 1, b | 0xffff_ffff, b + (1 << 32)]);
    }
    for k in 1..=16_u16 {
        let b = (f64::from(k) * core::f64::consts::FRAC_PI_2).to_bits();
        values.extend([b - 1, b, b + 1]);
    }
    let negative: Vec<_> = values.iter().map(|b| b | (1 << 63)).collect();
    values.extend(negative);
    values.sort_unstable();
    values.dedup();
    values
}

pub(super) fn boundaries_f32() -> Vec<u32> {
    let mut values = vec![
        0,
        1,
        0x007f_ffff,
        0x7f7f_ffff,
        0x7f80_0000,
        0x7fc0_0001,
        0x7f80_0001,
    ];
    for b in [
        0x0010_0000,
        0x0080_0000,
        0x3980_0000,
        0x3f49_0fda,
        0x4016_cbe3,
        0x407b_53d1,
        0x40af_eddf,
        0x40e2_31d5,
        0x4dc9_0fdb,
    ] {
        values.extend([b - 1, b, b + 1]);
    }
    for k in 1..=16_u16 {
        let b = (f32::from(k) * core::f32::consts::FRAC_PI_2).to_bits();
        values.extend([b - 1, b, b + 1]);
    }
    let negative: Vec<_> = values.iter().map(|b| b | (1 << 31)).collect();
    values.extend(negative);
    values.sort_unstable();
    values.dedup();
    values
}

pub(super) fn cases(writer: &mut impl Write) -> io::Result<()> {
    let mut wide = boundaries_f64();
    let mut narrow = boundaries_f32();
    // Fixed source sequence across every exponent, fraction and sign bit.
    let mut state = 0xbb67_ae85_84ca_a73b_u64;
    for _ in 0..2048 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        wide.push(state);
        narrow.push(u32::try_from(state & 0xffff_ffff).unwrap_or_default());
    }
    wide.sort_unstable();
    wide.dedup();
    narrow.sort_unstable();
    narrow.dedup();
    for bits in wide {
        let (s, c) = libm::sincos(f64::from_bits(bits));
        writeln!(
            writer,
            "sincos\t{bits:016x}\t{:016x},{:016x}",
            s.to_bits(),
            c.to_bits()
        )?;
    }
    for bits in narrow {
        let (s, c) = libm::sincosf(f32::from_bits(bits));
        writeln!(
            writer,
            "sincosf\t{bits:08x}\t{:08x},{:08x}",
            s.to_bits(),
            c.to_bits()
        )?;
    }
    Ok(())
}
