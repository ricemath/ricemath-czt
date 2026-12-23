# Benchmarks

## Method

The internal radix-2 transform runs on 1,024 complex points of `f64`. Each side runs 3,000 times in release mode, and the wall-clock time is taken with `std::time::Instant`. The old side computes `sin` and `cos` for each butterfly. The new side computes up to 64 twiddles on the stack and reuses them for every block. Both sides get the same inputs. The tests compare the output bits for `f32` and `f64`.

## Results

| Size | Before | After | Ratio |
|------|--------|-------|-------|
| 1,024 points, `f64` | 411 ms to 445 ms | 173 ms to 182 ms | 2.4 |

The ratio is at least 1.8 in both runs.
