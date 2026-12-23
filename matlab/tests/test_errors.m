function test_errors()
    % TEST_ERRORS  Octave tests of the two output forms for a C status.
    %
    % Usage:
    %   test('test_errors')
    %
    % The tests are the %!test blocks below this function. The fixtures hold only
    % status 0 rows, so each kind that a call can reach (invalid, length) is tested here.
    %
    % Copyright (c) 2026 Kevin J. Rice
    disp('run the tests with test(''test_errors'') or run_tests()');
end

%!test
%! % invalid, one-output form: throws with the identifier and the detail text.
%! try
%!   ricemath.fftlog.reciprocal_center(0, 0);
%!   assert(false);
%! catch caught
%!   assert(caught.identifier, 'ricemath:fftlog:invalid');
%!   assert(! isempty(strfind(caught.message, 'center')));
%! end_try_catch

%!test
%! % invalid, two-output form: no throw, result [], err holds the detail fields.
%! [r, err] = ricemath.fftlog.reciprocal_center(0, 0);
%! assert(isempty(r));
%! assert(err.status, 1);
%! assert(err.kind_name, 'invalid');
%! assert(! isempty(strfind(err.message, 'center')));
%! assert(! isempty(err.argument));
%! assert(! isempty(err.reason));
%! assert(strcmp(err.message, [err.argument, ': ', err.reason]));

%!test
%! % length, one-output form.
%! try
%!   ricemath.fftlog.hypot(ones(2, 3), ones(3, 2));
%!   assert(false);
%! catch caught
%!   assert(caught.identifier, 'ricemath:fftlog:length');
%! end_try_catch

%!test
%! % length, two-output form.
%! [r, err] = ricemath.fftlog.hypot(ones(2, 3), ones(3, 2));
%! assert(isempty(r));
%! assert(err.status, 2);
%! assert(err.kind_name, 'length');

%!test
%! % invalid, error form of a slice function with buffers.
%! [r, err] = ricemath.fftlog.fht_scratch_len(-1);
%! assert(isempty(r));
%! assert(err.kind_name, 'invalid');
%! assert(err.status, 1);

%!test
%! % A function with two results: the third output is err.
%! [a, b, err] = ricemath.fftlog.fht_u([1 2 3 4], [0 0 0 0], 0, 0.1, 0, 0);
%! assert(isempty(err));
%! assert(numel(a), 4);
%! [a, b, err] = ricemath.fftlog.fht_u([1 2 3 4], [0 0 0], 0, 0.1, 0, 0);
%! assert(isempty(a) && isempty(b));
%! assert(err.status > 0);

%!test
%! % Success in the two-output form gives err = [].
%! [r, err] = ricemath.fftlog.ln(2);
%! assert(isempty(err));
%! assert(r, log(2), 1e-15);
