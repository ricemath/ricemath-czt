function test_pkg()
    % TEST_PKG  Build the Octave package, install it in a temporary prefix and call it.
    %
    %   The tests are the %!test blocks below; run_tests runs them with test().
    %
    %   Copyright (c) 2026 Kevin J. Rice (MIT License)
    error('test_pkg holds only %%!test blocks: run it with test()');
end

%!test
%! % absolute load path first: pkg install changes the working folder while it unpacks
%! dirs = strsplit(path(), pathsep());
%! for k = 1:numel(dirs)
%!   full = canonicalize_file_name(dirs{k});
%!   if ischar(full)
%!     dirs{k} = full;
%!   end
%! end
%! path(strjoin(dirs, pathsep()));
%! mex_file = file_in_loadpath('ricemath_czt_mex.mex');
%! assert(~isempty(mex_file));
%! addpath(fullfile(fileparts(file_in_loadpath('test_pkg.m')), '..', 'pkg'));
%! work = tempname();
%! mkdir(work);
%! [old_prefix, old_arch] = pkg('prefix');
%! old_list = pkg('local_list');
%! old_path = path();
%! unwind_protect
%!   out_dir = fullfile(work, 'build');
%!   mkdir(out_dir);
%!   tarball = build_pkg(out_dir, mex_file);
%!   assert(exist(tarball, 'file'), 2);
%!   pfx = fullfile(work, 'prefix');
%!   mkdir(pfx);
%!   pkg('prefix', pfx, pfx);
%!   pkg('local_list', fullfile(work, 'octave_packages'));
%!   pkg('install', '-local', tarball);
%!   pkg('load', 'ricemath-czt');
%!   assert(ricemath.czt.czt_scratch_len(5, 7), 32);
%!   pkg('unload', 'ricemath-czt');
%!   pkg('uninstall', 'ricemath-czt');
%! unwind_protect_cleanup
%!   path(old_path);
%!   pkg('prefix', old_prefix, old_arch);
%!   pkg('local_list', old_list);
%!   if exist(work, 'dir')
%!     confirm_recursive_rmdir(false, 'local');
%!     rmdir(work, 's');
%!   end
%! end_unwind_protect
