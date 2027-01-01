//! Disposable Rust comparison output for the native complex and spiral ports.
//!
//! Each row is a function name, its inputs in signature order, then its result.
//! Complex values are real,imaginary lists; slices flatten these pairs. Counts
//! are decimal. Float fields use their native bits, with a fixed hexadecimal width.
//! Spiral rows include output and scratch lengths, followed by output or an error
//! variant with its fields. Error rows give a variant, fields and its Display text.
//! Zoom and band wait for `fast::czt` and `fast::czt_scratch_len`. The fast module
//! needs the later libm sine and cosine ports, so neither module is ported here.

#[path = "blood_kernels/k_cos.rs"]
mod k_cos;
#[path = "blood_kernels/k_cosf.rs"]
mod k_cosf;
#[path = "blood_kernels/k_sin.rs"]
mod k_sin;
#[path = "blood_kernels/k_sinf.rs"]
mod k_sinf;
#[path = "blood_kernels/rem_pio2.rs"]
mod rem_pio2;
#[path = "blood_kernels/rem_pio2_large.rs"]
mod rem_pio2_large;
#[path = "blood_kernels/rem_pio2f.rs"]
mod rem_pio2f;

use ricemath_czt::{Complex, Error, Float, czt_spiral};
use std::io::{self, Write};

trait Bits: Float {
    const SUFFIX: &'static str;
    const MAX: Self;
    const TINY: Self;
    const NAN: Self;
    fn bits(self) -> String;
}

impl Bits for f64 {
    const SUFFIX: &'static str = "";
    const MAX: Self = Self::MAX;
    const TINY: Self = Self::from_bits(1);
    const NAN: Self = Self::from_bits(0x7ff8_0000_0000_0001);
    fn bits(self) -> String {
        format!("{:016x}", self.to_bits())
    }
}

impl Bits for f32 {
    const SUFFIX: &'static str = "_f32";
    const MAX: Self = Self::MAX;
    const TINY: Self = Self::from_bits(1);
    const NAN: Self = Self::from_bits(0x7fc0_0001);
    fn bits(self) -> String {
        format!("{:08x}", self.to_bits())
    }
}

fn pair<T: Bits>(value: Complex<T>) -> String {
    format!("{},{}", value.re.bits(), value.im.bits())
}

fn list<T: Bits>(values: &[Complex<T>]) -> String {
    values
        .iter()
        .copied()
        .map(pair)
        .collect::<Vec<_>>()
        .join(",")
}

fn variant(error: Error) -> String {
    match error {
        Error::InvalidInput { name, reason } => format!("InvalidInput:{name}:{reason}"),
        Error::Length {
            name,
            expected,
            found,
        } => format!("Length:{name}:{expected}:{found}"),
        Error::Overflow { function } => format!("Overflow:{function}"),
        Error::Write => "Write".into(),
        other => format!("{other:?}"),
    }
}

fn complex_cases<T: Bits>(writer: &mut impl Write) -> io::Result<()> {
    let c = |re, im| Complex::new(T::from_f64(re), T::from_f64(im));
    let suffix = T::SUFFIX;
    for (a, b) in [
        (c(1.0, -2.0), c(3.0, 4.0)),
        (c(-0.0, 0.0), c(0.0, -0.0)),
        (c(16_777_216.0, -16_777_216.0), c(1.0, -1.0)),
        (
            Complex::new(T::NAN, T::from_f64(f64::INFINITY)),
            c(f64::NEG_INFINITY, 1.0),
        ),
        (Complex::new(T::TINY, T::MAX), c(-1.0, 0.0)),
    ] {
        writeln!(
            writer,
            "Complex.new{suffix}\t{}\t{}\t{}",
            a.re.bits(),
            a.im.bits(),
            pair(a)
        )?;
        for (name, result) in [("add", a + b), ("sub", a - b), ("mul", a * b)] {
            writeln!(
                writer,
                "Complex.{name}{suffix}\t{}\t{}\t{}",
                pair(a),
                pair(b),
                pair(result)
            )?;
        }
    }
    writeln!(writer, "Complex.ZERO{suffix}\t{}", pair(Complex::<T>::ZERO))
}

