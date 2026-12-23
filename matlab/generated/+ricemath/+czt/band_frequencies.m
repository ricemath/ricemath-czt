function varargout = band_frequencies(low, high, include_high, out_len)
% BAND_FREQUENCIES  Equally spaced frequencies of a band, for `f64` (`band_frequencies`). A nonzero `include_high` includes `high`.
%
%   out = ricemath.czt.band_frequencies(low, high, include_high, out_len)
%   [out, err] = ricemath.czt.band_frequencies(low, high, include_high, out_len)  (err form: no throw on a C status)
%
%   A slice argument is a real vector (a complex slice may be complex); it can be empty
%   where the C library allows an empty slice. Scalar arguments are real numbers.
%   out_len is the count of output items. The result is a column vector
%   (variance: out_len rows, columns re, im, cov). The scratch space is sized here
%   from the length rule of the C library. A single input calls the f32 export.
%     low  real number
%     high  real number
%     include_high  real number
%     out_len  real number
%
%   Errors: ricemath:czt:<kind name> with the detail text of the C library.
%
%   Copyright (c) 2026 Kevin J. Rice (MIT License)
  [varargout{1:max(nargout, 1)}] = ricemath_czt_call('band_frequencies', low, high, include_high, out_len);
end
