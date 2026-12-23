function varargout = dtft_band(x, start, step, out_len)
% DTFT_BAND  The transform of complex samples in a band, in cycles per sample, for `f64` (`dtft_band`).
%
%   out = ricemath.czt.dtft_band(x, start, step, out_len)
%   [out, err] = ricemath.czt.dtft_band(x, start, step, out_len)  (err form: no throw on a C status)
%
%   A slice argument is a real vector (a complex slice may be complex); it can be empty
%   where the C library allows an empty slice. Scalar arguments are real numbers.
%   out_len is the count of output items. The result is a column vector
%   (variance: out_len rows, columns re, im, cov). The scratch space is sized here
%   from the length rule of the C library. A single input calls the f32 export.
%     x  vector
%     start  real number
%     step  real number
%     out_len  real number
%
%   Errors: ricemath:czt:<kind name> with the detail text of the C library.
%
%   Copyright (c) 2026 Kevin J. Rice (MIT License)
  [varargout{1:max(nargout, 1)}] = ricemath_czt_call('dtft_band', x, start, step, out_len);
end
