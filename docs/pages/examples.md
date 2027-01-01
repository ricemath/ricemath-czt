# Examples from daily work

**Languages:** [Rust](https://github.com/ricemath/ricemath-czt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-czt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-czt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-czt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-czt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-czt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-czt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-czt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-czt/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-czt/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-czt/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-czt/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-czt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-czt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-czt/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-czt/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-czt/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-czt/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-czt/blob/main/blood/README.md)

Each example is a real program in `examples/daily_examples.rs`. The gate runs the program and compares its output with this page.

## 1. Find the speed of a machine

A sensor on a machine gives 64 readings. The unit of the rate is samples per second, and the unit of the band is Hz. The program zooms into the band 45 to 55 Hz with 11 points and prints the frequency of the strongest point.

```rust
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
```

Output:

```text
strongest line: 50.0 Hz
```

## 2. Measure the size of mains hum

A voltage logger reads a mains signal 100 times at 1000 samples per second. The unit of the signal is volts. The signal has 5 whole cycles, so one point of the spectrum at 0.05 cycles per sample (50 Hz) gives its size.

```rust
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
```

Output:

```text
mains amplitude: 2.000 V
```

## 3. List the frequencies of a zoom band

Before a zoom you want to know where each point sits. The unit is Hz. The program lists 5 points of the band 100 to 200 Hz, without the end point.

```rust
// An audio test zooms into 100 to 200 Hz. The band has 5 points and
// does not include 200 Hz. The list shows the frequency of each point.
let mut bins = [0.0_f64; 5];
band_frequencies(100.0, 200.0, false, &mut bins)?;
for (k, f) in bins.iter().enumerate() {
    writeln!(stdout, "point {k}: {f:.1} Hz")?;
}
```

Output:

```text
point 0: 100.0 Hz
point 1: 120.0 Hz
point 2: 140.0 Hz
point 3: 160.0 Hz
point 4: 180.0 Hz
```

## Release notes

- 0.1.0: first release. See the [changelog](https://github.com/ricemath/ricemath-czt/blob/main/CHANGELOG.md) for the list of changes.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
