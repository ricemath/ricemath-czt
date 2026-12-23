function varargout = frft_u(x, std_dev, alpha, out_len)
% FRFT_U  The fractional Fourier sum of `x` with the variance of each output, for `f64` (`frft_u`).
%
%   [out, variance] = ricemath.czt.frft_u(x, std_dev, alpha, out_len)
%   [out, variance, err] = ricemath.czt.frft_u(x, std_dev, alpha, out_len)  (err form: no throw on a C status)
%
%   A slice argument is a real vector (a complex slice may be complex); it can be empty
%   where the C library allows an empty slice. Scalar arguments are real numbers.
%   out_len is the count of output items. The result is a column vector
%   (variance: out_len rows, columns re, im, cov). The scratch space is sized here
%   from the length rule of the C library. A single input calls the f32 export.
%     x  vector
%     std_dev  vector
%     alpha  real number
%     out_len  real number
%
%   Errors: ricemath:czt:<kind name> with the detail text of the C library.
%
%   Copyright (c) 2026 Kevin J. Rice (MIT License)
  [varargout{1:max(nargout, 1)}] = ricemath_czt_call('frft_u', x, std_dev, alpha, out_len);
end
