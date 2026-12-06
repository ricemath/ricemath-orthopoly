function test_pkg()
    % Verify that build_pkg makes a package that installs and loads from a temporary prefix.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function restore_pkg(work, saved_prefix, saved_arch, saved_list, saved_path)
%! % Put the pkg settings back and remove the temporary folder.
%! try
%!     pkg('unload', 'ricemath-orthopoly');
%! catch
%! end
%! path(saved_path);
%! rehash();
%! pkg('prefix', saved_prefix, saved_arch);
%! pkg('local_list', saved_list);
%! if exist(work, 'dir') == 7
%!     confirm_recursive_rmdir(false, 'local');
%!     rmdir(work, 's');
%! end
%!endfunction

%!test
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! cargo = fileread(fullfile(root, 'Cargo.toml'));
%! cargo_version = regexp(cargo, 'version\s*=\s*"([^"]+)"', 'tokens', 'once'){1};
%! description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
%! assert(regexp(description, 'Version:\s*(\S+)', 'tokens', 'once'){1}, cargo_version);

%!test
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! mex_path = which('ricemath_orthopoly_mex');
%! assert(~isempty(mex_path), 'ricemath_orthopoly_mex is not on the path');
%! work = tempname();
%! mkdir(work);
%! [saved_prefix, saved_arch] = pkg('prefix');
%! saved_list = pkg('local_list');
%! saved_path = path();
%! cleanup = onCleanup(@() restore_pkg(work, saved_prefix, saved_arch, saved_list, saved_path));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! tarball = build_pkg(fullfile(work, 'out'), mex_path);
%! assert(exist(tarball, 'file'), 2);
%! mkdir(fullfile(work, 'prefix'));
%! pkg('prefix', fullfile(work, 'prefix'), fullfile(work, 'prefix'));
%! pkg('local_list', fullfile(work, 'octave_packages'));
%! pkg('install', '-local', tarball);
%! pkg('load', 'ricemath-orthopoly');
%! assert(ricemath.orthopoly.legendre_p(2, 0.5), -0.125);
%! pkg('unload', 'ricemath-orthopoly');
%! pkg('uninstall', 'ricemath-orthopoly');
