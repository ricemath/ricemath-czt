//! Prints the fixture results of the Rust core, one line for each fixture row.
//!
//! Run from the repository root:
//! `cargo run --offline --locked --quiet -p ricemath-czt-wasm --example fixture_results`
//!
//! The Perl, MATLAB/Octave and XLL replays read this output and compare their result bits with it.
//! The output has no random number, no time and no path.
//!
//! Line format. The fields are separated by one tab.
//!
//! ```text
//! R <type> <function number> <name:case> <arguments> <results> <status> <detail>
//! END <number of R lines>
//! ```
//!
//! - `type` is `f64`, `f32`, or `text` (a function with text or integers only). This program
//!   writes `f64` for every row: it calls the `f64` function of the core.
//! - `function number` is the position of the function name in the sorted list of the function
//!   names of the fixture file, from 0.
//! - `name:case` is the function name, a colon, and the case. The fixture file has no case name,
//!   so the case is the line number of the row in the fixture file (the first line is 1).
//! - `arguments` and `results` are lists with commas. A floating-point number is its bits as 16
//!   (`f64`) or 8 (`f32`) hexadecimal digits. An integer is `i` and its decimal digits. A text is
//!   `t` and its UTF-8 bytes as hexadecimal digits. A complex number is two numbers (real part,
//!   then imaginary part). An empty list is `-`.
//! - A slice argument is written as `n` and its length (the number of elements; a complex number
//!   is one element), then its elements.
//! - `status` is the C status number: 0 is success. `detail` is the name of the detail field that
//!   the C function sets, or `-`. A failed call has the results `-`.
//!
//! Each fixture row gives one `R` line, except a row that `EXCEPTIONS` lists by its exact
//! `name:case` with the reason. The program checks each result against the fixture value at the
//! tolerance of the Rust tests of that row. It ends with a failure status when one differs.

use core::fmt::Write as _;
use ricemath_czt::{Complex, Error, band_frequencies, czt, czt_scratch_len, czt_spiral, zoom_fft};
use std::collections::BTreeSet;
use std::io::Write as _;
use std::process::ExitCode;

/// The fixture file.
const FIXTURES: &str = include_str!("../../tests/fixtures/values.tsv");

/// Fixture rows that no public Rust function can run: the exact `name:case`, and the reason.
/// Every row has a public function now, so the list is empty.
pub(crate) const EXCEPTIONS: &[(&str, &str)] = &[];

/// The text of a run.
#[derive(Debug)]
pub(crate) struct Report {
    /// The whole output: the `R` lines and the `END` line.
    pub(crate) text: String,
    /// The number of `R` lines.
    pub(crate) lines: usize,
    /// The rows whose result is outside the tolerance.
    pub(crate) failures: Vec<String>,
}

/// One fixture row.
struct Row<'a> {
    /// The line number in the fixture file, from 1.
    line: usize,
    /// The function name.
    function: &'a str,
    /// The arguments.
    args: Vec<&'a str>,
    /// Empty, or the kind of the expected error.
    error: &'a str,
    /// The expected value.
    value: &'a str,
    /// The size for the error limit.
    scale: &'a str,
}

/// What one call gave.
struct Outcome {
    /// The argument tokens.
    args: Vec<String>,
    /// The result numbers, empty after an error.
    results: Vec<f64>,
    /// The C status number.
    status: i32,
    /// The detail field name, or `-`.
    detail: &'static str,
    /// The error limit for one number.
    limit: f64,
}

/// The rows of the fixture file.
fn fixture_rows() -> Result<Vec<Row<'static>>, String> {
    let mut rows = Vec::new();
    for (index, text) in FIXTURES.lines().enumerate().skip(2) {
        let mut fields = text.split('\t');
        let mut next = || {
            fields
                .next()
                .ok_or_else(|| format!("line {}: short", index + 1))
        };
        let function = next()?;
        let args = next()?.split(';').collect();
        let error = next()?;
        let value = next()?;
        let scale = next()?;
        rows.push(Row {
            line: index + 1,
            function,
            args,
            error,
            value,
            scale,
        });
    }
    Ok(rows)
}

/// A number of the fixture file.
fn number(text: &str) -> Result<f64, String> {
    text.parse().map_err(|_| format!("not a number: {text}"))
}

/// A list of numbers with commas.
fn list(text: &str) -> Result<Vec<f64>, String> {
    text.split(',')
        .filter(|t| !t.is_empty())
        .map(number)
        .collect()
}

