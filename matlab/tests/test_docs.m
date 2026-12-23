function varargout = test_docs(command, varargin)
    % TEST_DOCS  Octave tests: docs/matlab.md matches matlab/examples/example.m and --list.
    %
    % Usage:
    %   test('test_docs')
    %   root = test_docs('root')
    %   text = test_docs('block', file, language, after_text)
    %   test_docs('compare', expected_text, actual_text)
    %
    % The tests are the %!test blocks below this function. The helper commands read the
    % repository root, one fenced block of a document, and compare two texts line by line.
    %
    % Copyright (c) 2026 Kevin J. Rice
    if nargin < 1
        disp('run the tests with test(''test_docs'') or run_tests()');
        return
    end
    switch command
        case 'root'
            varargout{1} = fileparts(fileparts(fileparts(which('test_docs'))));
        case 'block'
            varargout{1} = fenced_block(varargin{:});
        case 'compare'
            compare_lines(varargin{:});
    end
end

function text = fenced_block(file, language, after_text)
    % FENCED_BLOCK  The text of the first fenced block of a language after a given text.
    lines = strsplit(fileread(file), "\n");
    start = find(strcmp(lines, after_text), 1);
    if isempty(start)
        error('test_docs:marker', 'the text "%s" is not in %s', after_text, file);
    end
    first = 0;
    for k = start + 1:numel(lines)
        if strcmp(lines{k}, ['```', language])
            first = k + 1;
            break
        end
    end
    if first == 0
        error('test_docs:block', 'no %s block after "%s"', language, after_text);
    end
    last = first;
    while ! strcmp(lines{last}, '```')
        last = last + 1;
    end
    text = strjoin(lines(first:last - 1), "\n");
end

function compare_lines(expected, actual)
    % COMPARE_LINES  Fail with the number and the text of the first line that differs.
    want = strsplit(strtrim(expected), "\n");
    got = strsplit(strtrim(actual), "\n");
    for k = 1:max(numel(want), numel(got))
        left = '(missing)';
        right = '(missing)';
        if k <= numel(want)
            left = want{k};
        end
        if k <= numel(got)
            right = got{k};
        end
        if ! strcmp(left, right)
            error('test_docs:line', 'line %d differs: document "%s", output "%s"', k, left, right);
        end
    end
end

%!test
%! % The printed output of the example equals the text block of the document.
%! root = test_docs('root');
%! output = evalc(['source(''', fullfile(root, 'matlab', 'examples', 'example.m'), ''')']);
%! doc = fullfile(root, 'docs', 'matlab.md');
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! expected = test_docs('block', doc, 'text', marker);
%! test_docs('compare', expected, output);

%!test
%! % The matlab block of the Example section equals the script.
%! root = test_docs('root');
%! doc = fullfile(root, 'docs', 'matlab.md');
%! shown = test_docs('block', doc, 'matlab', '## Example');
%! script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
%! test_docs('compare', script, shown);

%!test
%! % A changed output line fails and names the line.
%! try
%!   test_docs('compare', "a\nb\nc", "a\nx\nc");
%!   assert(false);
%! catch caught
%!   assert(! isempty(strfind(caught.message, 'line 2 differs')));
%! end_try_catch

%!test
%! % The document names every function of gen_mex.py --list, in its own section.
%! root = test_docs('root');
%! script = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
%! [status, output] = system(sprintf('python3 -I "%s" --list', script));
%! assert(status, 0);
%! names = strsplit(strtrim(output), "\n");
%! text = fileread(fullfile(root, 'docs', 'matlab.md'));
%! assert(numel(names) > 20);
%! for k = 1:numel(names)
%!   assert(! isempty(strfind(text, ['### `', names{k}, '`'])), names{k});
%!   assert(! isempty(strfind(text, ['rm_fftlog_', names{k}, '`'])), names{k});
%! end
