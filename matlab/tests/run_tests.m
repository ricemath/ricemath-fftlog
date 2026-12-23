function failures = run_tests()
    % RUN_TESTS  Run test() on every matlab/tests/test_*.m file and count the failures.
    %
    % Usage:
    %   failures = run_tests()
    %
    % Output: failures, the number of test blocks that failed (0 when all pass).
    %
    % Copyright (c) 2026 Kevin J. Rice

    folder = fileparts(mfilename('fullpath'));
    files = dir(fullfile(folder, 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        [~, name] = fileparts(files(k).name);
        [passed, total] = test(name, 'normal');
        failures = failures + (total - passed);
    end
    printf('run_tests: %d failure(s) in %d file(s)\n', failures, numel(files));
end