/// A count of the fixture file.
fn count(text: &str) -> Result<usize, String> {
    text.parse().map_err(|_| format!("not a count: {text}"))
}

/// Argument `i` of a row.
fn arg<'a>(row: &Row<'a>, i: usize) -> Result<&'a str, String> {
    row.args
        .get(i)
        .copied()
        .ok_or_else(|| format!("line {}: no argument {i}", row.line))
}

/// Complex numbers from a list of pairs.
fn complex_list(text: &str) -> Result<Vec<Complex<f64>>, String> {
    let parts = list(text)?;
    if parts.len() % 2 != 0 {
        return Err(format!("odd number of parts: {text}"));
    }
    Ok(parts
        .chunks_exact(2)
        .map(|c| match c {
            [re, im] => Complex::new(*re, *im),
            _ => Complex::ZERO,
        })
        .collect())
}

/// The token of a floating-point number.
fn bits(v: f64) -> String {
    format!("{:016x}", v.to_bits())
}

/// The token of an integer.
fn int(v: usize) -> String {
    format!("i{v}")
}

/// The tokens of a complex slice argument.
fn complex_slice(x: &[Complex<f64>]) -> Vec<String> {
    let mut tokens = vec![format!("n{}", x.len())];
    for v in x {
        tokens.push(bits(v.re));
        tokens.push(bits(v.im));
    }
    tokens
}

/// A list field: the items with commas, or `-`.
fn field(items: &[String]) -> String {
    if items.is_empty() {
        "-".to_owned()
    } else {
        items.join(",")
    }
}

/// The C status number and the detail field name of an error.
fn status_of(error: &Error) -> (i32, &'static str) {
    match error {
        Error::InvalidInput { name, .. } => (1, name),
        Error::Length { name, .. } => (2, name),
        Error::Overflow { .. } => (3, "-"),
        _ => (5, "-"),
    }
}

/// The outcome of a call that wrote `out`.
fn finish(args: Vec<String>, out: Vec<f64>, result: Result<(), Error>, limit: f64) -> Outcome {
    match result {
        Ok(()) => Outcome {
            args,
            results: out,
            status: 0,
            detail: "-",
            limit,
        },
        Err(e) => {
            let (status, detail) = status_of(&e);
            Outcome {
                args,
                results: Vec::new(),
                status,
                detail,
                limit,
            }
        }
    }
}

/// The parts of a complex slice.
fn parts(v: &[Complex<f64>]) -> Vec<f64> {
    v.iter().flat_map(|c| [c.re, c.im]).collect()
}

/// A size as a floating-point number, for an error limit.
fn size(n: usize) -> Result<f64, String> {
    u32::try_from(n)
        .map(f64::from)
        .map_err(|_| "size too big".to_owned())
}

/// Runs `czt`.
fn run_czt(row: &Row<'_>) -> Result<Outcome, String> {
    let (start, step) = (number(arg(row, 0)?)?, number(arg(row, 1)?)?);
    let m = count(arg(row, 2)?)?;
    let x = complex_list(arg(row, 3)?)?;
    let mut args = vec![bits(start), bits(step), int(m)];
    args.extend(complex_slice(&x));
    let mut out = vec![Complex::ZERO; m];
    let len = czt_scratch_len(x.len(), m).ok_or("scratch length")?;
    let mut scratch = vec![Complex::ZERO; len];
    let result = czt(&x, start, step, &mut out, &mut scratch);
    let limit = 16.0 * (size(x.len())? + 1.0) * f64::EPSILON * number(row.scale)?;
    Ok(finish(args, parts(&out), result, limit))
}

/// Runs `czt_spiral`.
fn run_spiral(row: &Row<'_>) -> Result<Outcome, String> {
    let mut v = [0.0; 4];
    for (i, slot) in v.iter_mut().enumerate() {
        *slot = number(arg(row, i)?)?;
    }
    let [a_re, a_im, w_re, w_im] = v;
    let m = count(arg(row, 4)?)?;
    let x = complex_list(arg(row, 5)?)?;
    let mut args = vec![bits(a_re), bits(a_im), bits(w_re), bits(w_im), int(m)];
    args.extend(complex_slice(&x));
    let mut out = vec![Complex::ZERO; m];
    let mut scratch = vec![Complex::ZERO; m];
    let result = czt_spiral(
        &x,
        Complex::new(a_re, a_im),
        Complex::new(w_re, w_im),
        &mut out,
        &mut scratch,
    );
    let length = size(x.len() * (m + 1))?;
    let limit = 16.0 * length * f64::EPSILON * number(row.scale)?;
    Ok(finish(args, parts(&out), result, limit))
}