fn spiral<T: Bits>(
    writer: &mut impl Write,
    x: &[Complex<T>],
    a: Complex<T>,
    w: Complex<T>,
    m: usize,
    capacity: usize,
) -> io::Result<()> {
    let mut out = vec![Complex::ZERO; m];
    let mut scratch = vec![Complex::ZERO; capacity];
    let result = match czt_spiral(x, a, w, &mut out, &mut scratch) {
        Ok(()) => list(&out),
        Err(error) => variant(error),
    };
    writeln!(
        writer,
        "czt_spiral{}\t{}\t{}\t{}\t{m}\t{capacity}\t{result}",
        T::SUFFIX,
        list(x),
        pair(a),
        pair(w)
    )
}

// Only fixture inputs are embedded. Results are computed on every invocation.
type SpiralInput = (&'static [f64], f64, f64, f64, f64, usize);
const SPIRAL_INPUTS: &[SpiralInput] = &[
    (&[1.0, 0.0], 1.0, 0.0, 0.75, -0.5, 6),
    (&[1.0, 0.0], 0.875, 0.25, 1.0, -0.125, 9),
    (&[1.0, 0.0], 1.125, 0.0, 0.5, 0.8125, 4),
    (&[1.0, 0.0, -1.0, 0.0], 1.0, 0.0, 0.75, -0.5, 6),
    (&[1.0, 0.0, -1.0, 0.0], 0.875, 0.25, 1.0, -0.125, 9),
    (&[1.0, 0.0, -1.0, 0.0], 1.125, 0.0, 0.5, 0.8125, 4),
    (
        &[
            0.0, 0.0, 1.0, -1.0, 2.0, -2.0, 0.0, -3.0, 1.0, -4.0, 2.0, 0.0, 0.0, -1.0, 1.0, -2.0,
            2.0, -3.0, 0.0, -4.0, 1.0, 0.0, 2.0, -1.0, 0.0, -2.0, 1.0, -3.0, 2.0, -4.0, 0.0, 0.0,
            1.0, -1.0,
        ],
        1.0,
        0.0,
        0.75,
        -0.5,
        6,
    ),
    (
        &[
            0.0, 0.0, 1.0, -1.0, 2.0, -2.0, 0.0, -3.0, 1.0, -4.0, 2.0, 0.0, 0.0, -1.0, 1.0, -2.0,
            2.0, -3.0, 0.0, -4.0, 1.0, 0.0, 2.0, -1.0, 0.0, -2.0, 1.0, -3.0, 2.0, -4.0, 0.0, 0.0,
            1.0, -1.0,
        ],
        0.875,
        0.25,
        1.0,
        -0.125,
        9,
    ),
    (
        &[
            0.0, 0.0, 1.0, -1.0, 2.0, -2.0, 0.0, -3.0, 1.0, -4.0, 2.0, 0.0, 0.0, -1.0, 1.0, -2.0,
            2.0, -3.0, 0.0, -4.0, 1.0, 0.0, 2.0, -1.0, 0.0, -2.0, 1.0, -3.0, 2.0, -4.0, 0.0, 0.0,
            1.0, -1.0,
        ],
        1.125,
        0.0,
        0.5,
        0.8125,
        4,
    ),
    (
        &[1.59375, 1.71875, 1.59375, -0.5, -0.53125, 1.78125],
        1.0,
        0.0,
        0.75,
        -0.5,
        6,
    ),
    (
        &[1.59375, 1.71875, 1.59375, -0.5, -0.53125, 1.78125],
        0.875,
        0.25,
        1.0,
        -0.125,
        9,
    ),
    (
        &[1.59375, 1.71875, 1.59375, -0.5, -0.53125, 1.78125],
        1.125,
        0.0,
        0.5,
        0.8125,
        4,
    ),
    (
        &[
            1.59375, 1.71875, 1.59375, -0.5, -0.53125, 1.78125, -0.53125, -1.25, 1.5625, 0.40625,
            -0.875, -1.28125, -1.6875, 1.15625, 1.59375, -0.75,
        ],
        1.0,
        0.0,
        0.75,
        -0.5,
        6,
    ),
    (
        &[
            1.59375, 1.71875, 1.59375, -0.5, -0.53125, 1.78125, -0.53125, -1.25, 1.5625, 0.40625,
            -0.875, -1.28125, -1.6875, 1.15625, 1.59375, -0.75,
        ],
        0.875,
        0.25,
        1.0,
        -0.125,
        9,
    ),
    (
        &[
            1.59375, 1.71875, 1.59375, -0.5, -0.53125, 1.78125, -0.53125, -1.25, 1.5625, 0.40625,
            -0.875, -1.28125, -1.6875, 1.15625, 1.59375, -0.75,
        ],
        1.125,
        0.0,
        0.5,
        0.8125,
        4,
    ),
    (
        &[
            1.59375, 1.71875, 1.59375, -0.5, -0.53125, 1.78125, -0.53125, -1.25, 1.5625, 0.40625,
            -0.875, -1.28125, -1.6875, 1.15625, 1.59375, -0.75, -1.90625, -1.5, -1.53125, -1.71875,
            -0.5, -0.09375, -1.78125, 1.6875, 0.59375, 1.5,
        ],
        1.0,
        0.0,
        0.75,
        -0.5,
        6,
    ),
    (
        &[
            1.59375, 1.71875, 1.59375, -0.5, -0.53125, 1.78125, -0.53125, -1.25, 1.5625, 0.40625,
            -0.875, -1.28125, -1.6875, 1.15625, 1.59375, -0.75, -1.90625, -1.5, -1.53125, -1.71875,
            -0.5, -0.09375, -1.78125, 1.6875, 0.59375, 1.5,
        ],
        0.875,
        0.25,
        1.0,
        -0.125,
        9,
    ),
    (
        &[
            1.59375, 1.71875, 1.59375, -0.5, -0.53125, 1.78125, -0.53125, -1.25, 1.5625, 0.40625,
            -0.875, -1.28125, -1.6875, 1.15625, 1.59375, -0.75, -1.90625, -1.5, -1.53125, -1.71875,
            -0.5, -0.09375, -1.78125, 1.6875, 0.59375, 1.5,
        ],
        1.125,
        0.0,
        0.5,
        0.8125,
        4,
    ),
];

fn fixture_cases<T: Bits>(writer: &mut impl Write) -> io::Result<()> {
    for &(parts, ar, ai, wr, wi, m) in SPIRAL_INPUTS {
        let x: Vec<_> = parts
            .chunks_exact(2)
            .filter_map(|p| match p {
                &[re, im] => Some(Complex::new(T::from_f64(re), T::from_f64(im))),
                _ => None,
            })
            .collect();
        spiral(
            writer,
            &x,
            Complex::new(T::from_f64(ar), T::from_f64(ai)),
            Complex::new(T::from_f64(wr), T::from_f64(wi)),
            m,
            m,
        )?;
    }
    Ok(())
}

fn error_cases<T: Bits>(writer: &mut impl Write) -> io::Result<()> {
    let one = Complex::new(T::ONE, T::ZERO);
    let zero = Complex::ZERO;
    spiral(writer, &[], one, one, 3, 4)?;
    for bad in [
        zero,
        Complex::new(T::from_f64(f64::NAN), T::ZERO),
        Complex::new(T::ZERO, T::from_f64(f64::INFINITY)),
        Complex::new(T::from_f64(f64::NEG_INFINITY), T::ONE),
        Complex::new(T::ONE, T::from_f64(f64::NAN)),
    ] {
        spiral(writer, &[one], bad, one, 3, 4)?;
        spiral(writer, &[one], one, bad, 3, 4)?;
        if bad != zero {
            spiral(writer, &[bad], one, one, 3, 4)?;
        }
    }
    for capacity in 0..3 {
        spiral(writer, &[one], one, one, 3, capacity)?;
    }
    // Simultaneously invalid inputs exercise the validation order.
    spiral(writer, &[], zero, zero, 3, 0)?;
    spiral(writer, &[one], zero, zero, 3, 0)?;
    Ok(())
}

fn extreme_cases<T: Bits>(writer: &mut impl Write) -> io::Result<()> {
    let one = Complex::new(T::ONE, T::ZERO);
    let huge = Complex::new(T::MAX, T::ZERO);
    let tiny = Complex::new(T::TINY, T::ZERO);
    for (x, a, w) in [
        (vec![one, one], tiny, one),
        (vec![one, one], one, huge),
        (vec![huge, huge], one, one),
        (
            vec![one, one, one],
            Complex::new(T::from_f64(1.0 / T::MAX.to_f64()), T::ZERO),
            one,
        ),
        (
            vec![Complex::ZERO, huge],
            Complex::new(T::from_f64(0.5), T::ZERO),
            one,
        ),
        (vec![one], tiny, huge),
        (vec![Complex::ZERO, one], huge, one),
        (vec![one, one], one, tiny),
    ] {
        spiral(writer, &x, a, w, 4, 5)?;
    }
    spiral(writer, &[one], one, one, 0, 0)?;
    spiral(
        writer,
        &[one, one],
        one,
        Complex::new(T::from_f64(0.5), T::ZERO),
        3,
        4,
    )
}

fn circle_cases<T: Bits>(writer: &mut impl Write) -> io::Result<()> {
    let unit = |cycles| {
        let (sin, cos) = T::from_f64(core::f64::consts::TAU * cycles).sin_cos();
        Complex::new(cos, sin)
    };
    for n in [1_u32, 7, 23, 67] {
        let x: Vec<_> = (0..n).map(|i| unit(f64::from(i) * 0.17)).collect();
        for m in [0, 1, 2, 19, 37] {
            for (start, step) in [(0.0, 0.0), (-0.3, 0.0123), (0.4, -0.37)] {
                spiral(writer, &x, unit(start), unit(-step), m, m)?;
            }
        }
    }
    Ok(())
}

fn impulse_cases<T: Bits>(writer: &mut impl Write) -> io::Result<()> {
    for n in [5, 11, 29] {
        for index in [0, 1, n - 1] {
            let mut x = vec![Complex::ZERO; n];
            if let Some(value) = x.get_mut(index) {
                *value = Complex::new(T::ONE, T::ZERO);
            }
            for m in [3, 7, 11] {
                for w in [0.5, 1.0, 1.25] {
                    spiral(
                        writer,
                        &x,
                        Complex::new(T::ZERO, T::from_f64(2.0)),
                        Complex::new(T::from_f64(w), T::ZERO),
                        m,
                        m,
                    )?;
                }
            }
        }
    }
    Ok(())
}

fn precision<T: Bits>(writer: &mut impl Write) -> io::Result<()> {
    complex_cases::<T>(writer)?;
    fixture_cases::<T>(writer)?;
    error_cases::<T>(writer)?;
    extreme_cases::<T>(writer)?;
    circle_cases::<T>(writer)?;
    impulse_cases::<T>(writer)
}

fn table(writer: &mut impl Write) -> io::Result<()> {
    kernel_cases(writer)?;
    reduction_cases(writer)?;
    precision::<f64>(writer)?;
    precision::<f32>(writer)?;
    for error in [
        Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        },
        Error::InvalidInput {
            name: "a",
            reason: "must be finite and nonzero",
        },
        Error::InvalidInput {
            name: "w",
            reason: "must be finite and nonzero",
        },
        Error::Length {
            name: "x",
            expected: 1,
            found: 0,
        },
        Error::Length {
            name: "scratch",
            expected: 3,
            found: 2,
        },
        Error::Overflow {
            function: "czt_spiral",
        },
        Error::Write,
    ] {
        writeln!(writer, "Error\t{}\t{error}", variant(error))?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    table(&mut io::stdout().lock())
}

#[cfg(test)]
#[path = "blood_table/tests.rs"]
mod tests;

// Fixed xorshift sequence. Kernel arguments obey |x| <= pi/4; sine excludes -0.
// Tails are much smaller than x. Nonfinite kernel arguments are outside contract.
fn kernel_cases(writer: &mut impl Write) -> io::Result<()> {
    let mut state = 0x6a09_e667_f3bc_c909_u64;
    let mut inputs = vec![0.0, f64::from_bits(1), -f64::from_bits(1)];
    for bits in [0x3e40_0000_0000_0000_u64, 0x3fe9_21fb_5444_2d18] {
        for adjacent in [bits - 1, bits, bits + 1] {
            // Do not pass a value outside the reduced kernel interval.
            let x = f64::from_bits(adjacent).min(core::f64::consts::FRAC_PI_4);
            inputs.push(x);
            inputs.push(-x);
        }
    }
    // Remove boundary duplicates before adding the fixed sequence.
    inputs.dedup_by(|a, b| a.to_bits() == b.to_bits());
    for _ in 0..2048 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let x = f64::from_bits(0x3ff0_0000_0000_0000 | (state >> 12)) - 1.0;
        inputs.push((2.0 * x - 1.0) * core::f64::consts::FRAC_PI_4);
    }
    inputs.sort_by_key(|x| x.to_bits());
    inputs.dedup_by_key(|x| x.to_bits());
    for x in inputs {
        let y = x * f64::from_bits(0x3c90_0000_0000_0000);
        writeln!(
            writer,
            "k_cos\t{:016x}\t{:016x}\t{:016x}",
            x.to_bits(),
            y.to_bits(),
            k_cos::k_cos(x, y).to_bits()
        )?;
        writeln!(
            writer,
            "k_cosf\t{:016x}\t{:08x}",
            x.to_bits(),
            k_cosf::k_cosf(x).to_bits()
        )?;
        writeln!(
            writer,
            "k_sinf\t{:016x}\t{:08x}",
            x.to_bits(),
            k_sinf::k_sinf(x).to_bits()
        )?;
        for iy in [0, 1] {
            let tail = if iy == 0 { 0.0 } else { y };
            writeln!(
                writer,
                "k_sin\t{:016x}\t{:016x}\t{iy}\t{:016x}",
                x.to_bits(),
                tail.to_bits(),
                k_sin::k_sin(x, tail, iy).to_bits()
            )?;
        }
    }
    hypot_cases(writer, state)
}

