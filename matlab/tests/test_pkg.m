function test_pkg()
    % TEST_PKG  Octave test: build the package, install it in a temporary prefix, call it.
    %
    % Usage:
    %   test('test_pkg')
    %
    % The test is the %!test block below this function. It needs the MEX file on the path.
    %
    % Copyright (c) 2026 Kevin J. Rice
    disp('run the tests with test(''test_pkg'') or run_tests()');
end

%!test
%! here = fileparts(which('test_pkg'));
%! pkg_dir = fullfile(fileparts(here), 'pkg');
%! old_path = addpath(pkg_dir);
%! mex_file = which('ricemath_fftlog_mex');
%! assert(! isempty(mex_file));
%! [old_prefix, old_arch] = pkg('prefix');
%! old_list = pkg('local_list');
%! work = tempname();
%! mkdir(work);
%! undo = @cleanup_pkg;
%! cleanup = onCleanup(@() undo(work, old_prefix, old_arch, old_list, old_path));
%! tarball = build_pkg(fullfile(work, 'out'), mex_file);
%! assert(isfile(tarball));
%! assert(! isempty(regexp(tarball, 'ricemath-fftlog-[0-9.]+\.tar\.gz$', 'once')));
%! prefix = fullfile(work, 'prefix');
%! mkdir(prefix);
%! pkg('prefix', prefix, prefix);
%! pkg('local_list', fullfile(work, 'octave_packages'));
%! evalc('pkg(''install'', ''-local'', tarball)');
%! evalc('pkg(''load'', ''ricemath-fftlog'')');
%! assert(ricemath.fftlog.hypot(3, 4), 5, 1e-15);
%! evalc('pkg(''unload'', ''ricemath-fftlog'')');
%! evalc('pkg(''uninstall'', ''ricemath-fftlog'')');
%! assert(! isfolder(fullfile(prefix, 'ricemath-fftlog-0.0.0')));

%!function cleanup_pkg(work, old_prefix, old_arch, old_list, old_path)
%!  pkg('prefix', old_prefix, old_arch);
%!  pkg('local_list', old_list);
%!  path(old_path);
%!  if isfolder(work)
%!    confirm_recursive_rmdir(false, 'local');
%!    rmdir(work, 's');
%!  end
%!endfunction
