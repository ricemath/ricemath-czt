# Performance of the Blood port

This page is for developers of the Blood library. It holds the benchmark
instructions, the baseline before any library change, and the profile findings.
It is not a state file of the factory.

## Benchmark instructions

The package `blood/bench/` has one `bench_NAME` function for each public function
that computes a result. Inputs are fixed in the source: eight samples, start 0,
step 1/8 cycle, as in the cases of `examples/blood_table.rs`. The result stays alive
through the return value. The gate compiles the package with `blood check` only.
It runs no benchmark and compares no time, because time differs between computers.

To measure, copy `blood/` to a work folder outside git, then run:

```text
export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
ulimit -v 8388608
nice -n 10 blood bench --save before     # baseline
nice -n 10 blood bench --compare before  # after a change
nice -n 10 blood profile bench.main --alloc
```

The files that the tool saves stay in the work copy and out of git. Measure two
times or more on one computer. When two runs differ by more than 10 %, write the range.

## Environment of the baseline

- Compiler: `blood --version` gives `blood 0.0.25 (store vintage #e480e909)`.
- Operating system: Linux 7.0.0-44-generic.
- Architecture: x86_64; processor model: Intel(R) Xeon(R) CPU E5-2699 v4 @ 2.20GHz.
- Library code: unchanged (baseline before any change).

## Baseline (median ns per iteration, two runs)

| Benchmark | Run 1 | Run 2 | Baseline |
|---|---|---|---|
| amplitude_phase_u | 25.09 | 42.65 | 25.09 to 42.65 (varies 70 %) |
| amplitude_phase_u_f32 | 37.2 | 41.9 | 37.2 to 41.9 (varies 13 %) |
| band_frequencies | 665.4 | 1105.6 | 665.4 to 1105.6 (varies 66 %) |
| band_frequencies_f32 | 697.3 | 987.3 | 697.3 to 987.3 (varies 42 %) |
| complex_add | 3.13 | 3.06 | 3.095 |
| complex_add_f32 | 4.37 | 2.42 | 2.42 to 4.37 (varies 81 %) |
| complex_mul | 5.84 | 2.44 | 2.44 to 5.84 (varies 139 %) |
| complex_mul_f32 | 3.14 | 2.41 | 2.41 to 3.14 (varies 30 %) |
| complex_new | 3.13 | 2.54 | 2.54 to 3.13 (varies 23 %) |
| complex_new_f32 | 5.5 | 2.44 | 2.44 to 5.5 (varies 125 %) |
| complex_sub | 3.06 | 3.32 | 3.19 |
| complex_sub_f32 | 2.43 | 2.38 | 2.405 |
| czt | 4339.6 | 5002.7 | 4339.6 to 5002.7 (varies 15 %) |
| czt_batch | 3733.5 | 3830.8 | 3782 |
| czt_batch_f32 | 2116.7 | 1638 | 1638 to 2116.7 (varies 29 %) |
| czt_direct | 4150.1 | 3036.4 | 3036.4 to 4150.1 (varies 37 %) |
| czt_direct_f32 | 2487.9 | 1614.5 | 1614.5 to 2487.9 (varies 54 %) |
| czt_f32 | 1593.6 | 2115.3 | 1593.6 to 2115.3 (varies 33 %) |
| czt_scratch_len | 2.39 | 3.2 | 2.39 to 3.2 (varies 34 %) |
| czt_spiral | 619.5 | 584.6 | 602 |
| czt_spiral_f32 | 623.6 | 671.1 | 647.4 |
| czt_u | 7250.5 | 9937.6 | 7250.5 to 9937.6 (varies 37 %) |
| czt_u_f32 | 7337.4 | 5255.6 | 5255.6 to 7337.4 (varies 40 %) |
| dtft_band | 4744.7 | 6358.6 | 4744.7 to 6358.6 (varies 34 %) |
| dtft_band_f32 | 3010.3 | 3001.7 | 3006 |
| dtft_band_real | 4930.6 | 5495.7 | 4930.6 to 5495.7 (varies 11 %) |
| dtft_band_real_f32 | 4820.1 | 3268.7 | 3268.7 to 4820.1 (varies 47 %) |
| dtft_band_u | 9839.4 | 10442 | 1.014e+04 |
| dtft_band_u_f32 | 7379.7 | 5033.3 | 5033.3 to 7379.7 (varies 47 %) |
| dtft_band_u_real | 9719.7 | 9082.5 | 9401 |
| dtft_band_u_real_f32 | 5661 | 5992 | 5826 |
| frft | 5607.7 | 4771.3 | 4771.3 to 5607.7 (varies 18 %) |
| frft_f32 | 1831.1 | 2454.2 | 1831.1 to 2454.2 (varies 34 %) |
| frft_inverse | 3224.8 | 5648.7 | 3224.8 to 5648.7 (varies 75 %) |
| frft_inverse_f32 | 3455 | 2897.3 | 2897.3 to 3455 (varies 19 %) |
| frft_u | 6705.1 | 6422.1 | 6564 |
| frft_u_f32 | 6662 | 3257.2 | 3257.2 to 6662 (varies 105 %) |
| zoom_fft | 4832.2 | 4284.8 | 4284.8 to 4832.2 (varies 13 %) |
| zoom_fft_f32 | 3327.3 | 2509.5 | 2509.5 to 3327.3 (varies 33 %) |

## Functions not benchmarked

`Error.message` returns text only and does not compute a number. Every other public
function of `blood/czt/` that computes a result has a benchmark: 39 in all, below the
limit of 40.

## Profile findings

Line samples were not available: the kernel setting `perf_event_paranoid` is 4, and
no task may change it. `blood profile --lines` was not run. The findings come from
`blood bench` (two runs), `blood profile bench.main --alloc` and reading of the code.

- `blood profile bench.main --alloc` (one fast, one direct and one spiral transform of
  8 samples): 0 runtime allocations, 0 bytes, 0 buffer copies.
- The static report lists `ricemath_czt.sincos` as the largest function (6979 bytes, 17 bounds
  traps in loops, 106 spills). The direct transform and the spiral call `sincos` for each
  term, so `sincos` is the first place to look for time.

## Coverage kept for comparison

Before this change the replay compared 26234 lines bit for bit, and `blood test` ran
84 tests. These counts must not decrease.

## Optimization attempt: result

The library code is unchanged by this attempt. No public signature changed.

Measurement: `blood bench --save before` and then `blood bench --compare before` on the
same computer, with identical code, as in the baseline above. The two runs of
identical code differ by 10 % to 40 % for the czt group. Examples (median ns, run 1
to run 2): `czt` 3917.6 to 5020.5, `czt_f32` 2587.2 to 3455.7, `czt_spiral` 881.9
to 1289.7, `czt_u` 12024 to 12698. The noise is above the gain that a change in the
code of `blood/czt/` could show.

`blood profile --alloc` gave 0 runtime allocations and 0 buffer copies, so no buffer
reuse or clone removal has a measured cost to remove. Line samples were not
available (see above).

Attempts and decisions:

- Hand-made status values: none found in `blood/czt/`; the functions already use `fails`.
- `@inline` and `@cold` hints, private helpers: not applied. No measured gain above the noise.
- `sincos` (largest function): its operation order, and with it the result bits, must
  stay the same. No change is justified without a repeatable gain.

Modules left untouched: `band`, `complex`, `direct`, `error`, `fast`, `fft`, `math_*`,
`spiral`, `uncertainty`, `wide`, `zoom`.

`bench/` must run from a work copy whose `workspace.blood` lists only `czt` and
`bench`: the `check` package does not compile there, because it needs the test build.