fn hypot_cases(writer: &mut impl Write, mut state: u64) -> io::Result<()> {
    let mut pairs = Vec::new();
    let specials = [
        0,
        1_u64 << 63,
        1,
        0x000f_ffff_ffff_ffff,
        0x0010_0000_0000_0000,
        0x7fef_ffff_ffff_ffff,
        0x7ff0_0000_0000_0000,
        0xfff0_0000_0000_0000,
        0x7ff8_0000_0000_0001,
    ];
    for a in specials {
        for b in specials {
            pairs.push((a, b));
        }
    }
    for exponent in [573_u64, 1533] {
        let threshold = exponent << 52;
        for a in [threshold - 1, threshold, threshold + 1] {
            pairs.push((a, a));
            pairs.push((a, a - (64 << 52)));
            pairs.push((a, a - (65 << 52)));
        }
    }
    for _ in 0..2048 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let a = state;
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        pairs.push((a, state));
    }
    pairs.sort_unstable();
    pairs.dedup();
    for (a, b) in pairs {
        writeln!(
            writer,
            "hypot\t{a:016x}\t{b:016x}\t{:016x}",
            libm::hypot(f64::from_bits(a), f64::from_bits(b)).to_bits()
        )?;
    }
    Ok(())
}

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
fn reduction_cases(writer: &mut impl Write) -> io::Result<()> {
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
        let (n, y0, y1) = rem_pio2::rem_pio2(f64::from_bits(bits));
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
        let (n, y) = rem_pio2f::rem_pio2f(f32::from_bits(bits));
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
        let n = rem_pio2_large::rem_pio2_large(&x, &mut y, e0, prec);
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