/// Runs `zoom_fft`.
fn run_zoom(row: &Row<'_>) -> Result<Outcome, String> {
    let (low, high, rate) = (
        number(arg(row, 0)?)?,
        number(arg(row, 1)?)?,
        number(arg(row, 2)?)?,
    );
    let m = count(arg(row, 3)?)?;
    let last = arg(row, 4)? == "1";
    let x: Vec<f64> = list(arg(row, 5)?)?
        .chunks(2)
        .filter_map(|c| c.first().copied())
        .collect();
    let mut args = vec![
        bits(low),
        bits(high),
        bits(rate),
        int(m),
        int(usize::from(last)),
    ];
    args.push(format!("n{}", x.len()));
    args.extend(x.iter().map(|v| bits(*v)));
    let mut out = vec![Complex::ZERO; m];
    let len = czt_scratch_len(x.len(), m).ok_or("scratch length")?;
    let mut scratch = vec![Complex::ZERO; x.len() + len];
    let result = zoom_fft(&x, low, high, rate, last, &mut out, &mut scratch);
    let limit = 32.0 * (size(x.len())? + 1.0) * f64::EPSILON * number(row.scale)?;
    Ok(finish(args, parts(&out), result, limit))
}

/// Runs `band_frequencies`.
fn run_band(row: &Row<'_>) -> Result<Outcome, String> {
    let (low, high) = (number(arg(row, 0)?)?, number(arg(row, 1)?)?);
    let m = count(arg(row, 2)?)?;
    let last = arg(row, 3)? == "1";
    let args = vec![bits(low), bits(high), int(m), int(usize::from(last))];
    let mut out = vec![0.0; m];
    let result = band_frequencies(low, high, last, &mut out);
    Ok(finish(args, out, result, 4.0 * f64::EPSILON * high))
}

/// Writes every `R` line and the `END` line, and checks the results.
pub(crate) fn render() -> Result<Report, String> {
    let rows = fixture_rows()?;
    let names: BTreeSet<&str> = rows.iter().map(|r| r.function).collect();
    let mut report = Report {
        text: String::new(),
        lines: 0,
        failures: Vec::new(),
    };
    for row in &rows {
        let name = format!("{}:{}", row.function, row.line);
        if EXCEPTIONS.iter().any(|(listed, _)| *listed == name) {
            continue;
        }
        let number_of = names.iter().position(|n| *n == row.function).unwrap_or(0);
        let outcome = match row.function {
            "czt" => run_czt(row)?,
            "czt_spiral" => run_spiral(row)?,
            "zoom_fft" => run_zoom(row)?,
            "band_frequencies" => run_band(row)?,
            other => return Err(format!("line {}: no function {other}", row.line)),
        };
        let want = list(row.value)?;
        let agrees = outcome.results.len() == want.len()
            && outcome
                .results
                .iter()
                .zip(&want)
                .all(|(got, w)| (got - w).abs() <= outcome.limit);
        let expected_ok = row.error.is_empty();
        if (outcome.status == 0) != expected_ok || (expected_ok && !agrees) {
            report.failures.push(name.clone());
        }
        let results: Vec<String> = outcome.results.iter().map(|v| bits(*v)).collect();
        writeln!(
            report.text,
            "R\tf64\t{number_of}\t{name}\t{}\t{}\t{}\t{}",
            field(&outcome.args),
            field(&results),
            outcome.status,
            outcome.detail,
        )
        .map_err(|e| e.to_string())?;
        report.lines += 1;
    }
    writeln!(report.text, "END {}", report.lines).map_err(|e| e.to_string())?;
    Ok(report)
}

/// Prints the results. The status is a failure when a result is outside the tolerance.
pub(crate) fn main() -> ExitCode {
    match render() {
        Ok(report) => {
            if std::io::stdout()
                .lock()
                .write_all(report.text.as_bytes())
                .is_err()
            {
                return ExitCode::FAILURE;
            }
            if report.failures.is_empty() {
                return ExitCode::SUCCESS;
            }
            let message = format!("outside the tolerance: {}\n", report.failures.join(" "));
            let _ = std::io::stderr().write_all(message.as_bytes());
            ExitCode::FAILURE
        }
        Err(message) => {
            let _ = std::io::stderr().write_all(format!("{message}\n").as_bytes());
            ExitCode::FAILURE
        }
    }
}
