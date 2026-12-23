function out = czt_batch(x, n, start, step, out_len)
% CZT_BATCH  The fast transform of rows of length `n` that share one chirp, for `f64` (`czt_batch`).
%
%   out = ricemath.czt.czt_batch(x, n, start, step, out_len)
%
%   A slice argument is a real vector (a complex slice may be complex); it can be empty
%   where the C library allows an empty slice. Scalar arguments are real numbers.
%   out_len is the count of output items. The result is a column vector
%   (variance: out_len rows, columns re, im, cov). The scratch space is sized here
%   from the length rule of the C library. A single input calls the f32 export.
%     x  vector
%     n  real number
%     start  real number
%     step  real number
%     out_len  real number
%
%   Errors: ricemath:czt:<kind name> with the detail text of the C library.
%
%   Copyright (c) 2026 Kevin J. Rice (MIT License)
  out = ricemath_czt_call('czt_batch', x, n, start, step, out_len);
end
