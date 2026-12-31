# Language coverage

Each language folder has each function of the C header `capi/include/ricemath_czt.h`.
`tools/check_language_functions.py` reads the header, reads the source of each folder and compares the names.
The gate runs it. An exception is only valid with a real reason. "Not written yet" is not a reason.
An exception for a function that is there fails the check.

Functions that a user does not call are not compared: `czt_scratch_len` (work length) and `status_message` (status text).

| Language | Function | Other name or reason |
| --- | --- | --- |
| ada | `*_f32` | the package is generic over a float type: instantiate it with `Float` for the 32-bit form |
| excel | `*_f32` | a sheet cell holds a 64-bit number: there is no 32-bit number type |
| excel-xll | `*_f32` | an Excel cell holds a 64-bit number: there is no 32-bit number type |
| r | `*_f32` | R has no 32-bit number type: its numeric vector holds 64-bit numbers |
| wasm | `dtft_band_real` | `dtftBand` with `real = true` |
| wasm | `dtft_band_real_u` | `dtftBandU` with `real = true` |
| wasm | `dtft_band_real_f32` | `dtftBand` with `real = true` and 32-bit precision |
| wasm | `dtft_band_real_u_f32` | `dtftBandU` with `real = true` and 32-bit precision |
| ada | `*_ratio` | the forms of this language come with its own task |
| ada | `*_i64` | the forms of this language come with its own task |
| cobol | `*_ratio` | the forms of this language come with its own task |
| cobol | `*_i64` | the forms of this language come with its own task |
| csharp | `*_ratio` | the forms of this language come with its own task |
| csharp | `*_i64` | the forms of this language come with its own task |
| excel | `*_ratio` | the forms of this language come with its own task |
| excel | `*_i64` | the forms of this language come with its own task |
| excel-xll | `*_ratio` | the forms of this language come with its own task |
| excel-xll | `*_i64` | the forms of this language come with its own task |
| fortran | `*_ratio` | the forms of this language come with its own task |
| fortran | `*_i64` | the forms of this language come with its own task |
| go | `*_ratio` | the forms of this language come with its own task |
| go | `*_i64` | the forms of this language come with its own task |
| java | `*_ratio` | the forms of this language come with its own task |
| java | `*_i64` | the forms of this language come with its own task |
| matlab | `*_ratio` | the forms of this language come with its own task |
| matlab | `*_i64` | the forms of this language come with its own task |
| perl | `*_ratio` | the forms of this language come with its own task |
| perl | `*_i64` | the forms of this language come with its own task |
| python | `*_ratio` | the forms of this language come with its own task |
| python | `*_i64` | the forms of this language come with its own task |
| r | `*_ratio` | the forms of this language come with its own task |
| r | `*_i64` | the forms of this language come with its own task |
| wasm | `*_ratio` | the forms of this language come with its own task |
| wasm | `*_i64` | the forms of this language come with its own task |
