function test_shapes()
    % TEST_SHAPES  Tests of the wrappers that take slices or buffers (part 2).
    %
    %   The tests are the %!test blocks below; run_tests runs them with test().
    %   Expected bits come from one run of each Rust function through the C library
    %   (f64) on x = [1+2i; 3-1i; 0.5; -2+1i] (complex) and xr = [1; 2; 3; 4] (real):
    %   a complex result is listed as re, im, re, im, ...; a variance as re, im, cov.
    %
    %   Copyright (c) 2026 Kevin J. Rice (MIT License)
    error('test_shapes holds only %%!test blocks: run it with test()');
end

%!function h = bits(v)
%!  h = cellstr(dec2hex(typecast(v(:), 'uint64'), 16));
%! end

%!function v = inter(c)
%!  v = [real(c(:)).'; imag(c(:)).'];
%! end

%!test
%! x = [1+2i; 3-1i; 0.5; -2+1i];
%! xr = [1; 2; 3; 4];
%! o = ricemath.czt.czt_direct(x, 0.1, 0.2, 3);
%! assert(size(o, 2), 1);
%! e = {...
%!    '4012405F9CD25788'; '3FE1723CD8568714'; 'C00BE850BBDF5C3F'; 'BFE3BCEF894D1D24'; ...
%!    '3FDFFFFFFFFFFFFC'; '4000000000000000'};
%! assert(bits(inter(o)), e);

%!test
%! x = [1+2i; 3-1i; 0.5; -2+1i];
%! xr = [1; 2; 3; 4];
%! o = ricemath.czt.czt(x, 0.1, 0.2, 3);
%! assert(size(o, 2), 1);
%! e = {...
%!    '4012405F9CD25789'; '3FE1723CD8568714'; 'C00BE850BBDF5C3C'; 'BFE3BCEF894D1D3A'; ...
%!    '3FDFFFFFFFFFFFEA'; '3FFFFFFFFFFFFFFA'};
%! assert(bits(inter(o)), e);

%!test
%! x = [1+2i; 3-1i; 0.5; -2+1i];
%! xr = [1; 2; 3; 4];
%! o = ricemath.czt.czt_batch(x, 2, 0.1, 0.2, 6);
%! assert(size(o, 2), 1);
%! e = {...
%!    '4006B6D0F394A0E8'; 'BFE250E0A8F803C0'; 'BFEC1974E60C32F4'; 'BFE169B29E350A5D'; ...
%!    'C000000000000001'; '4007FFFFFFFFFFFE'; 'BFE0F7CC32BA8EF8'; '3FFFC0DED24154B0'; ...
%!    '40008D7F529D0F92'; '3FF97D5245785AAF'; '4004000000000001'; 'BFEFFFFFFFFFFFF8'};
%! assert(bits(inter(o)), e);

%!test
%! x = [1+2i; 3-1i; 0.5; -2+1i];
%! xr = [1; 2; 3; 4];
%! o = ricemath.czt.frft(x, 0.25, 4);
%! assert(size(o, 2), 1);
%! e = {...
%!    '4004000000000001'; '4000000000000001'; 'BFF7FFFFFFFFFFFA'; 'C008000000000002'; ...
%!    '3FDFFFFFFFFFFFFB'; '4000000000000000'; '4003FFFFFFFFFFFC'; '401C000000000000'};
%! assert(bits(inter(o)), e);

%!test
%! x = [1+2i; 3-1i; 0.5; -2+1i];
%! xr = [1; 2; 3; 4];
%! o = ricemath.czt.frft_inverse(x, 4);
%! assert(size(o, 2), 1);
%! e = {...
%!    '3FE4000000000000'; '3FE0000000000000'; '3FE4000000000000'; '3FFC000000000000'; ...
%!    '3FBFFFFFFFFFFFFC'; '3FE0000000000000'; 'BFD8000000000004'; 'BFE8000000000001'};
%! assert(bits(inter(o)), e);

