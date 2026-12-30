//! The programs of docs/guide/numbers-with-an-uncertainty.md.
use ricemath_czt::{Complex, Variance, amplitude_phase_u, czt, czt_scratch_len, czt_u};
use std::io::Write;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut stdout = std::io::stdout();
    // guide:start
    let x = [Complex::new(2.0_f64, 0.0), Complex::new(1.0, 0.0)];
    let size = czt_scratch_len(2, 2).ok_or("size overflow")?;
    let mut plain = [Complex::ZERO; 2];
    czt(&x, 0.0, 0.25, &mut plain, &mut vec![Complex::ZERO; size])?;

    let std_dev = [Complex::new(0.1, 0.0)];
    let mut out = [Complex::ZERO; 2];
    let zero = Variance {
        re: 0.0,
        im: 0.0,
        cov: 0.0,
    };
    let mut var = [zero; 2];
    let mut scratch = vec![Complex::ZERO; size + 4];
    czt_u(&x, &std_dev, 0.0, 0.25, &mut out, &mut var, &mut scratch)?;
    for ((p, o), v) in plain.iter().zip(&out).zip(&var) {
        let line = format!(
            "plain {:.3}  uncertain {:.3} +- {:.3}",
            p.re,
            o.re,
            v.re.sqrt()
        );
        writeln!(stdout, "{line}")?;
    }

    let exact = [Complex::ZERO];
    czt_u(&x, &exact, 0.0, 0.25, &mut out, &mut var, &mut scratch)?;
    let [first, _] = var;
    writeln!(stdout, "std_dev 0: variance {:.3}", first.re)?;

    let value = Complex::new(0.05, 0.0);
    let noisy = Variance {
        re: 0.01,
        im: 0.01,
        cov: 0.0,
    };
    match amplitude_phase_u(value, noisy) {
        Ok((a, p)) => writeln!(stdout, "amplitude +- {a:.3}, phase +- {p:.3}")?,
        Err(e) => writeln!(stdout, "unavailable: {e}")?,
    }
    // guide:end
    Ok(())
}
