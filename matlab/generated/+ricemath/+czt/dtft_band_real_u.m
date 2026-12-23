function [out, variance] = dtft_band_real_u(x, std_dev, start, step, out_len)
% DTFT_BAND_REAL_U  The band transform of real samples with the variance of each output, for `f64` (`dtft_band_real_u`).
%
%   [out, variance] = ricemath.czt.dtft_band_real_u(x, std_dev, start, step, out_len)
%
%   A slice argument is a real vector (a complex slice may be complex); it can be empty
%   where the C library allows an empty slice. Scalar arguments are real numbers.
%   out_len is the count of output items. The result is a column vector
%   (variance: out_len rows, columns re, im, cov). The scratch space is sized here
%   from the length rule of the C library. A single input calls the f32 export.
%     x  vector
%     std_dev  vector
%     start  real number
%     step  real number
%     out_len  real number
%
%   Errors: ricemath:czt:<kind name> with the detail text of the C library.
%
%   Copyright (c) 2026 Kevin J. Rice (MIT License)
  [out, variance] = ricemath_czt_call('dtft_band_real_u', x, std_dev, start, step, out_len);
end
