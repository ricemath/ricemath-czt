# ricemath_czt for Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-czt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-czt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-czt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-czt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-czt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-czt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-czt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-czt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-czt/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-czt/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-czt/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-czt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-czt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-czt/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library finds which [frequencies](https://en.wikipedia.org/wiki/Frequency) a sampled signal contains. You choose the frequencies yourself.
You can look at a narrow band in fine detail. You can also follow a spiral in the [complex plane](https://en.wikipedia.org/wiki/Complex_plane).
It is a native Ada 2022 port of the Rust crate `ricemath-czt`. It is generic over the float type.
An error is a value that the function returns. A function never raises an exception for a bad input.

What you can do with it:

- Find the spectrum of a signal at equally spaced frequencies: `Czt`, or `Czt_Direct` for a short input.
- Zoom into one band of a real signal: `Zoom_Fft`. `Band_Frequencies` gives the frequency of each point.
- Get the usual discrete Fourier transform and its inverse: `Frft` and `Frft_Inverse`.
- Take the spectrum of real or complex samples on a band, in cycles for each sample: `Dtft_Band` and `Dtft_Band_Real`.
- Transform many signals of the same length in one call: `Czt_Batch`.
- Look at the signal at points on a spiral: `Czt_Spiral`.
- Find how much each output can vary when each sample has an uncertainty: `Czt_U`, `Frft_U`, `Dtft_Band_U`, `Dtft_Band_Real_U` and `Zoom_Fft_U`. Then use `Amplitude_Phase_U` to get an amplitude and a phase with their uncertainties.

For the plain-words explanation of each function, see [functions.md](pages/functions.md).

## Install

The crate is not in the Alire index yet. Use a copy of this repository.
Add the crate by its path. The crate name is in `ada/alire.toml`:

```sh
alr with ricemath_czt --use=<path of the copy>/ada
```

Or build with the project file in `ada/` and `gprbuild`:

```sh
gprbuild -P <path of the copy>/ada/ricemath_czt.gpr
```

Without Alire, add `with "ricemath_czt.gpr";` to your project file and set `GPR_PROJECT_PATH` to the folder `ada/`.
You need GNAT with Ada 2022 support.

## Quick start

The generic packages need the float type. Make the packages one time. Here the float type is `Long_Float`.
This is the package `Czt_Example` of `ada/examples/czt_example.ads`:

```ada
package Czt_Example is
   package Types is new Ricemath_Czt.Generic_Types (Long_Float);
   package Help is new Ricemath_Czt.Generic_Float (Long_Float);
   package Direct is new Ricemath_Czt.Generic_Direct (Long_Float, Types, Help);
   package Fast is new Ricemath_Czt.Generic_Fast (Long_Float, Types, Help);
   package Band is new
     Ricemath_Czt.Generic_Band (Long_Float, Types, Help, Fast);
   package Spiral is new
     Ricemath_Czt.Generic_Spiral (Long_Float, Types, Help);
   package Zoom is new
     Ricemath_Czt.Generic_Zoom (Long_Float, Types, Help, Fast);
   package Uncert is new
     Ricemath_Czt.Generic_Uncertainty
       (Long_Float, Types, Help, Fast, Band, Zoom);
   function Fmt (Value : Long_Float) return String;
   function Report return String;
end Czt_Example;
```

The program below does three things. It finds the spectrum of the signal 1, -1 at four frequencies.
It writes the last frequency of a band. It calls a function with a wrong input, and it prints the error.
`Fmt` writes a number with four digits after the point.

<!-- code of ada/examples/czt_example.adb -->
```ada
   function Report return String is
      LF     : constant Character := Ada.Characters.Latin_1.LF;
      Text   : String (1 .. 600);
      Last   : Natural := 0;
      Signal : constant Types.Complex_Array (0 .. 1) :=
        [(Re => 1.0, Im => 0.0), (Re => -1.0, Im => 0.0)];
      Spec   : Types.Complex_Array (0 .. 3) := [others => Types.Zero];
      Freqs  : Types.Real_Array (0 .. 4) := [others => 0.0];
      Empty  : constant Types.Complex_Array (0 .. -1) := [];
      Result : Outcome;

      procedure Add (Line : String) is
      begin
         Text (Last + 1 .. Last + Line'Length + 1) := Line & LF;
         Last := Last + Line'Length + 1;
      end Add;
   begin
      Result := Direct.Czt_Direct (Signal, 0.0, 0.0625, Spec);
      if Result.Ok then
         for K in Spec'Range loop
            Add
              ("out("
               & Ada.Strings.Fixed.Trim (Integer'Image (K), Ada.Strings.Left)
               & ") = "
               & Fmt (Spec (K).Re)
               & " "
               & Fmt (Spec (K).Im));
         end loop;
      end if;
      Result := Zoom.Band_Frequencies (0.0, 100.0, True, Freqs);
      if Result.Ok then
         Add ("last frequency = " & Fmt (Freqs (Freqs'Last)));
      end if;
      Result := Direct.Czt_Direct (Empty, 0.0, 0.0625, Spec);
      if not Result.Ok then
         Add ("error: " & Message (Result.Failure));
      end if;
      return Text (1 .. Last);
   end Report;
```

The program `ada/examples/example.adb` prints the text of `Report`. The output is:

<!-- expected output of ada/examples/czt_example.adb -->
```text
out(0) = 0.0000 0.0000
out(1) = 0.0761 0.3827
out(2) = 0.2929 0.7071
out(3) = 0.6173 0.9239
last frequency = 100.0000
error: x: length 0, expected 1
```

An AUnit test compares the code and the output of this section with the files in `ada/examples/`. If one line is different, the test fails and names the line.

## Functions

Every function returns an `Outcome` (or an `Amplitude_Phase`). Test it with `Result.Ok`. On a failure, `Result.Failure` holds the error, and `Message (Result.Failure)` gives its text.
On an error the output is not changed.
The names below are the names in the generic packages. The package of each function is in the first line of its **Call**.
A complex number is `Types.Complex` with the parts `Re` and `Im`. A frequency in cycles for each sample is a number from -1 to 1.
The examples use the packages of `Czt_Example` and its function `Fmt`. They assume `with Ricemath_Czt; use Ricemath_Czt;`. Each prints one number with `Fmt`. The printed values are the exact results, written with four digits after the point.

### Czt_Direct

**In plain words:** Finds the spectrum of a signal at frequencies that you choose, by the plain sum. Use it for short inputs, for a few frequencies, or to check `Czt`.

**Call:** package `Generic_Direct`.

```ada
function Czt_Direct
  (X : Types.Complex_Array; Start, Step : Real;
   Output : in out Types.Complex_Array) return Outcome;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Complex_Array` | sample | The complex samples | At least 1 item; each part finite |
| `Start` | `Real` | cycles for each sample | The first frequency | Finite, -1 to 1 |
| `Step` | `Real` | cycles for each sample | The gap between two frequencies | Finite, -1 to 1 |
| `Output` | `Complex_Array` | sample | The spectrum; its length is the number of frequencies | Any length |

**Result:** `Output (k)` is the sum over n of `X (n)` times `e^(-2 pi i n (Start + k Step))`. `Start = 0` and `Step = 1 / X'Length` give the usual discrete Fourier transform.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `Length` (`x`) | `X` is empty | Give at least 1 sample |
| `Invalid_Input` (`x`) | A part of `X` is not finite | Remove NaN and infinity |
| `Invalid_Input` (`start`, `step`) | Not finite, or outside -1 to 1 | Give cycles for each sample |

**Example:** the quick start above. Its output is the first four lines.

**Method:** The defining sum. The work is `X'Length * Output'Length`.

### Czt_Scratch_Len

**In plain words:** Tells how long the `Scratch` array must be for `Czt`. Call it before you make the array.

**Call:** package `Generic_Fast`.

```ada
function Czt_Scratch_Len (N, M : Natural) return Natural;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `N` | `Natural` | items | The number of input samples | At least 1 for a length |
| `M` | `Natural` | items | The number of output values | At least 1 for a length |

**Result:** Twice the smallest power of two that is at least `N + M - 1`. The length counts complex items.

**Errors:** It raises no exception and returns no error. It returns 0 when `N` or `M` is 0, or when the length does not fit in `Natural`. Fix: give `N` and `M` of at least 1.

**Example:**

```ada
Ada.Text_IO.Put_Line (Natural'Image (Czt_Example.Fast.Czt_Scratch_Len (5, 4)));
```

```text
 16
```

**Method:** Add, take the next power of two, double.

### Czt

**In plain words:** Finds the spectrum of a signal at frequencies that you choose, and does it fast. Use it for long inputs.

**Call:** package `Generic_Fast`.

```ada
function Czt
  (X : Types.Complex_Array; Start, Step : Real;
   Output, Scratch : in out Types.Complex_Array) return Outcome;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Complex_Array` | sample | The complex samples | At least 1 item; finite |
| `Start` | `Real` | cycles for each sample | The first frequency | Finite, -1 to 1 |
| `Step` | `Real` | cycles for each sample | The gap between two frequencies | Finite, -1 to 1 |
| `Output` | `Complex_Array` | sample | The spectrum | An empty array does nothing |
| `Scratch` | `Complex_Array` | none | The work array; the content is not kept | At least `Czt_Scratch_Len (X'Length, Output'Length)` items |

**Result:** The same values as `Czt_Direct`: `Output (k)` is the sum over n of `X (n)` times `e^(-2 pi i n (Start + k Step))`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `Length` (`x`, `scratch`) | `X` is empty, or `Scratch` is too short | Use `Czt_Scratch_Len` to size `Scratch` |
| `Invalid_Input` (`x`, `start`, `step`) | Not finite, or a frequency outside -1 to 1 | Give finite values in range |
| `Overflow` (`czt`) | The scratch length does not fit | Use a shorter input or output |

**Example:** the impulse 1, 0, 0, 0 has the same value 1 at every frequency.

```ada
declare
   X   : constant Czt_Example.Types.Complex_Array (0 .. 3) :=
     [(Re => 1.0, Im => 0.0), others => Czt_Example.Types.Zero];
   Out_Z : Czt_Example.Types.Complex_Array (0 .. 3) := [others => Czt_Example.Types.Zero];
   Work  : Czt_Example.Types.Complex_Array (0 .. 15) := [others => Czt_Example.Types.Zero];
   R     : constant Outcome := Czt_Example.Fast.Czt (X, 0.0, 0.25, Out_Z, Work);
begin
   if R.Ok then
      Ada.Text_IO.Put_Line (Fmt (Out_Z (3).Re));
   end if;
end;
```

```text
1.0000
```

**Method:** Bluestein's method with a private power-of-two FFT. The chirp phase is reduced in exact fixed-point numbers.

### Czt_Batch

**In plain words:** Finds the spectrum of many signals of the same length in one call. Use it when you have many rows of data.

**Call:** package `Generic_Fast`.

```ada
function Czt_Batch
  (X : Types.Complex_Array; N : Natural; Start, Step : Real;
   Output, Scratch : in out Types.Complex_Array) return Outcome;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Complex_Array` | sample | All rows, one after the other | A positive multiple of `N` items |
| `N` | `Natural` | samples | The samples in each row | At least 1 |
| `Start` | `Real` | cycles for each sample | The first frequency | Finite, -1 to 1 |
| `Step` | `Real` | cycles for each sample | The gap between frequencies | Finite, -1 to 1 |
| `Output` | `Complex_Array` | sample | All output rows | A multiple of the number of rows |
| `Scratch` | `Complex_Array` | none | The work array | At least `Czt_Scratch_Len (N, M) + N + M` items |

`M` is `Output'Length` divided by the number of rows.

**Result:** Each output row has the same bits as one call of `Czt` on the same input row.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `Invalid_Input` (`n`) | `N` is 0 | Give `N` of at least 1 |
| `Length` (`x`, `out`, `scratch`) | A length is wrong | Fix the length that the error names |
| `Overflow` (`czt_batch`) | A size does not fit | Use fewer rows or points |
| as `Czt` | A rule for samples or frequencies is broken | See `Czt` |

**Example:** two rows, 1, 0 and 0, 1, at the frequencies 0 and 0.5. The last value is the value of row 2 at 0.5 cycles for each sample.

```ada
declare
   X     : constant Czt_Example.Types.Complex_Array (0 .. 3) :=
     [(Re => 1.0, Im => 0.0), (Re => 0.0, Im => 0.0),
      (Re => 0.0, Im => 0.0), (Re => 1.0, Im => 0.0)];
   Out_Z : Czt_Example.Types.Complex_Array (0 .. 3) := [others => Czt_Example.Types.Zero];
   Work  : Czt_Example.Types.Complex_Array (0 .. 11) := [others => Czt_Example.Types.Zero];
   R     : constant Outcome := Czt_Example.Fast.Czt_Batch (X, 2, 0.0, 0.5, Out_Z, Work);
begin
   if R.Ok then
      Ada.Text_IO.Put_Line (Fmt (Out_Z (3).Re));
   end if;
end;
```

```text
-1.0000
```

**Method:** The same method as `Czt`. The kernel FFT is computed one time for all rows.

### Czt_Spiral

**In plain words:** Finds the spectrum of a signal at points on a spiral. Use it when the signal grows or decays and you need points off the unit circle.

**Call:** package `Generic_Spiral`.

```ada
function Czt_Spiral
  (X : Types.Complex_Array; A, W : Types.Complex;
   Output, Scratch : in out Types.Complex_Array) return Outcome;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Complex_Array` | sample | The complex samples | At least 1 item; finite |
| `A` | `Complex` | none | The first point of the spiral | Finite, not zero |
| `W` | `Complex` | none | The step factor of the spiral | Finite, not zero |
| `Output` | `Complex_Array` | sample | The spectrum | An empty array is valid |
| `Scratch` | `Complex_Array` | none | The work array | At least `Output'Length` items |

**Result:** `Output (k)` is the sum over n of `X (n) a^(-n) w^(k n)`. This is the sum of `X (n) z_k^(-n)` at the point `z_k = a w^(-k)`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `Length` (`x`, `scratch`) | `X` is empty, or `Scratch` is too short | Give the length that the error names |
| `Invalid_Input` (`x`, `a`, `w`) | A value is not finite, or `A` or `W` is zero | Give finite values that are not zero |
| `Overflow` (`czt_spiral`) | An inverse, a power, a term or the sum is not finite | Use a shorter spiral or a `W` nearer to 1 |

**Example:** the signal 1, 1 at the point `a = 2`, with `w = 1`. The sum is 1 + 1/2.

```ada
declare
   X     : constant Czt_Example.Types.Complex_Array (0 .. 1) :=
     [(Re => 1.0, Im => 0.0), (Re => 1.0, Im => 0.0)];
   Out_Z : Czt_Example.Types.Complex_Array (0 .. 0) := [others => Czt_Example.Types.Zero];
   Work  : Czt_Example.Types.Complex_Array (0 .. 0) := [others => Czt_Example.Types.Zero];
   R     : constant Outcome :=
     Czt_Example.Spiral.Czt_Spiral
       (X, (Re => 2.0, Im => 0.0), (Re => 1.0, Im => 0.0), Out_Z, Work);
begin
   if R.Ok then
      Ada.Text_IO.Put_Line (Fmt (Out_Z (0).Re));
   end if;
end;
```

```text
1.5000
```

**Method:** The defining sum, in `X'Length * Output'Length` time. Powers come by repeated multiplication.

### Band_Frequencies

**In plain words:** Writes the list of frequencies of a band, equally spaced. Use it as the axis of a plot of a `Zoom_Fft` result.

**Call:** package `Generic_Zoom`.

```ada
function Band_Frequencies
  (Low, High : Real; Include_High : Boolean;
   Output : in out Types.Real_Array) return Outcome;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Low` | `Real` | the unit of your rate (for example hertz) | The first frequency | Finite, not negative |
| `High` | `Real` | the same unit | The end of the band | Finite, greater than `Low` |
| `Include_High` | `Boolean` | none | True if the last output must be `High` | None |
| `Output` | `Real_Array` | the same unit | The frequencies | An empty array does nothing |

**Result:** `Output (k) = Low + (High - Low) k / d`. `d` is `Output'Length - 1` when `Include_High`, else `Output'Length` (at least 1). The last output is exactly `High` when `Include_High` and there is more than 1 output.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `Invalid_Input` (`low`) | Not finite, or negative | Give a finite frequency from 0 |
| `Invalid_Input` (`high`) | Not finite, or not above `Low` | Give a finite `High` above `Low` |

**Example:** 1 to 3, three points, with the last point at 3.

```ada
declare
   F : Czt_Example.Types.Real_Array (0 .. 2) := [others => 0.0];
   R : constant Outcome := Czt_Example.Zoom.Band_Frequencies (1.0, 3.0, True, F);
begin
   if R.Ok then
      Ada.Text_IO.Put_Line (Fmt (F (1)));
   end if;
end;
```

```text
2.0000
```

**Method:** Equal steps from `Low`. The checked example in the quick start also calls this function.

### Zoom_Fft

**In plain words:** Zooms into one band of a real signal. It gives the spectrum between two frequencies with as many points as you want.

**Call:** package `Generic_Zoom`.

```ada
function Zoom_Fft
  (X : Types.Real_Array; Low, High, Rate : Real; Include_High : Boolean;
   Output, Scratch : in out Types.Complex_Array) return Outcome;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Real_Array` | sample | The real samples | At least 1 item; finite |
| `Low` | `Real` | the unit of `Rate` | The first frequency of the band | Finite, not negative |
| `High` | `Real` | the unit of `Rate` | The end of the band | Greater than `Low`, not above `Rate` |
| `Rate` | `Real` | samples each second | The sampling rate | Finite, positive |
| `Include_High` | `Boolean` | none | True if the last output is at `High` | None |
| `Output` | `Complex_Array` | sample | The spectrum | Its length is the number of points |
| `Scratch` | `Complex_Array` | none | The work array | At least `X'Length + Czt_Scratch_Len (X'Length, Output'Length)` items |

**Result:** `Output (k)` is the sum over n of `X (n) e^(-2 pi i n f (k) / Rate)`, where `f (k)` is the grid of `Band_Frequencies`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `Invalid_Input` (`low`, `high`, `rate`, `x`) | A value is not finite, out of range, or `High` is above `Rate` | Give values in range |
| `Length` (`x`, `scratch`) | `X` is empty, or `Scratch` is too short | Give the length that the error names |
| `Overflow` (`zoom_fft`) | The scratch length does not fit | Use fewer points |

**Example:** the signal 1, 1 at the sampling rate 1, from 0 to 0.5, two points. The value at 0 is 2.

```ada
declare
   X     : constant Czt_Example.Types.Real_Array (0 .. 1) := [1.0, 1.0];
   Out_Z : Czt_Example.Types.Complex_Array (0 .. 1) := [others => Czt_Example.Types.Zero];
   Work  : Czt_Example.Types.Complex_Array (0 .. 9) := [others => Czt_Example.Types.Zero];
   R     : constant Outcome :=
     Czt_Example.Zoom.Zoom_Fft (X, 0.0, 0.5, 1.0, True, Out_Z, Work);
begin
   if R.Ok then
      Ada.Text_IO.Put_Line (Fmt (Out_Z (0).Re));
   end if;
end;
```

```text
2.0000
```

**Method:** `Czt` with `Start = Low / Rate` and a step of `(High - Low) / Rate` divided by the number of intervals.

### Frft

**In plain words:** Finds the spectrum with one frequency step `Alpha`. At `Alpha = 1 / N` it gives the usual discrete Fourier transform.

**Call:** package `Generic_Band`.

```ada
function Frft
  (X : Types.Complex_Array; Alpha : Real;
   Output, Scratch : in out Types.Complex_Array) return Outcome;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Complex_Array` | sample | The complex samples | At least 1 item; finite |
| `Alpha` | `Real` | cycles for each sample | The frequency step | Finite, -1 to 1 |
| `Output` | `Complex_Array` | sample | The spectrum | Its length need not equal `X'Length` |
| `Scratch` | `Complex_Array` | none | The work array | As for `Czt` |

**Result:** `Output (k)` is the sum over j of `X (j) e^(-2 pi i j k Alpha)`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `Invalid_Input` (`alpha`) | Not finite, or outside -1 to 1 | Give a value from -1 to 1 |
| as `Czt` | A rule of `Czt` is broken | See `Czt` |

**Example:** the signal 1, 1 with `Alpha = 0.5`. The value at 0 is 2.

```ada
declare
   X     : constant Czt_Example.Types.Complex_Array (0 .. 1) :=
     [(Re => 1.0, Im => 0.0), (Re => 1.0, Im => 0.0)];
   Out_Z : Czt_Example.Types.Complex_Array (0 .. 1) := [others => Czt_Example.Types.Zero];
   Work  : Czt_Example.Types.Complex_Array (0 .. 7) := [others => Czt_Example.Types.Zero];
   R     : constant Outcome := Czt_Example.Band.Frft (X, 0.5, Out_Z, Work);
begin
   if R.Ok then
      Ada.Text_IO.Put_Line (Fmt (Out_Z (0).Re));
   end if;
end;
```

```text
2.0000
```

**Method:** `Czt` with `Start = 0` and `Step = Alpha`. This is the fractional Fourier sum of Bailey and Swarztrauber, not the fractional Fourier transform of optics.

### Frft_Inverse

**In plain words:** Goes back from a spectrum to the signal. It inverts `Frft` at `Alpha = 1 / N`.

**Call:** package `Generic_Band`.

```ada
function Frft_Inverse
  (X : Types.Complex_Array;
   Output, Scratch : in out Types.Complex_Array) return Outcome;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Complex_Array` | sample | The complex spectrum of length `N` | At least 1 item; finite |
| `Output` | `Complex_Array` | sample | The signal | Length exactly `X'Length` |
| `Scratch` | `Complex_Array` | none | The work array | As for `Czt` |

**Result:** The inverse discrete Fourier transform: the sum with `Step = -1 / N`, each output divided by `N`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `Length` (`out`) | `Output` has another length than `X` | Make `Output` as long as `X` |
| as `Czt` | A rule of `Czt` is broken | See `Czt` |

**Example:** the spectrum 2, 0 gives the signal 1, 1.

```ada
declare
   X     : constant Czt_Example.Types.Complex_Array (0 .. 1) :=
     [(Re => 2.0, Im => 0.0), (Re => 0.0, Im => 0.0)];
   Out_Z : Czt_Example.Types.Complex_Array (0 .. 1) := [others => Czt_Example.Types.Zero];
   Work  : Czt_Example.Types.Complex_Array (0 .. 7) := [others => Czt_Example.Types.Zero];
   R     : constant Outcome := Czt_Example.Band.Frft_Inverse (X, Out_Z, Work);
begin
   if R.Ok then
      Ada.Text_IO.Put_Line (Fmt (Out_Z (1).Re));
   end if;
end;
```

```text
1.0000
```

**Method:** `Czt` with `Step = -1 / N`, then a division by `N`.

### Dtft_Band

**In plain words:** Finds the spectrum of complex samples at equally spaced frequencies, with the band given in cycles for each sample.

**Call:** package `Generic_Band`.

```ada
function Dtft_Band
  (X : Types.Complex_Array; Start, Step : Real;
   Output, Scratch : in out Types.Complex_Array) return Outcome;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Complex_Array` | sample | The complex samples | At least 1 item; finite |
| `Start` | `Real` | cycles for each sample | The first frequency | Finite, -1 to 1 |
| `Step` | `Real` | cycles for each sample | The gap between frequencies | Finite, -1 to 1 |
| `Output` | `Complex_Array` | sample | The spectrum | An empty array checks `X` and does nothing |
| `Scratch` | `Complex_Array` | none | The work array | At least `X'Length + Czt_Scratch_Len (X'Length, Output'Length)` items |

**Result:** `Output (k)` is the sum over j of `X (j) e^(-2 pi i j (Start + k Step))`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| as `Czt` | A rule of `Czt` is broken | See `Czt` |
| `Length` (`scratch`) | `Scratch` is too short | Give the length of the inputs table |

**Example:** the signal 1, 1 at 0 and 0.5 cycles for each sample. The value at 0 is 2.

```ada
declare
   X     : constant Czt_Example.Types.Complex_Array (0 .. 1) :=
     [(Re => 1.0, Im => 0.0), (Re => 1.0, Im => 0.0)];
   Out_Z : Czt_Example.Types.Complex_Array (0 .. 1) := [others => Czt_Example.Types.Zero];
   Work  : Czt_Example.Types.Complex_Array (0 .. 9) := [others => Czt_Example.Types.Zero];
   R     : constant Outcome := Czt_Example.Band.Dtft_Band (X, 0.0, 0.5, Out_Z, Work);
begin
   if R.Ok then
      Ada.Text_IO.Put_Line (Fmt (Out_Z (0).Re));
   end if;
end;
```

```text
2.0000
```

**Method:** `Czt`. The frequencies repeat with period 1.

### Dtft_Band_Real

**In plain words:** The same as `Dtft_Band` for real samples.

**Call:** package `Generic_Band`.

```ada
function Dtft_Band_Real
  (X : Types.Real_Array; Start, Step : Real;
   Output, Scratch : in out Types.Complex_Array) return Outcome;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Real_Array` | sample | The real samples | At least 1 item; finite |
| `Start` | `Real` | cycles for each sample | The first frequency | Finite, -1 to 1 |
| `Step` | `Real` | cycles for each sample | The gap between frequencies | Finite, -1 to 1 |
| `Output` | `Complex_Array` | sample | The spectrum | An empty array does nothing |
| `Scratch` | `Complex_Array` | none | The work array | At least `X'Length + Czt_Scratch_Len (X'Length, Output'Length)` items |

**Result:** The same sum as `Dtft_Band`, with the imaginary part of each sample 0.

**Errors:** The same as `Dtft_Band`. Fix: see `Czt`.

**Example:** the signal 1, 2, 3 at the frequency 0. The sum is 6.

```ada
declare
   X     : constant Czt_Example.Types.Real_Array (0 .. 2) := [1.0, 2.0, 3.0];
   Out_Z : Czt_Example.Types.Complex_Array (0 .. 0) := [others => Czt_Example.Types.Zero];
   Work  : Czt_Example.Types.Complex_Array (0 .. 10) := [others => Czt_Example.Types.Zero];
   R     : constant Outcome :=
     Czt_Example.Band.Dtft_Band_Real (X, 0.0, 0.25, Out_Z, Work);
begin
   if R.Ok then
      Ada.Text_IO.Put_Line (Fmt (Out_Z (0).Re));
   end if;
end;
```

```text
6.0000
```

**Method:** The samples become complex numbers, then `Czt`.

### Czt_U

**In plain words:** Does `Czt` and also tells how uncertain each output value is, when the samples are uncertain.

**Call:** package `Generic_Uncertainty`. All functions of this group have a `Std_Dev` input and a `Variance` output.

```ada
function Czt_U
  (X, Std_Dev : Types.Complex_Array; Start, Step : Real;
   Output : in out Types.Complex_Array;
   Variance : in out Types.Variance_Array;
   Scratch : in out Types.Complex_Array) return Outcome;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Complex_Array` | sample | The complex samples | As for `Czt` |
| `Std_Dev` | `Complex_Array` | sample | The standard uncertainty: `Re` for the real part, `Im` for the imaginary part | 1 item for all samples, or 1 for each; finite, not negative |
| `Start` | `Real` | cycles for each sample | The first frequency | Finite, -1 to 1 |
| `Step` | `Real` | cycles for each sample | The gap between frequencies | Finite, -1 to 1 |
| `Output` | `Complex_Array` | sample | The spectrum | Length M |
| `Variance` | `Variance_Array` | sample squared | The variance of `Re`, of `Im`, and their covariance (`Cov`) | Length M |
| `Scratch` | `Complex_Array` | none | The work array | At least `N + M + Czt_Scratch_Len (N, M)` items |

**Result:** The values of `Czt`, and for each value the exact variances and the covariance. The real and imaginary parts of the samples are independent.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `Length` (`std_dev`, `variance`, `scratch`) | A length is wrong | Give the length that the error names |
| `Invalid_Input` (`std_dev`) | An item is not finite or is negative | Give finite items of 0 or more |
| `Overflow` (`uncertainty`) | A size does not fit | Use a shorter input |
| as `Czt` | A rule of `Czt` is broken | See `Czt` |

**Example:** the signal 1, 1 with the uncertainty 0.1 in the real part. The variance of the real part at frequency 0 is 2 times 0.01.

```ada
declare
   X     : constant Czt_Example.Types.Complex_Array (0 .. 1) :=
     [(Re => 1.0, Im => 0.0), (Re => 1.0, Im => 0.0)];
   Sd    : constant Czt_Example.Types.Complex_Array (0 .. 0) :=
     [(Re => 0.1, Im => 0.2)];
   Out_Z : Czt_Example.Types.Complex_Array (0 .. 1) := [others => Czt_Example.Types.Zero];
   Var   : Czt_Example.Types.Variance_Array (0 .. 1) :=
     [others => (Re => 0.0, Im => 0.0, Cov => 0.0)];
   Work  : Czt_Example.Types.Complex_Array (0 .. 11) := [others => Czt_Example.Types.Zero];
   R     : constant Outcome :=
     Czt_Example.Uncert.Czt_U (X, Sd, 0.0, 0.5, Out_Z, Var, Work);
begin
   if R.Ok then
      Ada.Text_IO.Put_Line (Fmt (Var (0).Re));
   end if;
end;
```

```text
0.0200
```

**Method:** Squared kernels: one more `Czt` at twice the frequency, in `(n + m) log (n + m)` time.

### Frft_U

**In plain words:** Does `Frft` and also gives the variance of each output value.

**Call:** package `Generic_Uncertainty`.

```ada
function Frft_U
  (X, Std_Dev : Types.Complex_Array; Alpha : Real;
   Output : in out Types.Complex_Array;
   Variance : in out Types.Variance_Array;
   Scratch : in out Types.Complex_Array) return Outcome;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Complex_Array` | sample | The complex samples | As for `Frft` |
| `Std_Dev` | `Complex_Array` | sample | The standard uncertainty | 1 item or 1 for each sample; finite, not negative |
| `Alpha` | `Real` | cycles for each sample | The frequency step | Finite, -1 to 1 |
| `Output` | `Complex_Array` | sample | The spectrum | Length M |
| `Variance` | `Variance_Array` | sample squared | The variances and the covariance | Length M |
| `Scratch` | `Complex_Array` | none | The work array | At least `N + M + Czt_Scratch_Len (N, M)` items |

**Result:** The values of `Frft` and their variances.

**Errors:** The same as `Czt_U`, with the rule for `Alpha` of `Frft`.

**Example:**

```ada
declare
   X     : constant Czt_Example.Types.Complex_Array (0 .. 1) :=
     [(Re => 1.0, Im => 0.0), (Re => 1.0, Im => 0.0)];
   Sd    : constant Czt_Example.Types.Complex_Array (0 .. 0) :=
     [(Re => 0.1, Im => 0.2)];
   Out_Z : Czt_Example.Types.Complex_Array (0 .. 1) := [others => Czt_Example.Types.Zero];
   Var   : Czt_Example.Types.Variance_Array (0 .. 1) :=
     [others => (Re => 0.0, Im => 0.0, Cov => 0.0)];
   Work  : Czt_Example.Types.Complex_Array (0 .. 11) := [others => Czt_Example.Types.Zero];
   R     : constant Outcome :=
     Czt_Example.Uncert.Frft_U (X, Sd, 0.5, Out_Z, Var, Work);
begin
   if R.Ok then
      Ada.Text_IO.Put_Line (Fmt (Var (0).Re));
   end if;
end;
```

```text
0.0200
```

**Method:** `Czt_U` with `Start = 0` and `Step = Alpha`.

### Dtft_Band_U

**In plain words:** Does `Dtft_Band` and also gives the variance of each output value.

**Call:** package `Generic_Uncertainty`.

```ada
function Dtft_Band_U
  (X, Std_Dev : Types.Complex_Array; Start, Step : Real;
   Output : in out Types.Complex_Array;
   Variance : in out Types.Variance_Array;
   Scratch : in out Types.Complex_Array) return Outcome;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Complex_Array` | sample | The complex samples | As for `Dtft_Band` |
| `Std_Dev` | `Complex_Array` | sample | The standard uncertainty | 1 item or 1 for each sample; finite, not negative |
| `Start` | `Real` | cycles for each sample | The first frequency | Finite, -1 to 1 |
| `Step` | `Real` | cycles for each sample | The gap between frequencies | Finite, -1 to 1 |
| `Output` | `Complex_Array` | sample | The spectrum | Length M |
| `Variance` | `Variance_Array` | sample squared | The variances and the covariance | Length M |
| `Scratch` | `Complex_Array` | none | The work array | At least `N + M + Czt_Scratch_Len (N, M)` items |

**Result:** The values of `Dtft_Band` and their variances.

**Errors:** The same as `Czt_U`.

**Example:**

```ada
declare
   X     : constant Czt_Example.Types.Complex_Array (0 .. 1) :=
     [(Re => 1.0, Im => 0.0), (Re => 1.0, Im => 0.0)];
   Sd    : constant Czt_Example.Types.Complex_Array (0 .. 0) :=
     [(Re => 0.1, Im => 0.2)];
   Out_Z : Czt_Example.Types.Complex_Array (0 .. 1) := [others => Czt_Example.Types.Zero];
   Var   : Czt_Example.Types.Variance_Array (0 .. 1) :=
     [others => (Re => 0.0, Im => 0.0, Cov => 0.0)];
   Work  : Czt_Example.Types.Complex_Array (0 .. 11) := [others => Czt_Example.Types.Zero];
   R     : constant Outcome :=
     Czt_Example.Uncert.Dtft_Band_U (X, Sd, 0.0, 0.5, Out_Z, Var, Work);
begin
   if R.Ok then
      Ada.Text_IO.Put_Line (Fmt (Var (0).Re));
   end if;
end;
```

```text
0.0200
```

**Method:** The same as `Czt_U`.

### Dtft_Band_Real_U

**In plain words:** The same as `Dtft_Band_U` for real samples.

**Call:** package `Generic_Uncertainty`.

```ada
function Dtft_Band_Real_U
  (X, Std_Dev : Types.Real_Array; Start, Step : Real;
   Output : in out Types.Complex_Array;
   Variance : in out Types.Variance_Array;
   Scratch : in out Types.Complex_Array) return Outcome;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Real_Array` | sample | The real samples | As for `Dtft_Band_Real` |
| `Std_Dev` | `Real_Array` | sample | The standard uncertainty of each sample | 1 item or 1 for each sample; finite, not negative |
| `Start` | `Real` | cycles for each sample | The first frequency | Finite, -1 to 1 |
| `Step` | `Real` | cycles for each sample | The gap between frequencies | Finite, -1 to 1 |
| `Output` | `Complex_Array` | sample | The spectrum | Length M |
| `Variance` | `Variance_Array` | sample squared | The variances and the covariance | Length M |
| `Scratch` | `Complex_Array` | none | The work array | At least `N + M + Czt_Scratch_Len (N, M)` items |

**Result:** The values of `Dtft_Band_Real` and their variances.

**Errors:** The same as `Czt_U`.

**Example:**

```ada
declare
   X     : constant Czt_Example.Types.Real_Array (0 .. 1) := [1.0, 1.0];
   Sd    : constant Czt_Example.Types.Real_Array (0 .. 0) := [0.1];
   Out_Z : Czt_Example.Types.Complex_Array (0 .. 1) := [others => Czt_Example.Types.Zero];
   Var   : Czt_Example.Types.Variance_Array (0 .. 1) :=
     [others => (Re => 0.0, Im => 0.0, Cov => 0.0)];
   Work  : Czt_Example.Types.Complex_Array (0 .. 11) := [others => Czt_Example.Types.Zero];
   R     : constant Outcome :=
     Czt_Example.Uncert.Dtft_Band_Real_U (X, Sd, 0.0, 0.5, Out_Z, Var, Work);
begin
   if R.Ok then
      Ada.Text_IO.Put_Line (Fmt (Var (0).Re));
   end if;
end;
```

```text
0.0200
```

**Method:** The same as `Czt_U`.

### Zoom_Fft_U

**In plain words:** Does `Zoom_Fft` and also gives the variance of each output value.

**Call:** package `Generic_Uncertainty`.

```ada
function Zoom_Fft_U
  (X, Std_Dev : Types.Real_Array; Low, High, Rate : Real;
   Include_High : Boolean;
   Output : in out Types.Complex_Array;
   Variance : in out Types.Variance_Array;
   Scratch : in out Types.Complex_Array) return Outcome;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Real_Array` | sample | The real samples | As for `Zoom_Fft` |
| `Std_Dev` | `Real_Array` | sample | The standard uncertainty of each sample | 1 item or 1 for each sample; finite, not negative |
| `Low` | `Real` | the unit of `Rate` | The first frequency of the band | Finite, not negative |
| `High` | `Real` | the unit of `Rate` | The end of the band | Greater than `Low`, not above `Rate` |
| `Rate` | `Real` | samples each second | The sampling rate | Finite, positive |
| `Include_High` | `Boolean` | none | True if the last output is at `High` | None |
| `Output` | `Complex_Array` | sample | The spectrum | Length M |
| `Variance` | `Variance_Array` | sample squared | The variances and the covariance | Length M |
| `Scratch` | `Complex_Array` | none | The work array | At least `N + M + Czt_Scratch_Len (N, M)` items |

**Result:** The values of `Zoom_Fft` and their variances.

**Errors:** The same as `Czt_U`, with the rules for the band of `Zoom_Fft`.

**Example:**

```ada
declare
   X     : constant Czt_Example.Types.Real_Array (0 .. 1) := [1.0, 1.0];
   Sd    : constant Czt_Example.Types.Real_Array (0 .. 0) := [0.1];
   Out_Z : Czt_Example.Types.Complex_Array (0 .. 1) := [others => Czt_Example.Types.Zero];
   Var   : Czt_Example.Types.Variance_Array (0 .. 1) :=
     [others => (Re => 0.0, Im => 0.0, Cov => 0.0)];
   Work  : Czt_Example.Types.Complex_Array (0 .. 11) := [others => Czt_Example.Types.Zero];
   R     : constant Outcome :=
     Czt_Example.Uncert.Zoom_Fft_U (X, Sd, 0.0, 0.5, 1.0, True, Out_Z, Var, Work);
begin
   if R.Ok then
      Ada.Text_IO.Put_Line (Fmt (Var (0).Re));
   end if;
end;
```

```text
0.0200
```

**Method:** `Czt_U` with the grid of `Band_Frequencies`.

### Amplitude_Phase_U

**In plain words:** Turns the uncertainty of one complex spectrum value into an uncertainty of its amplitude and of its phase.

**Call:** package `Generic_Uncertainty`.

```ada
function Amplitude_Phase_U
  (Value : Types.Complex; Variance : Types.Variance) return Amplitude_Phase;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Value` | `Complex` | sample | One output value | Finite |
| `Variance` | `Variance` | sample squared | Its variances and covariance | Finite; not negative; the covariance must fit the two variances |

**Result:** An `Amplitude_Phase`. When `Ok`, `Amplitude` is the standard uncertainty of the amplitude (in the unit of the value) and `Phase` is the standard uncertainty of the phase (in radians).

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `Invalid_Input` (`value`) | `Value` is not finite, or is zero within its uncertainty | Use a value that is large next to its uncertainty |
| `Invalid_Input` (`variance`) | `Variance` is not finite or not valid | Give a valid variance |

**Example:** the value 10 with the variances 0.01 and 0.04 gives an amplitude uncertainty of 0.1 and a phase uncertainty of 0.02.

```ada
declare
   R : constant Czt_Example.Uncert.Amplitude_Phase :=
     Czt_Example.Uncert.Amplitude_Phase_U
       ((Re => 10.0, Im => 0.0), (Re => 0.01, Im => 0.04, Cov => 0.0));
begin
   if R.Ok then
      Ada.Text_IO.Put_Line (Fmt (R.Amplitude) & " " & Fmt (R.Phase));
   end if;
end;
```

```text
0.1000 0.0200
```

**Method:** First derivatives of the amplitude and of the phase. The result is an estimate of first order. It is good when the value is large next to its uncertainty.

## Errors

An error is a value of the type `Error`. It has one of four kinds:

| Kind | Fields | Text (`Message`) |
|---|---|---|
| `Invalid_Input` | `Input_Name`, `Input_Reason` | `<name>: <reason>` |
| `Length` | `Length_Name`, `Expected`, `Found` | `<name>: length <found>, expected <expected>` |
| `Overflow` | `Function_Name` | `<function>: the value does not fit` |
| `Write` | none | `the writer reported an error` |

The text is the same as the text of the Rust `Display`. Read the name of a field with `Image`, for example `Image (E.Input_Name)`.
The subprogram `Success` is the value for no error. The package `Ricemath_Czt` also has the makers `Invalid_Input_Error`, `Length_Error`, `Overflow_Error` and `Write_Error`.

## Number types

The generic packages take a floating-point type. Use `Float` or `Long_Float`, or another type with `digits`.
A frequency is in cycles for each sample, or in the unit of the sampling rate. An angle is in radians. A variance is in the unit of the sample squared.
`Complex` has the parts `Re` and `Im`. `Complex_Array` and `Real_Array` start at any index: the functions use `'Length` and not an index.

## Accuracy

The code follows the steps of the Rust code. The Ada tests replay the fixture files of `tests/fixtures/` and hold every result within the tolerance of its row.
The project file sets `-ffp-contract=off`, so that the compiler does not fuse a product and a sum. A fused instruction changes the last bits.
`Czt` is not bit-identical to `Czt_Direct`: the error of `Czt` grows with `(n + m) log (n + m)` times the machine epsilon.

## Release notes

- Version 0.1.0: all public functions of the Rust crate, for any float type, with fixture tests, this page and a checked example.

## Help

- The page for each function in plain words: [functions.md](pages/functions.md).
- The other languages: [Go](go.md), [C](c-api.md), [Rust](../README.md).
- The web page: <https://ricemath.com/czt>.
- A mistake or a question: open an issue in the repository, or write to info@ricemath.com.

## Technical notes

- The crate is `ricemath_czt` in the folder `ada/`. It needs Ada 2022 (`-gnat2022`). The code has no allocation and no exception for a bad input.
- The basic types and the error type are in `Ricemath_Czt`, which is verified with SPARK. The packages with float arithmetic have `SPARK_Mode => Off`.
- The checks in `tools/gate.sh` for Ada: build with warnings as errors, `gnatformat`, `gnatcheck`, `gnatprove` and the AUnit tests, for `Float` and `Long_Float`.
- The tests that keep this page right are in `ada/tests/czt_doc_tests.adb`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
