function test_fresh_extensions()
    % TEST_FRESH_EXTENSIONS  Compare extension fields with independent mpmath rows.
    %
    %   Copyright (c) 2026 Kevin J. Rice (MIT License)
    error('test_fresh_extensions holds only %%!test blocks: run with test()');
end

%!function values = numbers(text)
%!  values = cellfun(@str2double, strsplit(text, ','));
%!endfunction

%!function values = pairs(text)
%!  flat = numbers(text);
%!  values = complex(flat(1:2:end), flat(2:2:end)).';
%!endfunction

%!function got = transform(name, a, single_type)
%!  start = str2double(a{1});
%!  step = str2double(a{2});
%!  m = str2double(a{3});
%!  x = pairs(a{4});
%!  sd = pairs(a{5});
%!  if single_type
%!    x = single(x);
%!    sd = single(sd);
%!  end
%!  switch name
%!    case 'frft_u'
%!      [out, variance] = ricemath.czt.frft_u(x, sd, step, m);
%!    case 'dtft_band_real_u'
%!      [out, variance] = ricemath.czt.dtft_band_real_u(real(x), real(sd), start, step, m);
%!    case 'zoom_fft_u'
%!      [out, variance] = ricemath.czt.zoom_fft_u(real(x), real(sd), ...
%!                                                   start, start + m * step, 1, 0, m);
%!    otherwise
%!      fn = str2func(['ricemath.czt.' name]);
%!      [out, variance] = fn(x, sd, start, step, m);
%!  end
%!  got = [reshape([real(out(:)).'; imag(out(:)).'], 1, []), reshape(variance.', 1, [])];
%!endfunction

%!test
%! % Given independent rows, when both precisions run, then each numeric field agrees.
%! root = fullfile(fileparts(which('ricemath_czt_call')), '..', '..');
%! lines = strsplit(fileread(fullfile(root, 'tests/sverif/generated/fresh_points.tsv')), '\n');
%! for single_type = [false, true]
%!   counts = zeros(1, 6);
%!   names = {'czt_u', 'frft_u', 'dtft_band_u', ...
%!            'dtft_band_real_u', 'zoom_fft_u', 'amplitude_phase_u'};
%!   epsilon = 2 ^ (-52 + 29 * single_type);
%!   for k = 3:numel(lines)
%!     row = strsplit(lines{k}, '\t');
%!     index = find(strcmp(names, row{1}));
%!     if isempty(index)
%!       continue
%!     end
%!     a = strsplit(row{2}, ';');
%!     want = numbers(row{3});
%!     if index == 6
%!       p = cellfun(@str2double, a);
%!       if single_type
%!         p = single(p);
%!       end
%!       [amplitude, phase] = ricemath.czt.amplitude_phase_u(p(1), p(2), p(3), p(4), p(5));
%!       got = [amplitude, phase];
%!       bound = 64 * epsilon;
%!     else
%!       got = transform(row{1}, a, single_type);
%!       n = numel(numbers(a{4})) / 2;
%!       bound = max(1, str2double(row{5})) * 32 * (n + 1) * (str2double(a{3}) + 1) * epsilon;
%!     end
%!     assert(numel(got), numel(want));
%!     assert(all(abs(double(got) - want) <= bound), ['mpmath ' row{1}]);
%!     counts(index) = counts(index) + 1;
%!   end
%!   assert(counts, repmat(20, 1, 6));
%! end
