function test_replay()
    % TEST_REPLAY  Octave replay of every fixture result line of the Rust core.
    %
    % Usage:
    %   test('test_replay')
    %
    % The tests are the %!test blocks below this function. The environment variable
    % RICEMATH_FFTLOG_RESULTS names the results file (R lines and one END line; see
    % docs/c-api.md). Each R line is run through the public wrappers in the two-output form.
    %
    % Copyright (c) 2026 Kevin J. Rice
    disp('run the tests with test(''test_replay'') or run_tests()');
end

%!function x = bits_to_double(text)
%!  % 16 hexadecimal digits to the double with these bits (no rounding through a double).
%!  high = uint64(hex2dec(text(1:8)));
%!  low = uint64(hex2dec(text(9:16)));
%!  x = typecast(bitor(bitshift(high, 32), low), 'double');
%!endfunction

%!function values = parse_numbers(field)
%!  % The list of an R line field: f64 hex bits to doubles, `iN` to N, `nN` to a marker.
%!  values = {};
%!  if strcmp(field, '-')
%!    return
%!  end
%!  items = strsplit(field, ',');
%!  for k = 1:numel(items)
%!    item = items{k};
%!    if numel(item) == 16 && all(isxdigit(item))
%!      values{end + 1} = bits_to_double(item);
%!    elseif item(1) == 'i'
%!      values{end + 1} = str2double(item(2:end));
%!    else
%!      values{end + 1} = NaN;  % `nN` slice marker; the elements follow as numbers
%!    end
%!  end
%!endfunction

%!function [got, err] = call_row(name, v)
%!  % Run one row through the public wrappers; v holds the argument values.
%!  % ln_gamma, low_ringing_offset, coefficients, fht and gaussian_pair are the fixture
%!  % functions. gaussian_pair has no C export: it is the transform fht with bias 0 and offset 0.
%!  switch name
%!    case 'ln_gamma'
%!      [z, err] = ricemath.fftlog.ln_gamma(complex(v{1}, v{2}));
%!      got = flat_complex(z);
%!    case 'low_ringing_offset'
%!      [r, err] = ricemath.fftlog.low_ringing_offset(v{1}, v{2}, v{3}, v{4});
%!      got = flat(r);
%!    case 'coefficients'
%!      [z, err] = ricemath.fftlog.coefficients(v{1}, v{2}, v{3}, v{4}, v{5});
%!      got = flat_complex(z);
%!    case 'fht'
%!      a = [v{6:end}];
%!      [r, err] = ricemath.fftlog.fht(a, v{1}, v{3}, v{4}, v{2});
%!      got = flat(r);
%!    case 'gaussian_pair'
%!      a = [v{4:end}];
%!      [r, err] = ricemath.fftlog.fht(a, v{1}, v{2}, 0, 0);
%!      got = flat(r);
%!    otherwise
%!      error('test_replay:unknown', 'no wrapper is known for %s', name);
%!  end
%!endfunction

%!function out = flat_complex(z)
%!  % Real and imaginary parts interleaved; Octave narrows a complex value with zero imaginary
%!  % parts to real, so imag() of the narrowed value gives the zeros.
%!  z = z(:).';
%!  out = reshape([real(z); imag(z)], 1, []);
%!endfunction

%!function out = flat(x)
%!  % The doubles of a result as a row: real and imaginary parts interleaved.
%!  x = x(:).';
%!  if iscomplex(x)
%!    out = reshape([real(x); imag(x)], 1, []);
%!  else
%!    out = x;
%!  end
%!endfunction

%!function [rows, total] = read_results()
%!  path = getenv('RICEMATH_FFTLOG_RESULTS');
%!  if isempty(path)
%!    error('test_replay:env', 'RICEMATH_FFTLOG_RESULTS is not set; the gate sets it');
%!  end
%!  lines = strsplit(strtrim(fileread(path)), "\n");
%!  rows = {};
%!  total = -1;
%!  for k = 1:numel(lines)
%!    f = strsplit(strtrim(lines{k}), "\t");
%!    if strcmp(f{1}, 'R')
%!      rows{end + 1} = f;
%!    elseif strcmp(f{1}, 'END')
%!      total = str2double(f{2});
%!    end
%!  end
%!endfunction