%!test
%! x = [1+2i; 3-1i; 0.5; -2+1i];
%! xr = [1; 2; 3; 4];
%! o = ricemath.czt.dtft_band(x, 0.1, 0.2, 3);
%! assert(size(o, 2), 1);
%! e = {...
%!    '4012405F9CD25789'; '3FE1723CD8568714'; 'C00BE850BBDF5C3C'; 'BFE3BCEF894D1D3A'; ...
%!    '3FDFFFFFFFFFFFEA'; '3FFFFFFFFFFFFFFA'};
%! assert(bits(inter(o)), e);

%!test
%! x = [1+2i; 3-1i; 0.5; -2+1i];
%! xr = [1; 2; 3; 4];
%! o = ricemath.czt.czt_spiral(x, 1, 0, 0.9, 0.1, 3);
%! assert(size(o, 2), 1);
%! e = {...
%!    '4004000000000000'; '4000000000000000'; '40046E978D4FDF3C'; '3FFB53F7CED91687'; ...
%!    '40056787CE95FAAA'; '3FFA3821AF7D30AD'};
%! assert(bits(inter(o)), e);

%!test
%! x = [1+2i; 3-1i; 0.5; -2+1i];
%! xr = [1; 2; 3; 4];
%! o = ricemath.czt.band_frequencies(0.1, 0.4, 0, 4);
%! assert(size(o, 2), 1);
%! e = {...
%!    '3FB999999999999A'; '3FC6666666666667'; '3FD0000000000000'; '3FD4CCCCCCCCCCCE'};
%! assert(bits(o), e);

%!test
%! x = [1+2i; 3-1i; 0.5; -2+1i];
%! xr = [1; 2; 3; 4];
%! o = ricemath.czt.zoom_fft(xr, 0.1, 0.4, 1, 0, 3);
%! assert(size(o, 2), 1);
%! e = {...
%!    '400278DDE6E5FD2A'; 'C01F54F511F920F6'; 'C0102E2AC13EF8E8'; 'BFF5077C9109A7C6'; ...
%!    '3FF30E44323405B5'; '4001B2F63E2B339F'};
%! assert(bits(inter(o)), e);

