# Perl library of ricemath-czt

**Languages:** [Rust](https://github.com/ricemath/ricemath-czt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-czt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-czt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-czt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-czt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-czt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-czt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-czt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-czt/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-czt/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-czt/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-czt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-czt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-czt/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#vb)

The Perl module `Math::RiceMath::Czt` (directory `perl/`) calls the C library of `ricemath-czt`.
It finds which frequencies a sampled signal contains, on a band or a spiral that you choose.
For plain-words explanations of each function, see [docs/pages/functions.md](pages/functions.md).
You can use it to look at a narrow band of a long recording, to read the exact frequency of a tone,
and to find how large the uncertainty of each spectrum value is.

## Install

The module is not on CPAN. Build it from this repository.

1. Build the C library: `cargo build --release -p ricemath-czt-capi`.
2. Install the Perl module `FFI::Platypus` (version 2.00 or later). Tests also need `Test2::V0`.
3. Set `RICEMATH_CZT_LIB` to the path of `libricemath_czt_capi.so` (or `.dylib`, or `.dll`).
   When you do not set it, the module looks in `target/release/` of the repository.
4. Run your script with `perl -Iperl/lib your_script.pl`.

## Quick start

This script has five calls and one error. Run it with `perl -Iperl/lib perl/examples/example.pl`.

```perl
package main;

use strict;
use warnings;
use Math::RiceMath::Czt qw(czt_direct czt dtft_band czt_spiral band_frequencies);

# Print the name of the call and its numbers.
sub show {
    my ( $name, $format, @items ) = @_;
    print "$name: ", join( q{ }, map { sprintf $format, $_ } @items ), "\n";
    return;
}

sub magnitude {
    my ($z) = @_;
    return sqrt( $z->[0]**2 + $z->[1]**2 );
}

my @ones    = map { [ 1, 0 ] } 1 .. 4;
my @impulse = ( [ 1, 0 ], [ 0, 0 ], [ 0, 0 ], [ 0, 0 ] );

show( 'czt_direct', '%.3f', map { magnitude($_) } @{ czt_direct( \@ones, 0, 0.25, 4 ) } );
show( 'czt',        '%.3f', map { magnitude($_) } @{ czt( \@ones, 0, 0.25, 4 ) } );
show( 'dtft_band',  '%.3f', map { magnitude($_) } @{ dtft_band( \@impulse, 0, 0.25, 4 ) } );
show( 'czt_spiral', '%.3f',
    map { magnitude($_) } @{ czt_spiral( \@ones, [ 1, 0 ], [ 1, 0 ], 3 ) } );
show( 'band_frequencies', '%.2f', @{ band_frequencies( 0, 1, 1, 5 ) } );

# A step outside -1..1 is refused by the C library.
my $ok = eval { czt_direct( \@ones, 0, 2, 4 ); 1 };
if ( !$ok && ref $@ && $@->isa('Math::RiceMath::Czt::Error') ) {
    print 'error: ', ref $@, q{ }, $@->kind_name, "\n";
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
czt_direct: 4.000 0.000 0.000 0.000
czt: 4.000 0.000 0.000 0.000
dtft_band: 1.000 1.000 1.000 1.000
czt_spiral: 4.000 4.000 4.000
band_frequencies: 0.00 0.25 0.50 0.75 1.00
error: Math::RiceMath::Czt::Error::InvalidInput invalid_input
```

## Functions

A complex number is an array ref `[re, im]`. A variance is a hash ref with the keys `re`, `im` and `cov`.
The last argument `m` of a function is the count of output items. The module makes the scratch space.
Each function has a twin with the suffix `_f32` that works on single precision numbers.

| Function | Single precision twin | Result |
|---|---|---|
| `czt_direct` | `czt_direct_f32` | array ref of complex numbers |
| `czt_scratch_len` | `czt_scratch_len_f32` | integer |
| `czt` | `czt_f32` | array ref of complex numbers |
| `czt_batch` | `czt_batch_f32` | array ref of complex numbers |
| `frft` | `frft_f32` | array ref of complex numbers |
| `frft_inverse` | `frft_inverse_f32` | array ref of complex numbers |
| `dtft_band` | `dtft_band_f32` | array ref of complex numbers |
| `czt_spiral` | `czt_spiral_f32` | array ref of complex numbers |
| `band_frequencies` | `band_frequencies_f32` | array ref of numbers |
| `zoom_fft` | `zoom_fft_f32` | array ref of complex numbers |
| `czt_u` | `czt_u_f32` | hash ref `out`, `variance` |
| `frft_u` | `frft_u_f32` | hash ref `out`, `variance` |
| `dtft_band_u` | `dtft_band_u_f32` | hash ref `out`, `variance` |
| `dtft_band_real` | `dtft_band_real_f32` | array ref of complex numbers |
| `dtft_band_real_u` | `dtft_band_real_u_f32` | hash ref `out`, `variance` |

`dtft_band_real` and `dtft_band_real_u` have no replay test: the fixture file has no row for them. The Perl coverage test (`perl/t/30-coverage.t`) is their proof that the functions exist.
| `zoom_fft_u` | `zoom_fft_u_f32` | hash ref `out`, `variance` |
| `amplitude_phase_u` | `amplitude_phase_u_f32` | hash ref `amplitude`, `phase` |

### `czt_direct`

**In plain words:** Finds the spectrum with the defining sum. Use it for short inputs.

**Call:** `czt_direct($x, $start, $step, $m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of `[re, im]` | signal units | The samples | Not empty; finite |
| `start` | number | cycles for each sample | First frequency | -1 to 1 |
| `step` | number | cycles for each sample | Distance of frequencies | -1 to 1 |
| `m` | integer | count | Number of outputs | 0 or more |

**Result:** An array ref of `m` complex numbers.

**Errors:** `Length` when `x` is empty. `InvalidInput` when a number is not finite or `start` or `step` is outside -1 to 1. Fix: give a valid input.

**Example:**

```perl
use Math::RiceMath::Czt qw(czt_direct);
my $out = czt_direct( [ [ 1, 0 ], [ 1, 0 ] ], 0, 0.5, 2 );
print scalar @{$out}, " $out->[0][0]\n";
```

```text
2 2
```

**Method:** `out[k] = sum over n of x[n] e^(-2 pi i n (start + k step))`.

### `czt_scratch_len`

**In plain words:** Tells how much scratch space `czt` needs.

**Call:** `czt_scratch_len($n, $m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | integer | count | Input length | 1 or more |
| `m` | integer | count | Output count | 1 or more |

**Result:** An integer: the count of complex items.

**Errors:** `InvalidInput` for a zero count; `Overflow` when the size does not fit. Fix: use smaller counts.

**Example:**

```perl
use Math::RiceMath::Czt qw(czt_scratch_len);
print czt_scratch_len( 4, 4 ) > 0 ? "positive\n" : "zero\n";
```

```text
positive
```

**Method:** The size of the buffers of Bluestein's method for the next power of two.

### `czt`

**In plain words:** Finds the same spectrum as `czt_direct`, and it is fast for long inputs.

**Call:** `czt($x, $start, $step, $m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of `[re, im]` | signal units | The samples | Not empty; finite |
| `start` | number | cycles for each sample | First frequency | -1 to 1 |
| `step` | number | cycles for each sample | Distance of frequencies | -1 to 1 |
| `m` | integer | count | Number of outputs | 1 or more |

**Result:** An array ref of `m` complex numbers.

**Errors:** `Length`, `InvalidInput` and `Overflow`, as for `czt_direct`. Fix: give a valid input.

**Example:**

```perl
use Math::RiceMath::Czt qw(czt);
my $out = czt( [ [ 1, 0 ], [ 1, 0 ], [ 1, 0 ], [ 1, 0 ] ], 0, 0.25, 4 );
printf "%d %.3f\n", scalar @{$out}, $out->[0][0];
```

```text
4 4.000
```

**Method:** Bluestein's method with a fast Fourier transform.

### `czt_batch`

**In plain words:** Transforms many signals of the same length in one call.

**Call:** `czt_batch($x, $n, $start, $step, $m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of `[re, im]` | signal units | All rows, one after the other | Length is a multiple of `n` |
| `n` | integer | count | Length of one row | 1 or more |
| `start` | number | cycles for each sample | First frequency | -1 to 1 |
| `step` | number | cycles for each sample | Distance of frequencies | -1 to 1 |
| `m` | integer | count | Number of outputs | 1 or more |

**Result:** An array ref of complex numbers, `m` for each row.

**Errors:** `Length` when the length of `x` does not fit `n`. `InvalidInput` for a bad number. Fix: give rows of the same length.

**Example:**

```perl
use Math::RiceMath::Czt qw(czt_batch);
my $out = czt_batch( [ ( [ 1, 0 ] ) x 4 ], 4, 0, 0.25, 4 );
print scalar @{$out}, "\n";
```

```text
4
```

**Method:** One call of `czt` for each row, with shared scratch space.

### `frft`

**In plain words:** Finds the usual discrete Fourier transform, or a fraction of it.

**Call:** `frft($x, $alpha, $m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of `[re, im]` | signal units | The samples | Not empty; finite |
| `alpha` | number | cycles | Fraction of the transform | Finite |
| `m` | integer | count | Number of outputs | 1 or more |

**Result:** An array ref of `m` complex numbers.

**Errors:** `Length`, `InvalidInput`. Fix: give a valid input.

**Example:**

```perl
use Math::RiceMath::Czt qw(frft);
my $out = frft( [ [ 1, 0 ], [ 0, 0 ], [ 0, 0 ], [ 0, 0 ] ], 1, 4 );
print scalar @{$out}, "\n";
```

```text
4
```

**Method:** The chirp z-transform with `step = alpha / n`.

### `frft_inverse`

**In plain words:** Undoes a Fourier transform. The output has the length of the input.

**Call:** `frft_inverse($x)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of `[re, im]` | signal units | The spectrum | Not empty; finite |

**Result:** An array ref of complex numbers, as many as `x`.

**Errors:** `Length`, `InvalidInput`. Fix: give a valid input.

**Example:**

```perl
use Math::RiceMath::Czt qw(frft_inverse);
my $out = frft_inverse( [ ( [ 1, 0 ] ) x 4 ] );
print scalar @{$out}, "\n";
```

```text
4
```

**Method:** The conjugate transform divided by the length.

### `dtft_band`

**In plain words:** Finds the spectrum of a sampled signal on a band in cycles for each sample.

**Call:** `dtft_band($x, $start, $step, $m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of `[re, im]` | signal units | The samples | Not empty; finite |
| `start` | number | cycles for each sample | First frequency | -1 to 1 |
| `step` | number | cycles for each sample | Distance of frequencies | -1 to 1 |
| `m` | integer | count | Number of outputs | 1 or more |

**Result:** An array ref of `m` complex numbers.

**Errors:** `Length`, `InvalidInput`. Fix: give a valid input.

**Example:**

```perl
use Math::RiceMath::Czt qw(dtft_band);
my $out = dtft_band( [ [ 1, 0 ], [ 0, 0 ], [ 0, 0 ], [ 0, 0 ] ], 0, 0.25, 4 );
printf "%.3f\n", $out->[1][0];
```

```text
1.000
```

**Method:** The sampled discrete-time Fourier transform, by `czt`.

### `czt_spiral`

**In plain words:** Finds the signal at points on a spiral in the complex plane.

**Call:** `czt_spiral($x, $a, $w, $m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of `[re, im]` | signal units | The samples | Not empty; finite |
| `a` | `[re, im]` | none | First point | Not zero |
| `w` | `[re, im]` | none | Ratio of two points | Not zero |
| `m` | integer | count | Number of outputs | 1 or more |

**Result:** An array ref of `m` complex numbers.

**Errors:** `Length`, `InvalidInput`. Fix: give a valid input.

**Example:**

```perl
use Math::RiceMath::Czt qw(czt_spiral);
my $out = czt_spiral( [ ( [ 1, 0 ] ) x 4 ], [ 1, 0 ], [ 1, 0 ], 3 );
printf "%d %.3f\n", scalar @{$out}, $out->[0][0];
```

```text
3 4.000
```

**Method:** `out[k] = sum over n of x[n] (a w^k)^(-n)`.

### `band_frequencies`

**In plain words:** Gives the frequency of each point of a band.

**Call:** `band_frequencies($low, $high, $include_high, $m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `low` | number | hertz | Start of the band | Finite |
| `high` | number | hertz | End of the band | Finite |
| `include_high` | flag | none | True: the last point is `high` | 0 or 1 |
| `m` | integer | count | Number of points | 1 or more |

**Result:** An array ref of `m` numbers.

**Errors:** `InvalidInput` for a number that is not finite. Fix: give finite numbers.

**Example:**

```perl
use Math::RiceMath::Czt qw(band_frequencies);
print join( q{ }, @{ band_frequencies( 0, 1, 1, 5 ) } ), "\n";
```

```text
0 0.25 0.5 0.75 1
```

**Method:** `out[k] = low + (high - low) k / d`, with `d = m - 1` if `include_high`, else `d = m`.

### `zoom_fft`

**In plain words:** Looks at one band of a real signal, in hertz.

**Call:** `zoom_fft($x, $low, $high, $rate, $include_high, $m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of numbers | signal units | Real samples | Not empty; finite |
| `low` | number | hertz | Start of the band | Finite |
| `high` | number | hertz | End of the band | Finite |
| `rate` | number | hertz | Sample rate | More than 0 |
| `include_high` | flag | none | True: the last point is `high` | 0 or 1 |
| `m` | integer | count | Number of points | 1 or more |

**Result:** An array ref of `m` complex numbers.

**Errors:** `Length`, `InvalidInput`. Fix: give a valid input.

**Example:**

```perl
use Math::RiceMath::Czt qw(zoom_fft);
my $out = zoom_fft( [ 1, 1, 1, 1 ], 0, 1, 4, 0, 4 );
print scalar @{$out}, "\n";
```

```text
4
```

**Method:** `czt` with `start = low / rate` and `step = (high - low) / (rate d)`.

### `czt_u`

**In plain words:** Finds the spectrum and the uncertainty of each value.

**Call:** `czt_u($x, $std_dev, $start, $step, $m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of `[re, im]` | signal units | The samples | Not empty; finite |
| `std_dev` | array ref of `[re, im]` | signal units | Standard deviation of each sample | Same length as `x`; 0 or more |
| `start` | number | cycles for each sample | First frequency | -1 to 1 |
| `step` | number | cycles for each sample | Distance of frequencies | -1 to 1 |
| `m` | integer | count | Number of outputs | 1 or more |

**Result:** A hash ref: `out` (complex numbers) and `variance` (hash refs `re`, `im`, `cov`).

**Errors:** `Length` when `std_dev` and `x` differ in length. `InvalidInput` for a bad number. Fix: give a valid input.

**Example:**

```perl
use Math::RiceMath::Czt qw(czt_u);
my $x = [ ( [ 1, 0 ] ) x 4 ];
my $s = [ ( [ 0, 0 ] ) x 4 ];
my $r = czt_u( $x, $s, 0, 0.25, 4 );
print join( q{,}, sort keys %{$r} ), "\n";
```

```text
out,variance
```

**Method:** The sums of `czt`, with the squares of the weights for the variances.

### `frft_u`

**In plain words:** `frft` with the uncertainty of each value.

**Call:** `frft_u($x, $std_dev, $alpha, $m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of `[re, im]` | signal units | The samples | Not empty; finite |
| `std_dev` | array ref of `[re, im]` | signal units | Standard deviation of each sample | Same length as `x` |
| `alpha` | number | cycles | Fraction of the transform | Finite |
| `m` | integer | count | Number of outputs | 1 or more |

**Result:** A hash ref: `out` and `variance`.

**Errors:** `Length`, `InvalidInput`. Fix: give a valid input.

**Example:**

```perl
use Math::RiceMath::Czt qw(frft_u);
my $x = [ ( [ 1, 0 ] ) x 4 ];
my $s = [ ( [ 0, 0 ] ) x 4 ];
my $r = frft_u( $x, $s, 1, 4 );
print scalar @{ $r->{out} }, "\n";
```

```text
4
```

**Method:** As `frft`, with the variance rule of `czt_u`.

### `dtft_band_u`

**In plain words:** `dtft_band` with the uncertainty of each value.

**Call:** `dtft_band_u($x, $std_dev, $start, $step, $m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of `[re, im]` | signal units | The samples | Not empty; finite |
| `std_dev` | array ref of `[re, im]` | signal units | Standard deviation of each sample | Same length as `x` |
| `start` | number | cycles for each sample | First frequency | -1 to 1 |
| `step` | number | cycles for each sample | Distance of frequencies | -1 to 1 |
| `m` | integer | count | Number of outputs | 1 or more |

**Result:** A hash ref: `out` and `variance`.

**Errors:** `Length`, `InvalidInput`. Fix: give a valid input.

**Example:**

```perl
use Math::RiceMath::Czt qw(dtft_band_u);
my $x = [ ( [ 1, 0 ] ) x 4 ];
my $s = [ ( [ 0, 0 ] ) x 4 ];
my $r = dtft_band_u( $x, $s, 0, 0.25, 4 );
print scalar @{ $r->{variance} }, "\n";
```

```text
4
```

**Method:** As `dtft_band`, with the variance rule of `czt_u`.

### `zoom_fft_u`

**In plain words:** `zoom_fft` with the uncertainty of each value.

**Call:** `zoom_fft_u($x, $std_dev, $low, $high, $rate, $include_high, $m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of numbers | signal units | Real samples | Not empty; finite |
| `std_dev` | array ref of numbers | signal units | Standard deviation of each sample | Same length as `x` |
| `low` | number | hertz | Start of the band | Finite |
| `high` | number | hertz | End of the band | Finite |
| `rate` | number | hertz | Sample rate | More than 0 |
| `include_high` | flag | none | True: the last point is `high` | 0 or 1 |
| `m` | integer | count | Number of points | 1 or more |

**Result:** A hash ref: `out` and `variance`.

**Errors:** `Length`, `InvalidInput`. Fix: give a valid input.

**Example:**

```perl
use Math::RiceMath::Czt qw(zoom_fft_u);
my $r = zoom_fft_u( [ 1, 1, 1, 1 ], [ 0, 0, 0, 0 ], 0, 1, 4, 0, 4 );
print scalar @{ $r->{out} }, "\n";
```

```text
4
```

**Method:** As `zoom_fft`, with the variance rule of `czt_u`.

### `amplitude_phase_u`

**In plain words:** Turns one complex value with its variance into an amplitude and a phase with uncertainties.

**Call:** `amplitude_phase_u($value, $variance)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `[re, im]` | signal units | The value | Finite |
| `variance` | hash ref `re`, `im`, `cov` | signal units squared | Its variance | Not negative |

**Result:** A hash ref with the keys `amplitude` and `phase`.

**Errors:** `InvalidInput` for a bad number. Fix: give a valid input.

**Example:**

```perl
use Math::RiceMath::Czt qw(amplitude_phase_u);
my $r = amplitude_phase_u( [ 3, 4 ], { re => 0, im => 0, cov => 0 } );
print join( q{,}, sort keys %{$r} ), "\n";
```

```text
amplitude,phase
```

**Method:** First-order propagation of the variance to the amplitude and the phase.

## Errors

A call that the C library refuses throws a subclass of `Math::RiceMath::Czt::Error`. Catch it with `eval` and `->isa`.

| Exception | Cause | Fix |
|---|---|---|
| `Math::RiceMath::Czt::Error::InvalidInput` | A number is not finite or is out of range | Give a valid number |
| `Math::RiceMath::Czt::Error::Length` | A length is zero or two lengths differ | Give lengths that fit |
| `Math::RiceMath::Czt::Error::Overflow` | A size does not fit | Use smaller counts |
| `Math::RiceMath::Czt::Error::NullPointer` | The C library got a null pointer | Report a fault |
| `Math::RiceMath::Czt::Error::Internal` | An internal fault | Report a fault |
| `Math::RiceMath::Czt::Error::LibraryNotFound` | The C library is missing | Set `RICEMATH_CZT_LIB` |

An error object has the methods `status`, `kind`, `kind_name`, `field`, `reason` and `position`.

## Number types

Each function works on double precision numbers. The twin with `_f32` works on single precision numbers.
A Perl number is a double. The `_f32` call converts it to single precision for the C library.

## Accuracy

The results follow the Rust core. The tests replay every fixture row and compare the bits, the status codes and the detail fields.

## Release notes

The module is at version 0.1.0 and is not on CPAN.

## Help

Open an issue in the repository. For a plain-words guide to each function, see [docs/pages/functions.md](pages/functions.md).

## Technical notes

- The module uses `FFI::Platypus` to call `capi/`; it has no other runtime dependency.
- The gate runs `perl -c` and `podchecker`, `perlcritic` at severity 3 with `perl/.perlcriticrc`, `perltidy` with `perl/.perltidyrc`, and `prove -r perl/t`.
- A lint exception is only written as `## no critic (Policy::Name) -- reason`.
- `perl/t/20-docs.t` runs the example and compares its output with the block after the marker. `perl/t/21-dist.t` builds the dist in a temporary copy.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