%!function ok = detail_matches(err, field)
%!  % A `-` field means no detail field; otherwise err.argument is that field.
%!  if strcmp(field, '-')
%!    ok = ! isfield(err, 'argument') || isempty(err.argument);
%!  else
%!    ok = isfield(err, 'argument') && strcmp(err.argument, field);
%!  end
%!endfunction

%!function diffs = replay_all()
%!  % Replay every R line; return the list of differences as {line, function, text}.
%!  [rows, total] = read_results();
%!  diffs = {};
%!  per = struct();
%!  for k = 1:numel(rows)
%!    f = rows{k};
%!    name = strtok(f{4}, ':');
%!    if isfield(per, name)
%!      per.(name) += 1;
%!    else
%!      per.(name) = 1;
%!    end
%!    v = parse_numbers(f{5});
%!    [got, err] = call_row(name, v);
%!    status = str2double(f{7});
%!    want = parse_numbers(f{6});
%!    problem = '';
%!    if status == 0
%!      want = cellfun(@(x) typecast(x, 'uint64'), want);
%!      if ! isempty(err)
%!        problem = 'the wrapper reports an error, the Rust core does not';
%!      elseif ! isequal(typecast(got, 'uint64'), want(:).')
%!        problem = 'result bits differ';
%!      end
%!    elseif isempty(err) || err.status != status
%!      problem = 'status differs';
%!    elseif ! detail_matches(err, f{8})
%!      problem = 'detail field differs';
%!    end
%!    if ! isempty(problem)
%!      diffs(end + 1, :) = {f{4}, name, problem};
%!    end
%!  end
%!  printf('replay: %d R lines, END says %d, %d difference(s)\n', numel(rows), total, ...
%!         size(diffs, 1));
%!  for name = fieldnames(per)'
%!    printf('  %s: %d\n', name{1}, per.(name{1}));
%!  end
%!  for k = 1:min(10, size(diffs, 1))
%!    printf('  difference: line %s, function %s: %s\n', diffs{k, :});
%!  end
%!  if numel(rows) != total
%!    diffs(end + 1, :) = {'END', 'count', 'R line count differs from END'};
%!  end
%!endfunction

%!test
%! % Every R line has the status, bits and detail field of the Rust core.
%! if isempty(getenv('RICEMATH_FFTLOG_RESULTS'))
%!   error('test_replay:env', 'RICEMATH_FFTLOG_RESULTS is not set');
%! end
%! diffs = replay_all();
%! assert(size(diffs, 1), 0);

%!test
%! % The results file is not empty and the replayed function names are bound.
%! [rows, total] = read_results();
%! assert(numel(rows) > 0);
%! assert(numel(rows), total);
%! known = ricemath_fftlog_mex('functions');
%! names = unique(cellfun(@(f) strtok(f{4}, ':'), rows, 'UniformOutput', false));
%! % gaussian_pair has no C export; it is replayed through fht (the one listed exception).
%! missing = setdiff(names, [known(:).', {'gaussian_pair'}]);
%! assert(isempty(missing), strjoin(missing, ' '));

%!test
%! % With RICEMATH_FFTLOG_RESULTS unset the replay fails with a message naming it.
%! saved = getenv('RICEMATH_FFTLOG_RESULTS');
%! setenv('RICEMATH_FFTLOG_RESULTS', '');
%! try
%!   read_results();
%!   setenv('RICEMATH_FFTLOG_RESULTS', saved);
%!   assert(false);
%! catch caught
%!   setenv('RICEMATH_FFTLOG_RESULTS', saved);
%!   assert(! isempty(strfind(caught.message, 'RICEMATH_FFTLOG_RESULTS')));
%! end_try_catch

%!test
%! % A `-` field is none, not a hex number.
%! assert(isempty(parse_numbers('-')));
%! assert(numel(parse_numbers('3ff0000000000000,i8')), 2);
%! assert(typecast(bits_to_double('7ff8000000000001'), 'uint64'), uint64(9221120237041090561));
