function test_part1()
    % TEST_PART1  Octave tests of the MEX gateway and the generated wrappers (part 1).
    %
    % Usage:
    %   test('test_part1')
    %
    % The tests are the %!test blocks below this function.
    %
    % Copyright (c) 2026 Kevin J. Rice
    disp('run the tests with test(''test_part1'') or run_tests()');
end

% The expected bits below come from one run of the Rust core through the C library.
%!function bits = bits_of(x)
%!  bits = typecast(x, 'uint64');
%!endfunction

%!test
%! % ln (module scalar), atan2 (module scalar, two inputs), ln_gamma (complex result).
%! assert(bits_of(ricemath.fftlog.ln(2)), uint64(4604418534313441775));
%! assert(bits_of(ricemath.fftlog.atan2(1, 2)), uint64(4602023952714414927));
%! z = ricemath.fftlog.ln_gamma(1.5 + 0.5i);
%! assert(bits_of(real(z)), uint64(13820977509522932992));
%! assert(bits_of(imag(z)), uint64(4585157144910392896));

%!test
%! % Broadcast keeps the shape of the array input.
%! assert(size(ricemath.fftlog.hypot(ones(2, 3), 4)), [2 3]);
%! assert(size(ricemath.fftlog.hypot(4, ones(3, 2))), [3 2]);
%! assert(size(ricemath.fftlog.hypot(ones(2, 2, 2), ones(2, 2, 2))), [2 2 2]);
%! assert(isempty(ricemath.fftlog.hypot(zeros(0, 3), 1)));
%! assert(ricemath.fftlog.hypot([3 5], 4), [5 sqrt(41)], 1e-15);

%!test
%! % A single input calls the single export and gives single.
%! assert(class(ricemath.fftlog.ln(single(2))), 'single');
%! assert(class(ricemath.fftlog.ln(2)), 'double');

%!test
%! % The identifier and the detail text of a C status.
%! try
%!   ricemath.fftlog.reciprocal_center(0, 0);
%!   assert(false);
%! catch err
%!   assert(err.identifier, 'ricemath:fftlog:invalid');
%!   assert(! isempty(strfind(err.message, 'center')));
%! end_try_catch

%!test
%! % Argument checks of the gateway.
%! try
%!   ricemath.fftlog.fht_scratch_len(-1);
%!   assert(false);
%! catch err
%!   assert(err.identifier, 'ricemath:fftlog:invalid');
%! end_try_catch
%! try
%!   ricemath.fftlog.hypot(ones(2, 3), ones(3, 2));
%!   assert(false);
%! catch err
%!   assert(err.identifier, 'ricemath:fftlog:length');
%! end_try_catch

%!test
%! % The version equals the version of Cargo.toml.
%! root = fileparts(fileparts(fileparts(which('test_part1'))));
%! text = fileread(fullfile(root, 'Cargo.toml'));
%! tok = regexp(text, 'version = "([^"]*)"', 'tokens', 'once');
%! assert(ricemath.fftlog.version(), tok{1});

%!test
%! % Every bound function name has a wrapper and is known to the gateway.
%! root = fileparts(fileparts(fileparts(which('test_part1'))));
%! [status, out] = system(['python3 -I ', fullfile(root, 'tools', 'matlab', 'gen_mex.py'), ...
%!                         ' --list']);
%! assert(status, 0);
%! names = strsplit(strtrim(out), "\n");
%! known = ricemath_fftlog_mex('functions');
%! assert(sort(known(:))', sort(names));
%! for k = 1:numel(names)
%!   path = fullfile(root, 'matlab', 'generated', '+ricemath', '+fftlog', [names{k}, '.m']);
%!   assert(exist(path, 'file'), 2);
%! end
