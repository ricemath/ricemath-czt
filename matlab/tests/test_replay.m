function test_replay()
    % TEST_REPLAY  Replay every R line of the Rust fixture results through the public wrappers.
    %
    %   The tests are the %!test blocks below; run_tests runs them with test().
    %   RICEMATH_CZT_RESULTS names the results file that the gate writes with
    %   wasm/examples/fixture_results.rs. The file format is in docs/c-api.md.
    %
    %   Copyright (c) 2026 Kevin J. Rice (MIT License)
    error('test_replay holds only %%!test blocks: run it with test()');
end

%!function path = results_path()
%!  path = getenv('RICEMATH_CZT_RESULTS');
%!  if isempty(path)
%!    error('RICEMATH_CZT_RESULTS is not set: it must name the fixture results file');
%!  end
%!endfunction

%!function x = bits_to_double(text)
%!  hi = uint64(hex2dec(text(1:8)));
%!  lo = uint64(hex2dec(text(9:16)));
%!  x = typecast(hi * uint64(4294967296) + lo, 'double');
%!endfunction

%!function text = double_to_bits(x)
%!  text = lower(dec2hex(typecast(x, 'uint64'), 16));
%!endfunction

%!function [scalars, slice] = parse_args(text)
%!  items = strsplit(text, ',');
%!  scalars = [];
%!  slice = [];
%!  k = 1;
%!  while k <= numel(items)
%!    item = items{k};
%!    if item(1) == 'n'
%!      count = str2double(item(2:end));
%!      width = numel(items) - k;
%!      vals = zeros(1, width);
%!      for j = 1:width
%!        vals(j) = bits_to_double(items{k + j});
%!      end
%!      per = 1;
%!      if count > 0
%!        per = width / count;
%!      end
%!      slice = reshape(vals, per, count);
%!      break
%!    elseif item(1) == 'i'
%!      scalars(end + 1) = str2double(item(2:end));
%!    else
%!      scalars(end + 1) = bits_to_double(item);
%!    end
%!    k = k + 1;
%!  end
%!endfunction

%!function [r, err] = call_row(name, s, slice)
%!  switch name
%!    case 'czt'
%!      x = complex(slice(1, :).', slice(2, :).');
%!      [r, err] = ricemath.czt.czt(x, s(1), s(2), s(3));
%!    case 'czt_spiral'
%!      x = complex(slice(1, :).', slice(2, :).');
%!      [r, err] = ricemath.czt.czt_spiral(x, s(1), s(2), s(3), s(4), s(5));
%!    case 'zoom_fft'
%!      [r, err] = ricemath.czt.zoom_fft(slice(:), s(1), s(2), s(3), s(5), s(4));
%!    case 'band_frequencies'
%!      [r, err] = ricemath.czt.band_frequencies(s(1), s(2), s(4), s(3));
%!    otherwise
%!      error('no replay for function %s', name);
%!  end
%!endfunction

%!function bits = result_bits(r, is_complex)
%!  if isempty(r)
%!    bits = {};
%!    return
%!  end
%!  if is_complex  % Octave narrows a complex value with zero imaginary parts to real
%!    r = reshape([real(r(:)).'; imag(r(:)).'], 1, []);
%!  end
%!  bits = arrayfun(@double_to_bits, r(:).', 'UniformOutput', false);
%!endfunction

%!function ok = same_failure(err, status, detail)
%!  ok = ~isempty(err) && err.status == status;
%!  if ok && ~strcmp(detail, '-')
%!    ok = isfield(err, detail);
%!  end
%!endfunction

%!function [lines, diffs, names] = replay(path)
%!  rows = strsplit(fileread(path), "\n");
%!  lines = 0;
%!  diffs = {};
%!  names = {};
%!  ended = -1;
%!  for k = 1:numel(rows)
%!    if isempty(rows{k})
%!      continue
%!    end
%!    f = strsplit(rows{k}, {"\t", ' '});
%!    if strcmp(f{1}, 'END')
%!      ended = str2double(f{2});
%!      continue
%!    end
%!    lines = lines + 1;
%!    parts = strsplit(f{4}, ':');
%!    names{end + 1} = parts{1};
%!    [s, slice] = parse_args(f{5});
%!    [r, err] = call_row(parts{1}, s, slice);
%!    status = str2double(f{7});
%!    if status == 0
%!      bits = result_bits(r, ~strcmp(parts{1}, 'band_frequencies'));
%!      ok = isempty(err) && isequal(bits, strsplit(f{6}, ','));
%!    else
%!      ok = same_failure(err, status, f{8});
%!    end
%!    if ~ok
%!      diffs{end + 1} = sprintf('line %d, function %s', k, parts{1});
%!    end
%!  end
%!  if ended ~= lines
%!    diffs{end + 1} = sprintf('END says %d lines, found %d', ended, lines);
%!  end
%!endfunction

%!test
%! [lines, diffs, names] = replay(results_path());
%! printf('replayed %d R lines, %d differences\n', lines, numel(diffs));
%! printf('functions: %s\n', strjoin(unique(names), ' '));
%! for k = 1:min(10, numel(diffs))
%!   printf('difference: %s\n', diffs{k});
%! end
%! assert(numel(diffs), 0);
%! assert(lines > 0);

%!test
%! % Bound functions that no fixture row reaches. The test fails when this list changes.
%! [~, ~, names] = replay(results_path());
%! bound = ricemath_czt_call('functions');
%! missing = sort(setdiff(bound, [unique(names), {'status_message', 'version'}]));
%! expected = {'amplitude_phase_u', 'czt_batch', 'czt_direct', 'czt_scratch_len', 'czt_u', ...
%!             'dtft_band', 'dtft_band_real', 'dtft_band_real_u', 'dtft_band_u', 'frft', ...
%!             'frft_inverse', 'frft_u', 'zoom_fft_u'};
%! assert(missing, expected);

%!test
%! old = getenv('RICEMATH_CZT_RESULTS');
%! setenv('RICEMATH_CZT_RESULTS', '');
%! cleanup = onCleanup(@() setenv('RICEMATH_CZT_RESULTS', old));
%! try
%!   results_path();
%!   assert(false);
%! catch err
%!   assert(~isempty(strfind(err.message, 'RICEMATH_CZT_RESULTS')));
%! end

%!test
%! % A dash is no detail field and no number.
%! [s, slice] = parse_args('3ff0000000000000,i4');
%! assert(s, [1, 4]);
%! assert(isempty(slice));
%! assert(same_failure(struct('status', 1), 1, '-'));
%! assert(~same_failure(struct('status', 1), 1, 'name'));
