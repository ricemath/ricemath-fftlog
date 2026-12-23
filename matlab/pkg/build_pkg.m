function tarball = build_pkg(out_dir, mex_file)
    % BUILD_PKG  Build the Octave package tarball ricemath-fftlog-<version>.tar.gz.
    %
    % Usage:
    %   tarball = build_pkg(out_dir, mex_file)
    %
    % Inputs: out_dir is a folder for the staging folder and the tarball (it is made
    % when it does not exist); mex_file is the path of ricemath_fftlog_mex.mex.
    %
    % Output: tarball, the full path of the .tar.gz file.
    %
    % The function copies matlab/src, matlab/generated/+ricemath, the MEX file,
    % DESCRIPTION, an INDEX and both licence files into out_dir. It writes nothing
    % into the source tree.
    %
    % Copyright (c) 2026 Kevin J. Rice

    here = fileparts(mfilename('fullpath'));
    root = fileparts(fileparts(here));
    if ! isfile(mex_file)
        error('build_pkg:mex', 'the MEX file does not exist: %s', mex_file);
    end
    version = description_value(fullfile(here, 'DESCRIPTION'), 'Version');
    name = ['ricemath-fftlog-', version];
    if ! isfolder(out_dir)
        mkdir(out_dir);
    end
    stage = fullfile(out_dir, name);
    inst = fullfile(stage, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src', '*.m'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, inst);
    copyfile(fullfile(here, 'DESCRIPTION'), stage);
    copyfile(fullfile(root, 'LICENSE-MIT'), stage);
    copyfile(fullfile(root, 'LICENSE-APACHE'), stage);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(stage, 'COPYING'));
    write_index(fullfile(stage, 'INDEX'), root);
    tar_file = fullfile(out_dir, [name, '.tar']);
    tar(tar_file, name, out_dir);
    gzip(tar_file);
    delete(tar_file);
    tarball = fullfile(out_dir, [name, '.tar.gz']);
end

function value = description_value(file, key)
    % DESCRIPTION_VALUE  The text after "<key>: " in a DESCRIPTION file.
    text = fileread(file);
    token = regexp(text, ['(?m)^', key, ':\s*(.*?)\s*$'], 'tokens', 'once');
    if isempty(token)
        error('build_pkg:description', 'the key %s is not in %s', key, file);
    end
    value = token{1};
end

function write_index(file, root)
    % WRITE_INDEX  Write the INDEX file from the function list of gen_mex.py --list.
    script = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, output] = system(sprintf('python3 -I "%s" --list', script));
    if status != 0
        error('build_pkg:list', 'gen_mex.py --list failed: %s', output);
    end
    names = strsplit(strtrim(output), "\n");
    fid = fopen(file, 'w');
    fprintf(fid, 'ricemath-fftlog >> FFTLog transforms\n');
    fprintf(fid, 'ricemath.fftlog\n');
    for k = 1:numel(names)
        fprintf(fid, ' ricemath.fftlog.%s\n', names{k});
    end
    fclose(fid);
end