%!test
%! x = [1+2i; 3-1i; 0.5; -2+1i];
%! xr = [1; 2; 3; 4];
%! [o, v] = ricemath.czt.czt_u(x, 0.1+0.2i, 0.1, 0.2, 3);
%! assert(size(o, 2), 1);
%! e = {...
%!    '4012405F9CD25789'; '3FE1723CD8568714'; 'C00BE850BBDF5C3C'; 'BFE3BCEF894D1D3A'; ...
%!    '3FDFFFFFFFFFFFEA'; '3FFFFFFFFFFFFFFA'};
%! assert(bits(inter(o)), e);
%! e = {...
%!    '3FBAC96045DF08E2'; '3FB869D2ED542A54'; '3F8D3769AC18A381'; '3FB67E4DCE9BD868'; ...
%!    '3FBCB4E564975ACE'; 'BF820E880447B2E8'; '3FA47AE147AE147B'; '3FC47AE147AE147C'; ...
%!    '3C80000000000000'};
%! assert(bits(v.'), e);

%!test
%! x = [1+2i; 3-1i; 0.5; -2+1i];
%! xr = [1; 2; 3; 4];
%! [o, v] = ricemath.czt.frft_u(x, 0.1+0.2i, 0.25, 4);
%! assert(size(o, 2), 1);
%! e = {...
%!    '4004000000000001'; '4000000000000001'; 'BFF7FFFFFFFFFFFA'; 'C008000000000002'; ...
%!    '3FDFFFFFFFFFFFFB'; '4000000000000000'; '4003FFFFFFFFFFFC'; '401C000000000000'};
%! assert(bits(inter(o)), e);
%! e = {...
%!    '3FA47AE147AE147C'; '3FC47AE147AE147C'; 'BC40000000000000'; '3FB999999999999B'; ...
%!    '3FB999999999999B'; '3C62000000000000'; '3FA47AE147AE147C'; '3FC47AE147AE147C'; ...
%!    'BC378749D30077AA'; '3FB999999999999B'; '3FB999999999999B'; '3C62000000000000'};
%! assert(bits(v.'), e);

%!test
%! x = [1+2i; 3-1i; 0.5; -2+1i];
%! xr = [1; 2; 3; 4];
%! [o, v] = ricemath.czt.dtft_band_u(x, 0.1+0.2i, 0.1, 0.2, 3);
%! assert(size(o, 2), 1);
%! e = {...
%!    '4012405F9CD25789'; '3FE1723CD8568714'; 'C00BE850BBDF5C3C'; 'BFE3BCEF894D1D3A'; ...
%!    '3FDFFFFFFFFFFFEA'; '3FFFFFFFFFFFFFFA'};
%! assert(bits(inter(o)), e);
%! e = {...
%!    '3FBAC96045DF08E2'; '3FB869D2ED542A54'; '3F8D3769AC18A381'; '3FB67E4DCE9BD868'; ...
%!    '3FBCB4E564975ACE'; 'BF820E880447B2E8'; '3FA47AE147AE147B'; '3FC47AE147AE147C'; ...
%!    '3C80000000000000'};
%! assert(bits(v.'), e);

%!test
%! x = [1+2i; 3-1i; 0.5; -2+1i];
%! xr = [1; 2; 3; 4];
%! [o, v] = ricemath.czt.zoom_fft_u(xr, 0.1, 0.1, 0.4, 1, 0, 3);
%! assert(size(o, 2), 1);
%! e = {...
%!    '400278DDE6E5FD2A'; 'C01F54F511F920F6'; 'C0102E2AC13EF8E8'; 'BFF5077C9109A7C6'; ...
%!    '3FF30E44323405B5'; '4001B2F63E2B339F'};
%! assert(bits(inter(o)), e);
%! e = {...
%!    '3F92E5D861FC2AC8'; '3F960FEA2D5FFE30'; 'BF737A4672BB17AA'; '3F989F465655C0BF'; ...
%!    '3F90567C39066839'; 'BF68136005B4EE90'; '3F989F465655C0C1'; '3F90567C39066837'; ...
%!    '3F68136005B4EE84'};
%! assert(bits(v.'), e);

%!test
%! x = [1+2i; 3-1i; 0.5; -2+1i];
%! assert(size(ricemath.czt.czt_direct(x, 0.1, 0.2, 0)), [0, 1]);
%! assert(size(ricemath.czt.czt_direct(x.', 0.1, 0.2, 3)), [3, 1]);
%! o = ricemath.czt.czt(single(x), 0.1, 0.2, 3);
%! assert(class(o), 'single');

%!test
%! try
%!   ricemath.czt.czt([], 0.1, 0.2, 3);
%!   assert(false);
%! catch err
%!   assert(err.identifier, 'ricemath:czt:length');
%! end

%!test
%! try
%!   ricemath.czt.czt_batch([1; 2; 3; 4], 3, 0.1, 0.2, 6);
%!   assert(false);
%! catch err
%!   assert(err.identifier, 'ricemath:czt:length');
%! end

%!test
%! try
%!   ricemath.czt.band_frequencies(0.5, 0.1, 0, 4);
%!   assert(false);
%! catch err
%!   assert(err.identifier, 'ricemath:czt:invalid_input');
%! end

%!test
%! try
%!   ricemath.czt.czt_u([1; 2; 3], [1; 2], 0.1, 0.2, 3);
%!   assert(false);
%! catch err
%!   assert(err.identifier, 'ricemath:czt:length');
%! end

%!test
%! try
%!   ricemath.czt.frft_inverse([1 2; 3 4], 2);
%!   assert(false);
%! catch err
%!   assert(err.identifier, 'ricemath:czt:invalid_input');
%! end

%!test
%! assert(ischar(ricemath.czt.status_message(2)));
%! assert(numel(ricemath.czt.status_message(2)) > 0);
