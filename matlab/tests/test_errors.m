function test_errors()
    % TEST_ERRORS  The throwing form and the two-output form of an invalid call, for each kind.
    %
    %   The tests are the %!test blocks below; run_tests runs them with test().
    %   The fixture file holds no failing row, so the inputs here break the rules of the C library.
    %
    %   Copyright (c) 2026 Kevin J. Rice (MIT License)
    error('test_errors holds only %%!test blocks: run it with test()');
end

%!test
%! % kind length: n = 0 in the throwing form
%! try
%!   ricemath.czt.czt_scratch_len(0, 7);
%!   assert(false);
%! catch caught
%!   assert(caught.identifier, 'ricemath:czt:length');
%! end

%!test
%! [r, err] = ricemath.czt.czt_scratch_len(0, 7);
%! assert(r, []);
%! assert(err.status, 2);
%! assert(err.kind_name, 'length');
%! assert(ischar(err.message) && ~isempty(err.message));
%! assert(isfield(err, 'name') && isfield(err, 'reason'));

%!test
%! % success: err is empty and the result is the same as in the one-output form
%! [r, err] = ricemath.czt.czt_scratch_len(5, 7);
%! assert(r, 32);
%! assert(err, []);

%!test
%! % kind invalid_input: a band with low >= high, in both forms
%! try
%!   ricemath.czt.band_frequencies(2, 1, 1, 4);
%!   assert(false);
%! catch caught
%!   assert(caught.identifier, 'ricemath:czt:invalid_input');
%! end
%! [r, err] = ricemath.czt.band_frequencies(2, 1, 1, 4);
%! assert(r, []);
%! assert(err.status, 1);
%! assert(err.kind_name, 'invalid_input');
%! assert(isfield(err, 'name'));

%!test
%! % two C outputs: [a, p, err] gives err last and no throw
%! [a, p, err] = ricemath.czt.amplitude_phase_u(0, 0, 0.25, 0.5, 0.125);
%! assert(a, []);
%! assert(p, []);
%! assert(err.status >= 1);
%! assert(err.name, 'value');
%! [a, p, err] = ricemath.czt.amplitude_phase_u(3, 4, 0.25, 0.5, 0.125);
%! assert(err, []);
%! assert(dec2hex(typecast(a, 'uint64'), 16), '3FE74BDDB3926321');
%! [a, p] = ricemath.czt.amplitude_phase_u(3, 4, 0.25, 0.5, 0.125);
%! assert(isnumeric(p));
