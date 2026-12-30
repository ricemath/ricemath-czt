<!-- user-page -->
# Numbers with an uncertainty

Each function of this library has a plain call. You give it samples. It gives you the values of a spectrum. It says nothing about how sure those values are.

## The plain call

`czt` takes the samples `x`, a start and a step in cycles per sample, and it writes the spectrum into `out`. The first lines of the program below make this call. The result for the samples 2 and 1 is 3 at the first frequency and 2 at the second.

## Without uncertainty nothing changes

The plain call is the same as before. Its name, its arguments and its values do not change. The uncertain call is a second function with the end `_u`. Use the plain call when you do not know how sure each sample is. The uncertain call gives the same values as the plain call, and then it adds one more output: the uncertainty of each value.

## Which form this library has

This library has two forms:

- A call with one standard deviation for each input. In the Rust names, `czt_u`, `frft_u`, `dtft_band_u` and `zoom_fft_u` take a list `std_dev`. `std_dev` has one entry for all samples, or one entry for each sample.
- A separate step, `amplitude_phase_u`. It turns one value and its variance into the uncertainty of the amplitude and of the phase.

The plain functions take no uncertainty.

### What `std_dev` means

`std_dev` is the standard deviation of a sample. It is the size of the likely error of that sample, in the unit of the sample. For a complex sample, the real part of `std_dev` is the error of the real part, and the imaginary part is the error of the imaginary part. A `std_dev` of 0 means the sample is an exact number: it adds nothing to the uncertainty of any output.

Each output gets a `Variance`. It holds `re`, `im` and `cov`: the variance of the real part, the variance of the imaginary part and their covariance. A variance is the square of a standard deviation. Take the square root to get the standard deviation back.

## An example from daily work

Two readings of a sensor are 2 and 1. Each has an error of 0.1. The program makes the plain call, then the uncertain call, and prints them side by side. It also shows that `std_dev` 0 gives variance 0, and what an unavailable result looks like.

```rust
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

```

Output:

```text
plain 3.000  uncertain 3.000 +- 0.141
plain 2.000  uncertain 2.000 +- 0.100
std_dev 0: variance 0.000
unavailable: value: is zero within its uncertainty
```

The same in Go:

```go
x := []czt.Complex[float64]{czt.NewComplex(2.0, 0.0), czt.NewComplex(1.0, 0.0)}
size, _ := czt.ScratchLen(2, 2)
plain := make([]czt.Complex[float64], 2)
if err := czt.Czt(x, 0.0, 0.25, plain, make([]czt.Complex[float64], size)); err != nil {
	fmt.Println("error:", err)
	return
}

stdDev := []czt.Complex[float64]{czt.NewComplex(0.1, 0.0)}
out := make([]czt.Complex[float64], 2)
variance := make([]czt.Variance[float64], 2)
scratch := make([]czt.Complex[float64], size+4)
if err := czt.U(x, stdDev, 0.0, 0.25, out, variance, scratch); err != nil {
	fmt.Println("error:", err)
	return
}
for k := range out {
	fmt.Printf("plain %.3f  uncertain %.3f +- %.3f\n", plain[k].Re, out[k].Re, math.Sqrt(variance[k].Re))
}

exact := []czt.Complex[float64]{czt.NewComplex(0.0, 0.0)}
if err := czt.U(x, exact, 0.0, 0.25, out, variance, scratch); err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("std_dev 0: variance %.3f\n", variance[0].Re)

noisy := czt.Variance[float64]{Re: 0.01, Im: 0.01, Cov: 0.0}
if a, p, err := czt.AmplitudePhaseU(czt.NewComplex(0.05, 0.0), noisy); err != nil {
	fmt.Println("unavailable:", err)
} else {
	fmt.Printf("amplitude +- %.3f, phase +- %.3f\n", a, p)
}

```

Output:

```text
plain 3.000  uncertain 3.000 +- 0.141
plain 2.000  uncertain 2.000 +- 0.100
std_dev 0: variance 0.000
unavailable: value: is zero within its uncertainty
```

The two sample errors add as independent errors: the first output is the sum of both samples, so its error is 0.1 times the square root of 2, which is 0.141. The second output has one error of 0.1.

## Warnings and unavailable results

The library does not print warnings. It returns an error value. A bad `std_dev` (negative, not finite, or of the wrong length) gives an error that names `std_dev`, and the outputs stay unchanged. `amplitude_phase_u` gives an unavailable result when the value is zero within its uncertainty: its amplitude is not larger than the square root of the total variance. The program above shows this case in its last line. The error names `value`.

## Inputs that depend on each other

The sample components must be independent. The library does not take a covariance between samples. When your samples depend on each other, for example when they come from one common filter, the output variances are too small or too large, and this library cannot tell you by how much.

## The method

The variances of `czt_u` and the other transform functions are exact for independent samples, because the transform is linear. `amplitude_phase_u` is different. It uses first derivatives only, so it is a first-order method. It is good when the uncertainty is small against the amplitude.

## Settings: exact and measured

The settings `start`, `step`, `alpha`, `low`, `high` and `rate` are exact numbers. The library does not take an uncertainty for them. Only the samples can be uncertain. When a setting is measured, for example a sample rate, its error is not in the result.

See also the [library page](../pages/functions.md).
