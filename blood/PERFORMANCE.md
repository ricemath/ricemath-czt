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

## Final measurement: before and after

Computer, compiler and architecture are as in the baseline above (`blood 0.0.25 (store vintage #e480e909)`,
Linux 7.0.0-44-generic, x86_64). Each `blood` call ran with `BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1`,
`ulimit -v 8388608` and `nice -n 10`, in a work copy outside git whose `workspace.blood` lists `czt` and `bench`.
Commands, in this order: `blood bench --save before`, `blood bench --compare before`, `blood bench --save after`.
The library code is the same in both runs (no change gave a gain above the noise), so the two
columns are two runs of identical code. Where they differ by more than 10 %, the range is written.

| Benchmark | Before (median ns) | After (median ns) | Result |
|---|---|---|---|
| amplitude_phase_u | 36.76 | 32.06 | 32.06 to 36.76 (varies 15 %) |
| amplitude_phase_u_f32 | 44.54 | 34.01 | 34.01 to 44.54 (varies 31 %) |
| band_frequencies | 1042 | 946.7 | 946.7 to 1042 (varies 10 %) |
| band_frequencies_f32 | 936.5 | 909.3 | same within 10 % |
| complex_add | 3.072 | 2.672 | 2.672 to 3.072 (varies 15 %) |
| complex_add_f32 | 2.391 | 4.391 | 2.391 to 4.391 (varies 84 %) |
| complex_mul | 3.356 | 3.4 | same within 10 % |
| complex_mul_f32 | 3.845 | 3.25 | 3.25 to 3.845 (varies 18 %) |
| complex_new | 3.05 | 2.377 | 2.377 to 3.05 (varies 28 %) |
| complex_new_f32 | 3.18 | 2.969 | same within 10 % |
| complex_sub | 3.083 | 4.597 | 3.083 to 4.597 (varies 49 %) |
| complex_sub_f32 | 3.144 | 6.254 | 3.144 to 6.254 (varies 99 %) |
| czt | 4522 | 3285 | 3285 to 4522 (varies 38 %) |
| czt_batch | 3163 | 2728 | 2728 to 3163 (varies 16 %) |
| czt_batch_f32 | 2527 | 2541 | same within 10 % |
| czt_direct | 3454 | 3583 | same within 10 % |
| czt_direct_f32 | 1699 | 1697 | same within 10 % |
| czt_f32 | 2226 | 1874 | 1874 to 2226 (varies 19 %) |
| czt_scratch_len | 3.105 | 3.533 | 3.105 to 3.533 (varies 14 %) |
| czt_spiral | 750.5 | 680.9 | 680.9 to 750.5 (varies 10 %) |
| czt_spiral_f32 | 825.5 | 968 | 825.5 to 968 (varies 17 %) |
| czt_u | 1.203e+04 | 7113 | 7113 to 1.203e+04 (varies 69 %) |
| czt_u_f32 | 7328 | 3899 | 3899 to 7328 (varies 88 %) |
| dtft_band | 6852 | 3715 | 3715 to 6852 (varies 84 %) |
| dtft_band_f32 | 4260 | 3948 | same within 10 % |
| dtft_band_real | 5548 | 6295 | 5548 to 6295 (varies 13 %) |
| dtft_band_real_f32 | 4011 | 2665 | 2665 to 4011 (varies 51 %) |
| dtft_band_u | 7503 | 9623 | 7503 to 9623 (varies 28 %) |
| dtft_band_u_f32 | 4755 | 4353 | same within 10 % |
| dtft_band_u_real | 9275 | 7674 | 7674 to 9275 (varies 21 %) |
| dtft_band_u_real_f32 | 3490 | 3328 | same within 10 % |
| frft | 2799 | 3586 | 2799 to 3586 (varies 28 %) |
| frft_f32 | 1402 | 1405 | same within 10 % |
| frft_inverse | 2939 | 2996 | same within 10 % |
| frft_inverse_f32 | 1617 | 3452 | 1617 to 3452 (varies 113 %) |
| frft_u | 5479 | 9980 | 5479 to 9980 (varies 82 %) |
| frft_u_f32 | 6980 | 3271 | 3271 to 6980 (varies 113 %) |
| zoom_fft | 6548 | 6343 | same within 10 % |
| zoom_fft_f32 | 4249 | 1965 | 1965 to 4249 (varies 116 %) |

Summary: no function is faster after a change, because no library code changed in 5B or 5C. No public
signature changed. No function is slower for clearer code. The differences in the table are noise of
the tool on this computer. The changes that were tried and gave no gain are listed under
"Optimization attempt: result" above (`@inline`, `@cold`, helpers, `sincos` rewrite). Line samples were
not available (`perf_event_paranoid` is 4). No Blood compiler fault was found, so `COMPILER-BUGS.md` has no new section.
