function [amplitude, phase] = amplitude_phase_u(value_re, value_im, variance_re, variance_im, variance_cov)
% AMPLITUDE_PHASE_U  The amplitude and the phase of `value` from its variance, for `f64` (`amplitude_phase_u`).
%
%   [amplitude, phase] = ricemath.czt.amplitude_phase_u(value_re, value_im, variance_re, variance_im, variance_cov)
%
%   Inputs: real arrays, broadcast; the shape of the input is kept.
%   A single input calls the f32 export and gives single.
%     value_re  real array (as in the C library)
%     value_im  real array (as in the C library)
%     variance_re  real array (as in the C library)
%     variance_im  real array (as in the C library)
%     variance_cov  real array (as in the C library)
%     amplitude  real array result
%     phase  real array result
%
%   Errors: ricemath:czt:<kind name> with the detail text of the C library.
%
%   Copyright (c) 2026 Kevin J. Rice (MIT License)
  [amplitude, phase] = ricemath_czt_call('amplitude_phase_u', value_re, value_im, variance_re, variance_im, variance_cov);
end
