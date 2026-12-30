//! The programs of docs/pages/examples.md.
use ricemath_czt::{Complex, band_frequencies, czt_scratch_len, dtft_band, zoom_fft};
use std::io::Write;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut stdout = std::io::stdout();
    // example:start 1
    // A vibration sensor gives 64 readings at 400 samples per second.
    // The machine turns at 50 Hz. Zoom into 45 to 55 Hz with 11 points.
    let rate = 400.0_f64;
    let x: Vec<f64> = (0..64)
        .map(|i| (2.0 * core::f64::consts::PI * 50.0 * f64::from(i) / rate).sin())
        .collect();
    let mut out = [Complex::ZERO; 11];
    let mut scratch =
        vec![Complex::ZERO; czt_scratch_len(x.len(), out.len()).ok_or("size")? + x.len()];
    zoom_fft(&x, 45.0, 55.0, rate, true, &mut out, &mut scratch)?;
    let mut freq = [0.0_f64; 11];
    band_frequencies(45.0, 55.0, true, &mut freq)?;
    let mut best = (0.0_f64, 0.0_f64);
    for (f, v) in freq.iter().zip(&out) {
        let size = v.re.hypot(v.im);
        if size > best.1 {
            best = (*f, size);
        }
    }
    writeln!(stdout, "strongest line: {:.1} Hz", best.0)?;
    // example:end 1
    // example:start 2
    // A mains voltage of 2 V peak at 50 Hz is read 100 times at 1000 samples per second.
    // That is 5 whole cycles. One point of the spectrum at 0.05 cycles per sample
    // (50 Hz) gives the amplitude: twice the size of the value, divided by 100.
    let volts: Vec<f64> = (0..100)
        .map(|i| 2.0 * (2.0 * core::f64::consts::PI * 0.05 * f64::from(i)).sin())
        .collect();
    let mut one = [Complex::ZERO; 1];
    let mut work =
        vec![Complex::ZERO; czt_scratch_len(volts.len(), 1).ok_or("size")? + volts.len()];
    dtft_band(&volts, 0.05, 0.01, &mut one, &mut work)?;
    let amplitude = 2.0 * one.iter().map(|v| v.re.hypot(v.im)).sum::<f64>() / 100.0;
    writeln!(stdout, "mains amplitude: {amplitude:.3} V")?;
    // example:end 2
    // example:start 3
    // An audio test zooms into 100 to 200 Hz. The band has 5 points and
    // does not include 200 Hz. The list shows the frequency of each point.
    let mut bins = [0.0_f64; 5];
    band_frequencies(100.0, 200.0, false, &mut bins)?;
    for (k, f) in bins.iter().enumerate() {
        writeln!(stdout, "point {k}: {f:.1} Hz")?;
    }
    // example:end 3
    Ok(())
}
