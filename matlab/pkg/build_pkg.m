function tarball = build_pkg(out_dir, mex_file)
    % BUILD_PKG  Build the Octave package tarball ricemath-czt-<version>.tar.gz in out_dir.
    %
    %   tarball = build_pkg(out_dir, mex_file)
    %
    %   The staging folder and the tarball go under out_dir. Nothing is written into the tree.
    %   The package holds matlab/src, matlab/generated/+ricemath, the MEX file, DESCRIPTION,
    %   an INDEX made from the generated function list and both licence files.
    %   The MIT text is also COPYING, as pkg needs it.
    %
    %   Copyright (c) 2026 Kevin J. Rice (MIT License)
    here = fileparts(mfilename('fullpath'));
    root = fileparts(fileparts(here));
    version = read_version(fullfile(here, 'DESCRIPTION'));
    stage = fullfile(out_dir, 'ricemath-czt');
    inst = fullfile(stage, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src', '*'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, inst);
    copyfile(fullfile(here, 'DESCRIPTION'), stage);
    copyfile(fullfile(root, 'LICENSE-MIT'), stage);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(stage, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-APACHE'), stage);
    write_index(fullfile(stage, 'INDEX'), root);
    base = ['ricemath-czt-', version];
    tar(fullfile(out_dir, [base, '.tar']), 'ricemath-czt', out_dir);
    gzip(fullfile(out_dir, [base, '.tar']), out_dir);
    delete(fullfile(out_dir, [base, '.tar']));
    tarball = fullfile(out_dir, [base, '.tar.gz']);
end

function version = read_version(file)
    text = fileread(file);
    tok = regexp(text, 'Version:\s*(\S+)', 'tokens', 'once');
    version = tok{1};
end

function write_index(file, root)
    files = dir(fullfile(root, 'matlab', 'generated', '+ricemath', '+czt', '*.m'));
    fid = fopen(file, 'w');
    fprintf(fid, 'ricemath >> Chirp Z transform\nricemath.czt\n');
    for k = 1:numel(files)
        [~, name] = fileparts(files(k).name);
        fprintf(fid, ' %s\n', name);
    end
    fclose(fid);
end
