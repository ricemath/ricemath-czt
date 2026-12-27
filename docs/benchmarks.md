# Benchmarks

## Method

The internal radix-2 transform runs on 1,024 complex points of `f64`. Each side runs 3,000 times in release mode, and the wall-clock time is taken with `std::time::Instant`. The old side computes `sin` and `cos` for each butterfly. The new side computes up to 64 twiddles on the stack and reuses them for every block. Both sides get the same inputs. The test checks that the output bits of both sides are equal.

The old side is a copy of the old loop in `tests/butterfly_timing.rs`. The new side is `src/fft.rs`, included by path in the same test.

## Results

Measured on 2026-12-27.

- Processor family: Intel, family 6 (x86_64).
- rustc: 1.100.0 (0ef1bc386 2026-11-09).
- Command: `cargo test --release --test butterfly_timing -- --ignored --nocapture`

| Size | Before (old loop) | After (new loop) | Ratio |
|------|-------------------|------------------|-------|
| 1,024 points, `f64`, 3,000 runs | 295 ms | 126 ms | 2.35 |

Five runs with the same command gave ratios from 1.6 to 2.4.

The ratio depends on the processor. On this processor, the ratio is 1.6 to 2.4. Measure again on the processor you use before you quote a ratio.

An earlier table (1,024 points, `f64`: 411 ms to 445 ms before, 173 ms to 182 ms after, ratio 2.4) has no date, rustc version or command. It is not repeated here.
