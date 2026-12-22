//! Scalar Wasm protocol. Each call owns its buffers until `release`.
//! The JavaScript module supplies the typed public API.

use core::cell::RefCell;
use ricemath_czt::{Complex, Error, Float};

#[derive(Default)]
struct Call {
    input: Vec<f64>,
    params: [f64; 6],
    output: Vec<f64>,
    error: [String; 3],
}

std::thread_local! {
    static CALL: RefCell<Call> = RefCell::new(Call::default());
}

fn overflow() -> Error {
    Error::Overflow { function: "wasm" }
}

fn collected<T>(items: impl IntoIterator<Item = T>, length: usize) -> Result<Vec<T>, Error> {
    let mut values = Vec::new();
    values.try_reserve_exact(length).map_err(|_| overflow())?;
    values.extend(items);
    Ok(values)
}

fn scratch<T: Float>(length: usize) -> Result<Vec<Complex<T>>, Error> {
    collected(core::iter::repeat_n(Complex::ZERO, length), length)
}

fn transform_scratch(n: usize, m: usize) -> Result<usize, Error> {
    if n == 0 || m == 0 {
        return Ok(0);
    }
    ricemath_czt::czt_scratch_len(n, m).ok_or_else(overflow)
}

impl Call {
    fn execute<T: Float>(&self, mode: u32, m: usize) -> Result<Vec<f64>, Error> {
        let p = self.params.map(T::from_f64);
        let [p0, p1, p2, p3, _, _] = p;
        if mode == 4 {
            let mut out = Vec::new();
            out.try_reserve_exact(m).map_err(|_| overflow())?;
            out.resize(m, T::ZERO);
            ricemath_czt::band_frequencies(p0, p1, p2 != T::ZERO, &mut out)?;
            return collected(out.into_iter().map(Float::to_f64), m);
        }
        let pairs = self.input.chunks_exact(2).map(|v| {
            let mut pair = v.iter().copied().map(T::from_f64);
            Complex::new(
                pair.next().unwrap_or(T::ZERO),
                pair.next().unwrap_or(T::ZERO),
            )
        });
        let x = collected(pairs, self.input.len() / 2)?;
        let mut out = scratch::<T>(m)?;
        match mode {
            0 => ricemath_czt::czt_direct(&x, p0, p1, &mut out)?,
            1 => {
                let len = transform_scratch(x.len(), m)?;
                ricemath_czt::czt(&x, p0, p1, &mut out, &mut scratch(len)?)?;
            }
            2 => ricemath_czt::czt_spiral(
                &x,
                Complex::new(p0, p1),
                Complex::new(p2, p3),
                &mut out,
                &mut scratch(m)?,
            )?,
            3 => {
                let real = collected(
                    self.input.iter().copied().map(T::from_f64),
                    self.input.len(),
                )?;
                let len = transform_scratch(real.len(), m)?
                    .checked_add(real.len())
                    .ok_or_else(overflow)?;
                ricemath_czt::zoom_fft(
                    &real,
                    p0,
                    p1,
                    p2,
                    p3 != T::ZERO,
                    &mut out,
                    &mut scratch(len)?,
                )?;
            }
            _ => {
                return Err(Error::InvalidInput {
                    name: "mode",
                    reason: "unknown function",
                });
            }
        }
        collected(
            out.into_iter().flat_map(|v| [v.re.to_f64(), v.im.to_f64()]),
            m.checked_mul(2).ok_or_else(overflow)?,
        )
    }

    fn fail(&mut self, error: Error) {
        let (kind, name) = match error {
            Error::InvalidInput { name, .. } => ("InvalidInput", name),
            Error::Length { name, .. } => ("Length", name),
            Error::Overflow { function } => ("Overflow", function),
            _ => ("Internal", "call"),
        };
        self.error = [kind.to_owned(), name.to_owned(), error.to_string()];
    }
}

/// Drop all buffers and error text. The JavaScript wrapper calls this in `finally`.
#[unsafe(no_mangle)]
extern "C" fn release() {
    CALL.with(|call| *call.borrow_mut() = Call::default());
}

/// Append one input component. Return zero if memory is not available.
#[unsafe(no_mangle)]
extern "C" fn push(value: f64) -> u32 {
    CALL.with(|call| {
        let mut call = call.borrow_mut();
        if call.input.try_reserve(1).is_err() {
            call.fail(overflow());
            return 0;
        }
        call.input.push(value);
        1
    })
}

/// Set one scalar parameter. An index outside the parameter array has no effect.
#[unsafe(no_mangle)]
extern "C" fn parameter(index: usize, value: f64) {
    CALL.with(|call| {
        if let Some(slot) = call.borrow_mut().params.get_mut(index) {
            *slot = value;
        }
    });
}

/// Run one function. Zero is success. Any other result has error text.
#[unsafe(no_mangle)]
extern "C" fn run(mode: u32, precision: u32, length: usize) -> u32 {
    CALL.with(|call| {
        let mut call = call.borrow_mut();
        let result = if precision == 32 {
            call.execute::<f32>(mode, length)
        } else {
            call.execute::<f64>(mode, length)
        };
        match result {
            Ok(output) => {
                call.output = output;
                0
            }
            Err(error) => {
                call.fail(error);
                1
            }
        }
    })
}

/// Read one output component. An index outside the output gives NaN.
#[unsafe(no_mangle)]
extern "C" fn output(index: usize) -> f64 {
    CALL.with(|call| call.borrow().output.get(index).copied().unwrap_or(f64::NAN))
}

/// Read one error byte. Fields are kind, argument and reason. Zero ends the text.
#[unsafe(no_mangle)]
extern "C" fn error_byte(field: usize, index: usize) -> u32 {
    CALL.with(|call| {
        call.borrow()
            .error
            .get(field)
            .and_then(|s| s.as_bytes().get(index))
            .map_or(0, |b| u32::from(*b))
    })
}

/// Return the scratch count, or -1 when the count does not fit in Wasm32.
#[unsafe(no_mangle)]
extern "C" fn scratch_len(n: usize, m: usize) -> i64 {
    ricemath_czt::czt_scratch_len(n, m)
        .and_then(|n| i64::try_from(n).ok())
        .unwrap_or(-1)
}

/// Count retained buffer slots. This lets tests check release on success and error.
#[unsafe(no_mangle)]
extern "C" fn retained() -> usize {
    CALL.with(|call| {
        let call = call.borrow();
        call.error.iter().fold(
            call.input.capacity().saturating_add(call.output.capacity()),
            |sum, s| sum.saturating_add(s.capacity()),
        )
    })
}

#[cfg(test)]
mod tests;
