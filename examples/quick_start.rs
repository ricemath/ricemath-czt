//! The program of the quick start in README.md.
use ricemath_czt::{Complex, czt_direct};
use std::io::Write;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let x = [Complex::new(1.0_f64, 0.0), Complex::new(1.0, 0.0)];
    let mut out = [Complex::new(0.0, 0.0); 2];
    czt_direct(&x, 0.0, 0.5, &mut out)?;
    let mut stdout = std::io::stdout();
    writeln!(stdout, "out[0] = {:.3}", out[0].re)?;
    writeln!(stdout, "out[1] is zero: {}", out[1].re.abs() < 1e-12)?;
    Ok(())
}
