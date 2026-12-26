import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, copyFileSync, mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const tools = ['aarch64-linux-gnu-gcc', 'c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck',
  'gnat', 'gprbuild', 'gprls', 'gnatformat', 'gnatcheck', 'gnatprove', 'AUnit',
  'g++', 'gcc', 'go', 'gofumpt', 'goimports', 'golangci-lint', 'maturin', 'node',
  'dotnet', 'javac', 'java', 'javadoc', 'python3', 'qemu-aarch64', 'R', 'Rscript', 'ruff', 'rustup', 'staticcheck', 'tsc'];
const targets = ['aarch64-unknown-linux-gnu', 'thumbv7em-none-eabihf', 'wasm32-unknown-unknown'];

function checkWorkflowPins(folder) {
  let files;
  try { files = readdirSync(folder); } catch (error) {
    if (error.code === 'ENOENT') return;
    throw error;
  }
  for (const file of files.filter((name) => name.endsWith('.yml'))) {
    for (const line of readFileSync(join(folder, file), 'utf8').split('\n')) {
      // macos-13 and macos-14 are retired GitHub runners: a job on them never runs.
      assert.doesNotMatch(line, /\bmacos-1[34]\b/, `${file}: retired runner macos-13 or macos-14 is not allowed`);
      if (!/^\s*(?:-\s*)?uses\s*:/.test(line)) continue;
      assert.match(line, /^\s*(?:-\s*)?uses: [\w.-]+\/[\w.-]+(?:\/[\w./-]+)?@[a-fA-F0-9]{40} # \S.*$/, `${file}: action must use a full commit hash and tag comment`);
    }
  }
}

if (process.argv[2] === '--check-workflows') {
  checkWorkflowPins(process.argv[3]);
} else {
  // Given each gate prerequisite, when setup is checked, then its provider must exist.
  function checkSetup(setup, gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8')) {
    const recipe = setup.replace(/\\\n/g, ' ').split('\n')
      .map((line) => line.replace(/\s+#.*$/, '').trim()).filter((line) => !line.startsWith('#'));
    const requireRecipe = (name, pattern) => assert.ok(recipe.some((line) => pattern.test(line)),
      `setup: missing provider for ${name}`);
    // Ubuntu supplies the shell, core utilities, git, awk, grep, sed, diff and tar.
    // setup-node, setup-go and the Rust step supply these three toolchains.
    // The Ubuntu runner image ships the dotnet SDK.
    const providers = new Set([...tools, 'perl', 'podchecker', 'perlcritic', 'perltidy', 'prove',
      'mh_style', 'mh_lint', 'mh_metric', 'mkoctfile', 'octave', 'x86_64-w64-mingw32-gcc',
      'wine', 'eslint', 'prettier', 'javac', 'java', 'javadoc', 'dotnet']);
    const declared = [...gate.matchAll(/for tool in ([^;\n]+); do/g)]
      .flatMap((match) => match[1].split(/\s+/));
    for (const match of gate.matchAll(/require_tool "([\w+.-]+)"|command -v ([\w+.-]+)/g)) {
      declared.push(match[1] ?? match[2]);
    }
    for (const name of declared) assert.ok(providers.has(name), `setup: unknown gate tool ${name}`);
    const pythonModules = new Set(['sysconfig', 'shutil', 'pytest', 'setuptools', 'wheel']);
    for (const match of gate.matchAll(/python3 -c 'import (\w+)/g)) {
      assert.ok(pythonModules.has(match[1]), `setup: unknown Python module ${match[1]}`);
    }

    const installedTargets = recipe.filter((line) => line.startsWith('rustup target add ')).join(' ');
    const gateTargets = [...gate.matchAll(/for target in ([^;\n]+); do/g)]
      .flatMap((match) => match[1].split(/\s+/));
    const xllTarget = gate.match(/^XLL_TARGET=(\S+)$/m);
    if (xllTarget) gateTargets.push(xllTarget[1]);
    for (const target of gateTargets) {
      assert.ok(installedTargets.split(/\s+/).includes(target), `setup: missing provider for ${target}`);
    }
    const apt = recipe.find((line) => line.startsWith('sudo apt-get install ')) ?? '';
    const packages = apt.split(/\s+/).slice(4).map((item) => item.split('=')[0]);
    // These packages supply the commands, headers, sysroot and optional binding tools.
    for (const name of ['build-essential', 'clang-tidy', 'cppcheck', 'gcc-aarch64-linux-gnu',
      'libc6-dev-arm64-cross', 'python3-dev', 'python3-venv', 'python3-pip', 'qemu-user',
      'perl', 'cpanminus', 'octave', 'octave-dev', 'gcc-mingw-w64-x86-64', 'wine', 'openjdk-25-jdk']) {
      assert.ok(packages.includes(name), `setup: missing provider for ${name}`);
    }
    for (const [name, version] of [['Perl::Tidy', '20260826'], ['Perl::Critic', '1.156'],
      ['FFI::Platypus', '2.12'], ['Test2::Suite', '0.000162']]) {
      requireRecipe(name, new RegExp(`^cpanm .*--local-lib="\\$HOME/perl5" .*${name}@${version.replaceAll('.', '\\.')}($| )`));
    }
    for (const [name, version] of [['ruff', '0.17.6'], ['maturin', '1.16.0'],
      ['pytest', '9.2.0'], ['setuptools', '78.1.1'], ['wheel', '0.46.3'], ['miss-hit', '0.9.44']]) {
      requireRecipe(name, new RegExp(`^python3 -m pip install .* ${name}==${version.replaceAll('.', '\\.')}($| )`));
    }
    for (const [name, version] of [['typescript', '5.9.3'], ['eslint', '9.39.5'],
      ['prettier', '3.10.1'], ['typescript-eslint', '8.74.0'], ['@types/node', '22.20.7']]) {
      requireRecipe(name, new RegExp(`^npm install .*--prefix "\\$JS_TOOLS" .*${name}@${version.replaceAll('.', '\\.')}($| )`));
    }
    for (const [name, version] of [['mvdan.cc/gofumpt', 'v0.8.0'],
      ['golang.org/x/tools/cmd/goimports', 'v0.31.0'], ['honnef.co/go/tools/cmd/staticcheck', 'v0.8.2'],
      ['github.com/golangci/golangci-lint/v2/cmd/golangci-lint', 'v2.15.0']]) {
      assert.ok(recipe.includes(`go install ${name}@${version}`), `setup: missing provider for ${name}`);
    }
    for (const target of [...targets, 'x86_64-pc-windows-gnu']) {
      requireRecipe(target, new RegExp(`^rustup target add .*\\b${target}\\b`));
    }
    for (const component of ['rustfmt', 'clippy']) {
      requireRecipe(component, new RegExp(`^rustup component add .*\\b${component}\\b`));
    }
    for (const manifest of ['Cargo.toml', 'python/pyo3/Cargo.toml']) {
      assert.ok(recipe.includes(`cargo fetch --locked --manifest-path ${manifest}`),
        `setup: missing fetch for ${manifest}`);
    }
    assert.ok(recipe.includes('export PATH="$HOME/perl5/bin:$HOME/.cargo/bin:$HOME/.local/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin"'),
      'setup: local tools must take precedence');
  }

  const setup = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8');
  test('setup supplies the gate prerequisites at fixed language-tool versions', () => checkSetup(setup));
  test('a new gate tool needs a setup provider', () => {
    assert.throws(() => checkSetup(setup, 'for tool in new-checker; do\n  require_tool "$tool"\ndone'),
      /setup: unknown gate tool new-checker/);
  });
  test('a new Python module needs a setup provider', () => {
    assert.throws(() => checkSetup(setup, "python3 -c 'import new_module'"),
      /setup: unknown Python module new_module/);
  });
  test('a new gate target needs an install', () => {
    assert.throws(() => checkSetup(setup, 'for target in new-rust-target; do\n  require_target "$target"\ndone'),
      /setup: missing provider for new-rust-target/);
  });
  for (const manifest of ['Cargo.toml', 'python/pyo3/Cargo.toml']) {
    test(`setup fetch removal names ${manifest}`, () => {
      const changed = setup.replace(`cargo fetch --locked --manifest-path ${manifest}`, '');
      assert.throws(() => checkSetup(changed), (error) => error.message.includes(manifest));
    });
  }
  test('Perl formatter version and search path agree with setup', () => {
    const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
    assert.match(gate, /PATH="\$HOME\/perl5\/bin:\$PATH"/);
    assert.match(gate, /step "Perl: perltidy 20260826 -st shows no change"/);
    assert.match(gate, /\$Perl::Tidy::VERSION eq "20260826"/);
    assert.match(setup, /Perl::Tidy@20260826/);
  });

  // Given a removed install, when checked, then the error names that prerequisite.
  for (const name of ['Perl::Tidy', 'setuptools', 'wheel', 'eslint', 'prettier', 'typescript-eslint',
    '@types/node', 'openjdk-25-jdk', 'python3-venv', 'gcc-aarch64-linux-gnu', 'x86_64-pc-windows-gnu']) {
    test(`setup removal names ${name}`, () => {
      const changed = setup.replaceAll(name, 'removed-prerequisite');
      assert.throws(() => checkSetup(changed), (error) => error.message.includes(name));
    });
  }

  function prerequisiteCase({ missingTool, missingTarget, rustupFails = false, missingHeader = false, missingPytest = false }) {
    const folder = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
    try {
      const bin = join(folder, 'bin');
      mkdirSync(bin);
      if (!missingHeader) writeFileSync(join(folder, 'Python.h'), '');
      mkdirSync(join(folder, 'tools'));
      copyFileSync(join(root, 'tools/gate.sh'), join(folder, 'tools/gate.sh'));
      symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
      for (const tool of tools) {
        if (tool === missingTool) continue;
        let body = 'exit 0';
        if (tool === 'python3') body = `if [[ $2 == *sysconfig* ]]; then printf '%s\\n' \"${folder}\"; else exit ${missingPytest ? 1 : 0}; fi`;
        if (tool === 'cargo') body = 'echo "unexpected cargo invocation" >&2\nexit 73';
        if (tool === 'rustup') body = rustupFails ? 'exit 9' : `printf '%s\\n' ${targets.filter((target) => target !== missingTarget).join(' ')}`;
        const path = join(bin, tool);
        writeFileSync(path, `#!/bin/bash\n${body}\n`);
        chmodSync(path, 0o755);
      }
      return spawnSync('/bin/bash', [join(folder, 'tools/gate.sh')], {
        env: { HOME: folder, PATH: bin }, encoding: 'utf8', timeout: 5000,
      });
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  }

  function expectFailure(result, message) {
    assert.equal(result.status, 1, result.stderr);
    assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
  }

  for (const tool of tools) {
    test(`missing tool ${tool} fails before cargo`, () => {
      expectFailure(prerequisiteCase({ missingTool: tool }), `required tool ${tool} is not installed`);
    });
  }
  for (const target of targets) {
    test(`missing target ${target} fails before cargo`, () => {
      expectFailure(prerequisiteCase({ missingTarget: target }), `required Rust target ${target} is not installed (rustup target add ${target})`);
    });
  }
  test('rustup failure is reported before cargo', () => {
    expectFailure(prerequisiteCase({ rustupFails: true }), 'cannot list installed Rust targets');
  });
  test('missing Python header fails before cargo', () => {
    expectFailure(prerequisiteCase({ missingHeader: true }), 'required Python header Python.h is missing');
  });
  test('missing pytest fails before cargo', () => {
    expectFailure(prerequisiteCase({ missingPytest: true }), 'required Python module pytest is missing');
  });
  test('gate has no missing-tool skip paths', () => {
    const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
    assert.doesNotMatch(gate, /\bhave(?:_go)?\b|qemu-aarch64-static/);
    const skips = gate.split('\n').filter((line) => line.includes('SKIPPED'));
    assert.equal(skips.length, 11);
    assert.match(skips[0], /if \[ -z "\$C_FILES" \]; then echo "SKIPPED: no C files"/);
    // The five optional MATLAB steps may skip when their tool is missing.
    const matlabSkips = [
      /SKIPPED: \$tool is not installed/,
      /SKIPPED: mkoctfile is not installed/,
      /SKIPPED: clang-tidy is not installed/,
      /SKIPPED: cppcheck is not installed/,
      /SKIPPED: octave or mkoctfile is not installed/,
    ];
    matlabSkips.forEach((pattern, index) => assert.match(skips[index + 1], pattern));
    // The five XLL steps may skip when their tool or Rust target is missing.
    const xllSkips = [
      /SKIPPED: \$XLL_CC is not installed/,
      /SKIPPED: Rust target \$XLL_TARGET is not installed/,
      /SKIPPED: clang-tidy is not installed/,
      /SKIPPED: cppcheck is not installed/,
      /SKIPPED: wine is not installed/,
    ];
    xllSkips.forEach((pattern, index) => assert.match(skips[index + 6], pattern));
    assert.match(gate, /CGO_ENABLED=1 go test -race/);
  });
  test('release CI runs the template native, musl and emulated jobs', () => {
    const workflow = readFileSync(join(root, '.github/workflows/release-ci.yml'), 'utf8');
    for (const job of ['native', 'musl', 'emulated']) {
      assert.ok(workflow.includes(`\n  ${job}:\n`), `missing platform job ${job}`);
    }
    assert.match(workflow, /tags: \['v\*'\]/);
    assert.match(workflow, /workflow_dispatch:/);
    assert.doesNotMatch(workflow, /gate\.log|tee /);
    checkWorkflowPins(join(root, '.github/workflows'));
  });
  test('release CI tests the unpacked package in each job', () => {
    const workflow = readFileSync(join(root, '.github/workflows/release-ci.yml'), 'utf8');
    const jobs = workflow.slice(workflow.indexOf('\njobs:')).split(/\n(?=  \w+:\n)/).slice(1);
    assert.equal(jobs.length, 3);
    for (const job of jobs) {
      assert.match(job, /cargo package --no-verify --allow-dirty --locked/);
      assert.match(job, /tar -xzf/);
      assert.match(job, /package-test|cross test/);
    }
    const [native, musl, emulated] = jobs;
    for (const job of [native, musl, emulated]) {
      assert.match(job, /expected exactly one \.crate file/);
    }
    assert.match(native, /cygpath -u "\$pkg_dir"/);
    assert.match(native, /"\$RUNNER_OS" = Windows/);
    assert.match(musl, /\$\{CARGO_TARGET_DIR:-target\}\/package/);
    assert.match(emulated, /CROSS_CONFIG="\$GITHUB_WORKSPACE\/\.github\/cross\.toml" cross test/);
    const cross = readFileSync(join(root, '.github/cross.toml'), 'utf8');
    for (const target of ['i686-unknown-linux-gnu', 'armv7-unknown-linux-gnueabihf', 's390x-unknown-linux-gnu', 'riscv64gc-unknown-linux-gnu', 'powerpc64le-unknown-linux-gnu']) {
      assert.ok(cross.includes(`[target.${target}]`), `cross.toml lacks ${target}`);
    }
  });
  test('push and pull request CI runs the gate with pinned actions', () => {
    const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
    assert.match(workflow, /^name: gate$/m);
    assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
    assert.match(workflow, /permissions:\n  contents: read/);
    assert.match(workflow, /jobs:\n  gate:\n    runs-on: ubuntu-24\.04/);
    assert.equal((workflow.slice(workflow.indexOf('\njobs:')).match(/^  \w+:$/gm) ?? []).length, 1);
    assert.match(workflow, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt\n\s+rustup default 1\.100\.1/);
    assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
    assert.match(workflow, /node-version: '22\.22\.1'/);
    assert.match(workflow, /go-version: '1\.26\.11'\n\s+cache: false/);
    assert.match(workflow, /run: bash \.github\/workflows\/gate-setup\.sh[\s\S]*run: node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*run: nice -n 10 tools\/gate\.sh/);
    checkWorkflowPins(join(root, '.github/workflows'));
  });

  function wheelsCase(change = () => {}) {
    const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
    const check = gate.match(/step "wheels\.yml publishes only[^\n]*\npython3 -I - <<'PY'\n([\s\S]*?)\nPY\n/);
    assert.ok(check, 'gate must contain the wheels.yml publish step');
    const folder = mkdtempSync(join(tmpdir(), 'gate-wheels-'));
    try {
      mkdirSync(join(folder, '.github/workflows'), { recursive: true });
      const file = join(folder, '.github/workflows/wheels.yml');
      copyFileSync(join(root, '.github/workflows/wheels.yml'), file);
      change(file);
      return spawnSync('python3', ['-I', '-'], {
        input: check[1], cwd: folder, encoding: 'utf8', timeout: 5000,
      });
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  }

  test('real wheels.yml passes the publish step', () => {
    const result = wheelsCase();
    assert.equal(result.status, 0, result.stderr);
  });
  test('wheels.yml without the publish job fails the publish step', () => {
    const result = wheelsCase((file) => {
      const text = readFileSync(file, 'utf8');
      writeFileSync(file, text.slice(0, text.indexOf('\n  publish:')) + '\n');
    });
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /publish job is missing/);
  });
  test('wheels.yml with an unpinned action fails the publish step', () => {
    const result = wheelsCase((file) => {
      const text = readFileSync(file, 'utf8');
      writeFileSync(file, text.replace('pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3', 'pypa/gh-action-pypi-publish@v1.14.3'));
    });
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /not pinned/);
  });

  function releaseFilesCase(change = () => {}) {
    const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
    const check = gate.match(/step "release files: CITATION\.cff and \.zenodo\.json"\npython3 -I - <<'PY'\n([\s\S]*?)\nPY\n/);
    assert.ok(check, 'gate must contain the isolated release-file validation step');
    const folder = mkdtempSync(join(tmpdir(), 'gate-release-files-'));
    try {
      for (const file of ['CITATION.cff', '.zenodo.json']) {
        copyFileSync(join(root, file), join(folder, file));
      }
      change(folder);
      return spawnSync('python3', ['-I', '-'], {
        input: check[1], cwd: folder, encoding: 'utf8', timeout: 5000,
      });
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  }

  test('real release files pass the gate step', () => {
    const result = releaseFilesCase();
    assert.equal(result.status, 0, result.stderr);
  });
  for (const field of ['doi', 'date-released', 'orcid']) {
    test(`filled CITATION.cff ${field} fails the gate step`, () => {
      const result = releaseFilesCase((folder) => {
        const file = join(folder, 'CITATION.cff');
        writeFileSync(file, readFileSync(file, 'utf8') + `${field}: "filled"\n`);
      });
      assert.equal(result.status, 1, result.stderr);
      assert.match(result.stderr, /CITATION\.cff/);
    });
  }
  for (const field of ['doi', 'publication_date', 'orcid', 'title', 'license']) {
    test(`invalid .zenodo.json ${field} fails the gate step`, () => {
      const result = releaseFilesCase((folder) => {
        const file = join(folder, '.zenodo.json');
        const metadata = JSON.parse(readFileSync(file, 'utf8'));
        if (field === 'orcid') metadata.creators.push({ name: 'Rice, Kevin J.', orcid: 'filled' });
        else metadata[field] = 'filled';
        writeFileSync(file, JSON.stringify(metadata));
      });
      assert.equal(result.status, 1, result.stderr);
      assert.match(result.stderr, /\.zenodo\.json/);
    });
  }
  test('explicitly blank CFF owner fields pass the gate step', () => {
    const result = releaseFilesCase((folder) => {
      const file = join(folder, 'CITATION.cff');
      writeFileSync(file, readFileSync(file, 'utf8') + 'doi: ""\ndate-released: ""\norcid: ""\n');
    });
    assert.equal(result.status, 0, result.stderr);
  });
  test('malformed Zenodo JSON fails the gate step', () => {
    const result = releaseFilesCase((folder) => writeFileSync(join(folder, '.zenodo.json'), '{'));
    assert.equal(result.status, 1, result.stderr);
  });
  function cratePackageCase(listing, exitCode = 0) {
    const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
    const check = gate.match(/step "crates\.io package: file list and size"\npython3 -I - <<'PY'\n([\s\S]*?)\nPY\n/);
    assert.ok(check, 'gate must contain the crates.io package step');
    const folder = mkdtempSync(join(tmpdir(), 'gate-crate-package-'));
    try {
      mkdirSync(join(folder, 'bin'));
      writeFileSync(join(folder, 'list.txt'), listing.join('\n') + '\n');
      const stub = join(folder, 'bin', 'cargo');
      writeFileSync(stub, `#!/bin/sh\ncat "${join(folder, 'list.txt')}"\nexit ${exitCode}\n`);
      chmodSync(stub, 0o755);
      return spawnSync('python3', ['-I', '-'], {
        input: check[1], cwd: folder, encoding: 'utf8', timeout: 5000,
        env: { ...process.env, PATH: `${join(folder, 'bin')}:${process.env.PATH}` },
      });
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  }

  function repositoryList() {
    // The gate puts ~/.cargo/bin first on PATH; do the same here so cargo is found.
    const path = [join(process.env.HOME ?? '', '.cargo/bin'), process.env.PATH ?? ''].join(':');
    const result = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
      cwd: root, encoding: 'utf8', timeout: 50000, env: { ...process.env, PATH: path },
    });
    assert.equal(result.status, 0, result.stderr);
    return result.stdout.split('\n').filter(Boolean);
  }

  test('crates.io package: the list of this repository passes', () => {
    const result = cratePackageCase(repositoryList());
    assert.equal(result.status, 0, result.stderr);
    assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
  });
  test('crates.io package: an extra path fails and is named', () => {
    const result = cratePackageCase([...repositoryList(), 'tools/gate.sh']);
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /not allowed.*tools\/gate\.sh/);
  });
  test('crates.io package: a list without LICENSE-MIT fails', () => {
    const result = cratePackageCase(repositoryList().filter((path) => path !== 'LICENSE-MIT'));
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /missing.*LICENSE-MIT/);
  });
  test('crates.io package: a failing cargo fails', () => {
    const result = cratePackageCase(['Cargo.toml'], 1);
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /cargo package --list failed/);
  });
  // Trusted publishing contract: a tag v* starts the workflow; a manual start runs only the check job;
  // no stored secret; id-token: write only in publish-crate, which needs check, runs for a v tag and
  // uses the environment crates-io.
  function checkReleaseWorkflow(text) {
    assert.match(text, /^name: release$/m);
    assert.match(text, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:\n  contents: read\n/m);
    assert.equal((text.slice(text.indexOf('\njobs:\n')).match(/^ {2}[\w-]+:$/gm) ?? []).length, 2, 'only check and publish-crate jobs');
    assert.doesNotMatch(text, /secrets\./);
    assert.equal((text.match(/CARGO_REGISTRY_TOKEN/g) ?? []).length, 1, 'the token is set in one step only');
    assert.match(text, /CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}/);
    assert.equal((text.match(/id-token: write/g) ?? []).length, 1, 'id-token: write appears once');
    const [check, publish] = text.split(/^ {2}publish-crate:$/m);
    assert.ok(publish, 'job publish-crate is required');
    assert.match(check, /^ {2}check:\n {4}runs-on: ubuntu-24\.04$/m);
    assert.doesNotMatch(check, /id-token|environment:/);
    assert.doesNotMatch(check, /tools\/gate\.sh/);
    assert.match(check, /run: cargo package --locked\n*$/m);
    assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
    assert.match(publish, /^ {4}needs: check$/m);
    assert.match(publish, /^ {4}if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
    assert.match(publish, /^ {4}environment: crates-io$/m);
    assert.match(publish, /^ {4}permissions:\n {6}contents: read\n {6}id-token: write$/m);
    assert.match(publish, /id: exists[\s\S]*index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/);
    assert.match(text, /^  LIB_CRATE_INDEX_PATH: ri\/ce\/ricemath-orthopoly$/m);
    assert.match(publish, /^ {6}- run: cargo publish --locked\n {8}if: steps\.exists\.outputs\.found == 'false'\n {8}env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/m);
    for (const line of text.split('\n').filter((row) => /^\s*(?:-\s*)?uses:/.test(row))) {
      assert.match(line, /^\s*(?:-\s*)?uses: [\w.-]+\/[\w.-]+(?:\/[\w./-]+)?@[0-9a-f]{40} # \S.*$/);
    }
    assert.match(text, /^# Publishes to crates\.io when a v\* tag is pushed\. It uses trusted publishing: the job gets a\n# short-lived token from crates\.io through OpenID Connect, so no stored token is needed\.\n/);
  }
  test('release workflow: tag trigger, manual check, trusted publishing, pinned actions', () => {
    // Given the release workflow, when checked, then only the publish job holds id-token and no secret is stored.
    checkReleaseWorkflow(readFileSync(join(root, '.github/workflows/release.yml'), 'utf8'));
  });
  // Given a mutated release workflow, when checked, then the check rejects it.
  const releaseText = readFileSync(join(root, '.github/workflows/release.yml'), 'utf8');
  test('release workflow: a stored secret in the check job fails', () => {
    const mutated = releaseText.replace('  check:\n    runs-on: ubuntu-24.04\n',
      '  check:\n    runs-on: ubuntu-24.04\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n');
    assert.notEqual(mutated, releaseText);
    assert.throws(() => checkReleaseWorkflow(mutated));
  });
  test('release workflow: id-token write in the check job fails', () => {
    const mutated = releaseText.replace('  check:\n    runs-on: ubuntu-24.04\n',
      '  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n');
    assert.notEqual(mutated, releaseText);
    assert.throws(() => checkReleaseWorkflow(mutated));
  });
  test('release workflow: no crates-io environment fails', () => {
    const mutated = releaseText.replace('    environment: crates-io\n', '');
    assert.notEqual(mutated, releaseText);
    assert.throws(() => checkReleaseWorkflow(mutated));
  });
  for (const [name, line, passes] of [
    ['unpinned action', '      - uses: actions/checkout@v4', false],
    ['pinned action', '      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2', true],
  ]) {
    test(name, () => {
      const folder = mkdtempSync(join(tmpdir(), 'gate-pins-'));
      try {
        writeFileSync(join(folder, 'ci.yml'), `${line}\n`);
        const result = spawnSync(process.execPath, [fileURLToPath(import.meta.url), '--check-workflows', folder], { encoding: 'utf8', timeout: 5000 });
        assert.equal(result.status, passes ? 0 : 1, result.stderr);
      } finally {
        rmSync(folder, { recursive: true, force: true });
      }
    });
  }
  for (const [name, line, passes] of [
    ['retired macOS runner fails', '    runs-on: macos-13', false],
    ['retired macOS 14 runner fails', '          - runner: macos-14', false],
    ['current macOS runner passes', '          - runner: macos-15-intel', true],
  ]) {
    test(name, () => {
      const folder = mkdtempSync(join(tmpdir(), 'gate-runners-'));
      try {
        writeFileSync(join(folder, 'wheels.yml'), `${line}\n`);
        const result = spawnSync(process.execPath, [fileURLToPath(import.meta.url), '--check-workflows', folder], { encoding: 'utf8', timeout: 5000 });
        assert.equal(result.status, passes ? 0 : 1, result.stderr);
      } finally {
        rmSync(folder, { recursive: true, force: true });
      }
    });
  }
  test('missing workflow folder passes', () => {
    checkWorkflowPins(join(root, 'target/nonexistent-workflow-folder'));
  });
}
