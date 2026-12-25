//! Replays the fixture rows through the crate and writes the measured error of each fixture function.
//!
//! The first argument is the output path; without one the JSON list goes to standard output.
//! One record: `{"name":..,"type":"f64|f32","rows":N,"error_rows":N,"worst":W}`. `worst` is the
//! largest `abs(result - expected) / (eps * scale)`. Where the `scale` column is empty, the rule of
//! the test file that replays the rows applies: `high` for `band_frequencies`, 1 for the others.

#[path = "../tests/common/mod.rs"]
#[expect(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    reason = "the fixture reader is shared with the tests, which may index and unwrap"
)]
mod common;

use std::io::Write;

use ricemath_czt::{
    Complex, Float, band_frequencies, czt, czt_direct, czt_scratch_len, czt_spiral, zoom_fft,
};

const FUNCTIONS: [&str; 5] = [
    "band_frequencies",
    "czt",
    "czt_spiral",
    "zoom_fft",
    "czt_direct",
];

fn number(text: Option<&&str>) -> Result<f64, String> {
    let text = text.ok_or("a fixture row has too few arguments")?;
    text.parse::<f64>().map_err(|e| format!("{text}: {e}"))
}

fn count(text: Option<&&str>) -> Result<usize, String> {
    let text = text.ok_or("a fixture row has too few arguments")?;
    text.parse::<usize>().map_err(|e| format!("{text}: {e}"))
}

fn complex_list<T: Float>(text: &str, real_only: bool) -> Vec<Complex<T>> {
    let parts: Vec<f64> = common::list(text);
    parts
        .chunks(2)
        .map(|p| {
            let re = p.first().copied().unwrap_or(0.0);
            let im = if real_only {
                0.0
            } else {
                p.get(1).copied().unwrap_or(0.0)
            };
            Complex::new(T::from_f64(re), T::from_f64(im))
        })
        .collect()
}

fn flat<T: Float>(out: &[Complex<T>]) -> Vec<f64> {
    out.iter()
        .flat_map(|v| [v.re.to_f64(), v.im.to_f64()])
        .collect()
}

fn compute<T: Float>(name: &str, args: &[&str]) -> Result<Vec<f64>, String> {
    let fail = |e| format!("{name}: {e:?}");
    match name {
        "czt" => {
            let x = complex_list::<T>(args.get(3).ok_or("no x")?, false);
            let m = count(args.get(2))?;
            let mut out = vec![Complex::ZERO; m];
            let len = czt_scratch_len(x.len(), m).ok_or("no scratch length")?;
            let mut scratch = vec![Complex::ZERO; len];
            let start = T::from_f64(number(args.first())?);
            let step = T::from_f64(number(args.get(1))?);
            czt(&x, start, step, &mut out, &mut scratch).map_err(fail)?;
            Ok(flat(&out))
        }
        "czt_direct" => {
            let x = complex_list::<T>(args.get(3).ok_or("no x")?, false);
            let mut out = vec![Complex::ZERO; count(args.get(2))?];
            let start = T::from_f64(number(args.first())?);
            let step = T::from_f64(number(args.get(1))?);
            czt_direct(&x, start, step, &mut out).map_err(fail)?;
            Ok(flat(&out))
        }
        "czt_spiral" => {
            let x = complex_list::<T>(args.get(5).ok_or("no x")?, false);
            let m = count(args.get(4))?;
            let n = |i: usize| number(args.get(i)).map(T::from_f64);
            let a = Complex::new(n(0)?, n(1)?);
            let w = Complex::new(n(2)?, n(3)?);
            let mut out = vec![Complex::ZERO; m];
            let mut scratch = vec![Complex::ZERO; m];
            czt_spiral(&x, a, w, &mut out, &mut scratch).map_err(fail)?;
            Ok(flat(&out))
        }
        "zoom_fft" => {
            let x: Vec<T> = complex_list::<T>(args.get(5).ok_or("no x")?, true)
                .iter()
                .map(|c| c.re)
                .collect();
            let m = count(args.get(3))?;
            let n = |i: usize| number(args.get(i)).map(T::from_f64);
            let len = czt_scratch_len(x.len(), m).ok_or("no scratch length")?;
            let mut out = vec![Complex::ZERO; m];
            let mut scratch = vec![Complex::ZERO; x.len() + len];
            let last = args.get(4) == Some(&"1");
            zoom_fft(&x, n(0)?, n(1)?, n(2)?, last, &mut out, &mut scratch).map_err(fail)?;
            Ok(flat(&out))
        }
        "band_frequencies" => {
            let mut out = vec![T::ZERO; count(args.get(2))?];
            let last = args.get(3) == Some(&"1");
            let (low, high) = (number(args.first())?, number(args.get(1))?);
            band_frequencies(T::from_f64(low), T::from_f64(high), last, &mut out).map_err(fail)?;
            Ok(out.iter().map(|v| v.to_f64()).collect())
        }
        _ => Err(format!("unknown fixture function {name}")),
    }
}

fn record<T: Float>(name: &'static str, kind: &str) -> Result<String, String> {
    let (mut rows, mut error_rows, mut worst) = (0_usize, 0_usize, 0.0_f64);
    // `czt_direct` replays the rows of `czt`: both compute the same sum.
    let source = if name == "czt_direct" { "czt" } else { name };
    for row in common::rows(source) {
        rows += 1;
        if !row.error.is_empty() {
            error_rows += 1;
            continue;
        }
        let scale = if row.scale.is_empty() {
            if name == "band_frequencies" {
                number(row.args.get(1))?
            } else {
                1.0
            }
        } else {
            row.scale.parse::<f64>().map_err(|e| e.to_string())?
        };
        let expected: Vec<f64> = common::list(row.value);
        let got = compute::<T>(name, &row.args)?;
        if got.len() != expected.len() {
            return Err(format!(
                "{name}: {} values, {} expected",
                got.len(),
                expected.len()
            ));
        }
        for (g, e) in got.iter().zip(&expected) {
            worst = worst.max((g - e).abs() / (T::EPSILON.to_f64() * scale));
        }
    }
    Ok(format!(
        "  {{\"name\":\"{name}\",\"type\":\"{kind}\",\"rows\":{rows},\"error_rows\":{error_rows},\"worst\":{worst:.6e}}}"
    ))
}

fn report() -> Result<String, String> {
    let mut records = Vec::new();
    for name in FUNCTIONS {
        records.push(record::<f64>(name, "f64")?);
        records.push(record::<f32>(name, "f32")?);
    }
    Ok(format!("[\n{}\n]\n", records.join(",\n")))
}

fn main() -> Result<(), String> {
    let text = report()?;
    match std::env::args().nth(1) {
        Some(path) => std::fs::write(&path, text).map_err(|e| format!("{path}: {e}")),
        None => std::io::stdout()
            .write_all(text.as_bytes())
            .map_err(|e| e.to_string()),
    }
}
