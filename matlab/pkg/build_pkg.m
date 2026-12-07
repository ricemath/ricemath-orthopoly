function tarball = build_pkg(out_dir, mex_file)
    % Build the Octave package tarball ricemath-orthopoly-<version>.tar.gz in out_dir.
    % The staging folder is made under out_dir; nothing is written into the source tree.
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    root = fileparts(fileparts(here));
    description = fileread(fullfile(here, 'DESCRIPTION'));
    version = regexp(description, 'Version:\s*(\S+)', 'tokens', 'once'){1};
    name = 'ricemath-orthopoly';
    stage = fullfile(out_dir, 'stage');
    pkg_dir = fullfile(stage, name);
    inst = fullfile(pkg_dir, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src', '*'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, inst);
    copyfile(fullfile(here, 'DESCRIPTION'), pkg_dir);
    copyfile(fullfile(root, 'LICENSE-MIT'), pkg_dir);
    copyfile(fullfile(root, 'LICENSE-APACHE'), pkg_dir);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(pkg_dir, 'COPYING'));
    write_index(fullfile(pkg_dir, 'INDEX'), root);
    tarball = fullfile(out_dir, [name, '-', version, '.tar.gz']);
    [status, output] = system(sprintf('tar -czf "%s" -C "%s" "%s"', tarball, stage, name));
    if status ~= 0
        error('build_pkg:tar', 'tar failed: %s', output);
    end
end

function write_index(index_file, root)
    % List the functions that gen_mex.py reports, one per line, under one category.
    [status, output] = system(sprintf('python3 -I "%s" --list', ...
                                      fullfile(root, 'tools', 'matlab', 'gen_mex.py')));
    if status ~= 0
        error('build_pkg:list', 'gen_mex.py --list failed: %s', output);
    end
    names = strsplit(strtrim(output), "\n");
    handle = fopen(index_file, 'w');
    fprintf(handle, 'orthopoly >> Orthogonal polynomials\nricemath.orthopoly\n');
    fprintf(handle, '  ricemath.orthopoly.%s\n', names{:});
    fclose(handle);
end
