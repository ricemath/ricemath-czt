function test_docs()
    % TEST_DOCS  The document docs/matlab.md matches the example script and the function list.
    %
    %   The tests are the %!test blocks below; run_tests runs them with test().
    %   A changed output line fails the test and the message names the line of the document.
    %
    %   Copyright (c) 2026 Kevin J. Rice (MIT License)
    error('test_docs holds only %%!test blocks: run it with test()');
end

%!test
%! tests_dir = fileparts(file_in_loadpath('test_docs.m'));
%! root = fullfile(tests_dir, '..', '..');
%! doc = strsplit(fileread(fullfile(root, 'docs', 'matlab.md')), "\n");
%! script = fullfile(root, 'matlab', 'examples', 'example.m');
%! marker = find(strcmp(doc, '<!-- expected output of matlab/examples/example.m -->'));
%! assert(numel(marker) == 1);
%! first = marker + 1;
%! while ~strcmp(doc{first}, '```text')
%!   first = first + 1;
%! end
%! actual = strsplit(strtrim(evalc(sprintf('source(''%s'')', script))), "\n");
%! for k = 1:numel(actual)
%!   assert(strcmp(doc{first + k}, actual{k}), ...
%!          'docs/matlab.md line %d: expected "%s", got "%s"', ...
%!          first + k, actual{k}, doc{first + k});
%! end
%! assert(doc{first + numel(actual) + 1}, '```');

%!test
%! tests_dir = fileparts(file_in_loadpath('test_docs.m'));
%! root = fullfile(tests_dir, '..', '..');
%! doc = strsplit(fileread(fullfile(root, 'docs', 'matlab.md')), "\n");
%! script = strsplit(strtrim(fileread(fullfile(root, 'matlab', 'examples', 'example.m'))), "\n");
%! first = find(strcmp(doc, script{1}), 1);
%! for k = 1:numel(script)
%!   assert(strcmp(doc{first + k - 1}, script{k}), ...
%!          'docs/matlab.md line %d differs from example.m line %d', first + k - 1, k);
%! end
%! assert(doc{first + numel(script)}, '```');

%!test
%! tests_dir = fileparts(file_in_loadpath('test_docs.m'));
%! root = fullfile(tests_dir, '..', '..');
%! text = fileread(fullfile(root, 'docs', 'matlab.md'));
%! files = dir(fullfile(root, 'matlab', 'generated', '+ricemath', '+czt', '*.m'));
%! assert(numel(files) > 0);
%! for k = 1:numel(files)
%!   [~, name] = fileparts(files(k).name);
%!   assert(~isempty(strfind(text, ['### `', name, '`'])), ...
%!          'docs/matlab.md has no section for %s', name);
%! end
