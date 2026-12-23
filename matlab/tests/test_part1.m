function test_part1()
% TEST_PART1  Tests of the gateway, the generator output and the wrappers (part 1).
%
%   The tests are the %!test blocks below; run_tests runs them with test().
%   Expected bits come from one run of the Rust library: amplitude_phase_u of
%   value 3+4i with variance (0.25, 0.5, 0.125) gives f64 amplitude 3fe74bddb3926321,
%   phase 3fb803d25ddc97e0; f32 amplitude 3f3a5eee, phase 3dc01e93; czt_scratch_len(5, 7)
%   gives 32.
%
%   Copyright (c) 2026 Kevin J. Rice (MIT License)
  error('test_part1 holds only %%!test blocks: run it with test()');
end

%!test
%! [a, p] = ricemath.czt.amplitude_phase_u(3, 4, 0.25, 0.5, 0.125);
%! assert(dec2hex(typecast(a, 'uint64'), 16), '3FE74BDDB3926321');
%! assert(dec2hex(typecast(p, 'uint64'), 16), '3FB803D25DDC97E0');

%!test
%! [a, p] = ricemath.czt.amplitude_phase_u(single(3), 4, 0.25, 0.5, 0.125);
%! assert(class(a), 'single');
%! assert(dec2hex(typecast(a, 'uint32'), 8), '3F3A5EEE');
%! assert(dec2hex(typecast(p, 'uint32'), 8), '3DC01E93');

%!test
%! assert(ricemath.czt.czt_scratch_len(5, 7), 32);

%!test
%! n = [5, 5; 5, 5];
%! r = ricemath.czt.czt_scratch_len(n, 7);
%! assert(size(r), [2, 2]);
%! assert(all(r(:) == 32));
%! a = ricemath.czt.amplitude_phase_u(zeros(3, 1, 2) + 3, 4, 0.25, 0.5, 0.125);
%! assert(size(a), [3, 1, 2]);

%!error <length> ricemath.czt.czt_scratch_len(0, 7)

%!test
%! try
%!   ricemath.czt.czt_scratch_len(0, 7);
%!   assert(false);
%! catch err
%!   assert(err.identifier, 'ricemath:czt:length');
%! end

%!test
%! root = fullfile(fileparts(mfilename('fullpath')), '..', '..');
%! text = fileread(fullfile(root, 'Cargo.toml'));
%! tok = regexp(text, 'version\s*=\s*"([^"]+)"', 'tokens', 'once');
%! assert(ricemath.czt.version(), tok{1});

%!test
%! names = ricemath_czt_call('functions');
%! assert(numel(names) > 0);
%! for k = 1:numel(names)
%!   assert(exist(['ricemath.czt.' names{k}]) > 0 || ...
%!          exist(fullfile(fileparts(which('ricemath_czt_call')), '..', 'generated', ...
%!                         '+ricemath', '+czt', [names{k} '.m']), 'file') == 2);
%! end
