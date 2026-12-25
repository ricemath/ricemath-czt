% EXAMPLE  Typical calls of ricemath.czt: five results and one error in the two-output form.
%
%   Copyright (c) 2026 Kevin J. Rice (MIT License)
len = ricemath.czt.czt_scratch_len(5, 7);
fprintf('scratch length: %.12g\n', len);
freq = ricemath.czt.band_frequencies(0, 0.5, 0, 4);
fprintf('band frequencies: %s\n', mat2str(freq.', 12));
[amp, phase] = ricemath.czt.amplitude_phase_u(3, 4, 0.25, 0.5, 0.125);
fprintf('amplitude: %.12g\n', amp);
fprintf('phase: %.12g\n', phase);
spec = ricemath.czt.frft([1, 2, 3, 4], 0.5, 4);
fprintf('frft size: %d x %d\n', size(spec, 1), size(spec, 2));
[res, err] = ricemath.czt.czt_scratch_len(0, 7);
fprintf('error result empty: %d\n', isempty(res));
fprintf('error status: %d\n', err.status);
fprintf('error kind: %s\n', err.kind_name);
