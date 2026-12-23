function out = czt_spiral(x, a_re, a_im, w_re, w_im, out_len)
% CZT_SPIRAL  The transform of `x` on a spiral, for `f64` (`czt_spiral`).
%
%   out = ricemath.czt.czt_spiral(x, a_re, a_im, w_re, w_im, out_len)
%
%   A slice argument is a real vector (a complex slice may be complex); it can be empty
%   where the C library allows an empty slice. Scalar arguments are real numbers.
%   out_len is the count of output items. The result is a column vector
%   (variance: out_len rows, columns re, im, cov). The scratch space is sized here
%   from the length rule of the C library. A single input calls the f32 export.
%     x  vector
%     a_re  real number
%     a_im  real number
%     w_re  real number
%     w_im  real number
%     out_len  real number
%
%   Errors: ricemath:czt:<kind name> with the detail text of the C library.
%
%   Copyright (c) 2026 Kevin J. Rice (MIT License)
  out = ricemath_czt_call('czt_spiral', x, a_re, a_im, w_re, w_im, out_len);
end
