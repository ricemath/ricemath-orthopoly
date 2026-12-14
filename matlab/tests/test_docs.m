function test_docs()
    % Verify that docs/matlab.md matches the example script, its output and the function list.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function text = doc_text()
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! text = fileread(fullfile(root, 'docs', 'matlab.md'));
%!endfunction

%!function block = fenced(text, language, after)
%! % The first fenced block of the language that starts after the marker text.
%! start = strfind(text, after);
%! assert(~isempty(start), ['Marker not found: ', after]);
%! tail = text(start(1) + numel(after):end);
%! block = regexp(tail, ['```', language, '\n(.*?)```'], 'tokens', 'once'){1};
%!endfunction

%!test
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! example = fullfile(root, 'matlab', 'examples', 'example.m');
%! expected = fenced(doc_text(), 'text', '<!-- expected output of matlab/examples/example.m -->');
%! actual = evalc('source(example)');
%! expected_lines = strsplit(strtrim(expected), "\n");
%! actual_lines = strsplit(strtrim(actual), "\n");
%! for index = 1:min(numel(expected_lines), numel(actual_lines))
%!     assert(actual_lines{index}, expected_lines{index}, ...
%!            sprintf('docs/matlab.md output line %d differs', index));
%! end
%! assert(numel(actual_lines), numel(expected_lines), 'docs/matlab.md output line count differs');

%!test
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
%! shown = fenced(doc_text(), 'matlab', 'The script `matlab/examples/example.m`:');
%! assert(strtrim(shown), strtrim(script));

%!test
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! [status, output] = system(sprintf('python3 -I "%s" --list', ...
%!                                   fullfile(root, 'tools', 'matlab', 'gen_mex.py')));
%! assert(status, 0);
%! names = strsplit(strtrim(output), "\n");
%! text = doc_text();
%! for index = 1:numel(names)
%!     assert(~isempty(strfind(text, ['`', names{index}, '`'])), ...
%!            ['docs/matlab.md does not name ', names{index}]);
%! end

%!test
%! % Given each example block of docs/matlab.md, when it runs,
%! % then its output equals the block after it.
%! text = doc_text();
%! pattern = ['```matlab\n((?:  )?[^`]*?)```\s*\n\s*Printed result:', ...
%!            '\s*\n\s*```text\n([^`]*?)```'];
%! pairs = regexp(text, pattern, 'tokens');
%! assert(numel(pairs) > 40, 'docs/matlab.md has too few run-and-compare examples');
%! for index = 1:numel(pairs)
%!     code = regexprep(pairs{index}{1}, '(^|\n)  ', '$1');
%!     shown = strtrim(regexprep(pairs{index}{2}, '(^|\n)  ', '$1'));
%!     actual = strtrim(evalc(code));
%!     assert(actual, shown, sprintf('docs/matlab.md example %d differs', index));
%! end
