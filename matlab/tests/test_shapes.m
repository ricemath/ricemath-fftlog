function test_shapes()
    % TEST_SHAPES  Octave tests of the slice, buffer and callback wrappers (part 2).
    %
    % Usage:
    %   test('test_shapes')
    %
    % The tests are the %!test blocks below this function.
    %
    % Copyright (c) 2026 Kevin J. Rice
    disp('run the tests with test(''test_shapes'') or run_tests()');
end

% The expected bits below come from one run of the Rust core through the C library.
%!test
%! % log_grid: caller buffer sized by n, returned as a column vector.
%! g = ricemath.fftlog.log_grid(2, 0.25, 3);
%! assert(size(g), [3 1]);
%! want = [...
%!   uint64(4609693633005519371), ...
%!   uint64(4611686018427387904), ...
%!   uint64(4612965155188146566)];
%! assert(typecast(g', 'uint64'), want);

%!test
%! % fht: slice input, output column of the same length.
%! r = ricemath.fftlog.fht([1; 2; 3; 4], 0.5, 0.1, 0, 0);
%! assert(size(r), [4 1]);
%! want = [...
%!   uint64(4608296485078853414), ...
%!   uint64(4610592842787351076), ...
%!   uint64(4614177854322531587), ...
%!   uint64(4615939136653900376)];
%! assert(typecast(r', 'uint64'), want);

%!test
%! % hankel_ogata: callback through mexCallMATLAB; result is the integral and the error estimate.
%! o = ricemath.fftlog.hankel_ogata(@(x) exp(-x), 0, 1, 4, 0.1);
%! assert(size(o), [2 1]);
%! want = [uint64(4600056257353467183), uint64(4591028322166417476)];
%! assert(typecast(o', 'uint64'), want);

%!test
%! % a bad length throws its identifier
%! try
%!   ricemath.fftlog.log_grid(2, 0.25, 0);
%!   assert(false);
%! catch err
%!   assert(err.identifier, 'ricemath:fftlog:length');
%! end

%!test
%! % an error in the user function reaches the caller with its own identifier
%! try
%!   ricemath.fftlog.hankel_ogata(@(x) error('my:id', 'boom'), 0, 1, 4, 0.1);
%!   assert(false);
%! catch err
%!   assert(err.identifier, 'my:id');
%! end

%!test
%! % a non-scalar result is a callback error
%! try
%!   ricemath.fftlog.hankel_ogata(@(x) [1 2], 0, 1, 4, 0.1);
%!   assert(false);
%! catch err
%!   assert(err.identifier, 'ricemath:fftlog:callback');
%! end
