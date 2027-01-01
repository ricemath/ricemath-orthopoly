import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, copyFileSync, mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const tools = ['aarch64-linux-gnu-gcc', 'c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck',
  'gnat', 'gprbuild', 'gprls', 'gnatformat', 'gnatcheck', 'gnatprove', 'AUnit',
  'g++', 'gcc', 'go', 'gofumpt', 'goimports', 'golangci-lint', 'maturin', 'node',
  'dotnet', 'javac', 'java', 'javadoc', 'python3', 'qemu-aarch64', 'R', 'Rscript', 'ruff', 'rustup', 'rustc', 'staticcheck', 'tsc',
  'gfortran', 'fpm', 'cobc', 'perl', 'podchecker', 'perlcritic', 'perltidy', 'prove', 'make',
  'mkoctfile', 'octave', 'mh_style', 'mh_lint', 'mh_metric', 'eslint', 'prettier',
  'x86_64-w64-mingw32-gcc', 'wine', 'bash', 'sh', 'git', 'find', 'sort', 'sed', 'grep',
  'awk', 'cat', 'cmp', 'cp', 'diff', 'dirname', 'basename', 'env', 'head', 'tail', 'mkdir', 'mktemp',
  'mv', 'tar', 'readlink', 'realpath', 'nice', 'rm', 'ls', 'cut', 'touch'];
const targets = ['aarch64-unknown-linux-gnu', 'thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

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
  // Given the gate job, when the workflow is checked, then it runs in the pinned shared image with a full checkout.
  const ci = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  const setup = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8');
  const toolInstall = /\b(apt-get|apt|rustup|npm|pip3?|cpanm|go install|cargo install|sudo|brew|curl|wget|dotnet tool|gem)\b/;
  test('the gate job uses the shared image by its sha256 digest', () => {
    assert.match(ci, /^    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[a-f0-9]{64}$/m);
    assert.match(ci, /^      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:5557d1f9c22cd1d53578b69a0788a82005e1a154366be87cf82aa0eedaad706c$/m);
  });
  test('the gate checkout has fetch-depth 0', () => {
    assert.match(ci, /uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n\s+with:\n\s+fetch-depth: 0\n/);
  });
  test('the gate job marks the workspace as a safe directory', () => {
    assert.match(ci, /run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"/);
  });
  test('gate-setup.sh installs no tool', () => {
    const recipe = setup.split('\n').filter((line) => !line.trimStart().startsWith('#')).join('\n');
    assert.doesNotMatch(recipe, toolInstall);
  });
  test('gate-setup.sh fetches the crates of each tracked Cargo.lock', () => {
    assert.match(setup, /for lock in \$\(git ls-files '\*Cargo\.lock'\); do/);
    assert.match(setup, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
  });
  test('a tool installation added to gate-setup.sh is caught', () => {
    assert.match(`${setup}sudo apt-get install -y gnat\n`, toolInstall);
  });

  function prerequisiteCase({ missingTool, missingTarget, rustupFails = false, missingHeader = false,
    missingPytest = false, missingTools = [], missingModule, aunitFails = false,
    aunitFallback = false, gnatcheckPlace = false, missingMsrv = false, missingJs = false, presentLanguages = [] } = {}) {
    const folder = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
    try {
      const bin = join(folder, 'bin');
      mkdirSync(bin);
      if (!missingHeader) writeFileSync(join(folder, 'Python.h'), '');
      mkdirSync(join(folder, 'tools'));
      for (const language of presentLanguages) {
        mkdirSync(join(folder, language));
        writeFileSync(join(folder, language, 'gate.sh'), '');
      }
      // Run the real prerequisite prefix only: no build or gate step is executed.
      const prefix = readFileSync(join(root, 'tools/gate.sh'), 'utf8').split('\n# A review names')[0];
      writeFileSync(join(folder, 'tools/gate.sh'), `${prefix}\nprintf 'PREREQUISITES OK\\n'\n`);
      writeFileSync(join(folder, 'Cargo.toml'), 'rust-version = "1.85"\n');
      if (!missingJs) {
        for (const name of ['typescript-eslint', '@types/node']) {
          mkdirSync(join(folder, '.local/share/ricemath-js-tools/node_modules', name), { recursive: true });
        }
      }
      for (const tool of tools) {
        if (tool === missingTool || missingTools.includes(tool) || (tool === 'AUnit' && aunitFallback)) continue;
        let body = 'exit 0';
        const module = missingModule || (missingPytest ? 'pytest' : 'absent_module');
        if (tool === 'python3') body = `if [[ $2 == *sysconfig* ]]; then printf '%s\\n' "${folder}"; elif [[ $2 == *"import ${module}"* ]]; then exit 1; else exit 0; fi`;
        if (tool === 'cargo') body = 'if [[ $2 == --version ]]; then exit 0; fi\necho "unexpected cargo invocation" >&2\nexit 73';
        if (tool === 'perl') body = `[[ $2 != *"use ${module};"* ]]`;
        if (tool === 'Rscript') body = `[[ $2 != *"'${module}'"* ]]`;
        if (tool === 'AUnit' && aunitFails) body = 'exit 1';
        if (tool === 'gprls' && aunitFallback) body = 'echo /usr/share/ada/adainclude/aunit/aunit.ads';
        if (tool === 'rustup') body = rustupFails ? 'exit 9' : `if [[ $1 == toolchain ]]; then ${missingMsrv ? 'exit 0' : 'echo 1.85.0-x86_64-unknown-linux-gnu'}; else printf '%s\\n' ${targets.filter((target) => target !== missingTarget).join(' ')}; fi`;
        const place = tool === 'gnatcheck' && gnatcheckPlace ? join(folder, '.local/opt/gnatcheck/gate-bin') : bin;
        mkdirSync(place, { recursive: true });
        const path = join(place, tool);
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
    assert.ok(result.stderr.includes(`MISSING TOOL: ${message}`), result.stderr);
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
  }

  for (const tool of tools) {
    test(`missing tool ${tool} fails before cargo`, () => {
      expectFailure(prerequisiteCase({ missingTool: tool }), tool);
    });
  }
  for (const target of targets) {
    test(`missing target ${target} fails before cargo`, () => {
      expectFailure(prerequisiteCase({ missingTarget: target }), `Rust target ${target}`);
    });
  }
  test('rustup failure is reported before cargo', () => {
    expectFailure(prerequisiteCase({ rustupFails: true }), 'Rust target aarch64-unknown-linux-gnu');
  });
  test('missing Python header fails before cargo', () => {
    expectFailure(prerequisiteCase({ missingHeader: true }), 'Python.h');
  });
  test('missing pytest fails before cargo', () => {
    expectFailure(prerequisiteCase({ missingPytest: true }), 'Python module pytest');
  });
  test('present language compilers are included in the aggregate failure', () => {
    const result = prerequisiteCase({ presentLanguages: ['kotlin', 'php', 'swift'], missingTool: 'cc' });
    for (const tool of ['kotlinc', 'php', 'swift', 'cc']) expectFailure(result, tool);
  });
  test('all missing programs are reported in one run', () => {
    const result = prerequisiteCase({ missingTools: ['cc', 'mkoctfile', 'wine'] });
    for (const tool of ['cc', 'mkoctfile', 'wine']) expectFailure(result, tool);
  });
  for (const options of [{}, { gnatcheckPlace: true }, { aunitFallback: true }]) {
    test(`complete prerequisites pass without builds: ${JSON.stringify(options)}`, () => {
      const result = prerequisiteCase(options);
      assert.equal(result.status, 0, result.stderr);
      assert.match(result.stdout, /PREREQUISITES OK/);
    });
  }
  test('an unusable AUnit is missing', () => {
    expectFailure(prerequisiteCase({ aunitFails: true }), 'AUnit');
  });
  for (const [module, label] of [['setuptools', 'Python module'], ['wheel', 'Python module'],
    ['FFI::Platypus 2.00', 'Perl module'], ['Test2::V0', 'Perl module'], ['testthat', 'R package']]) {
    test(`missing module ${module} fails before builds`, () => {
      expectFailure(prerequisiteCase({ missingModule: module }), `${label} ${module}`);
    });
  }
  test('missing MSRV fails before builds', () => {
    expectFailure(prerequisiteCase({ missingMsrv: true }), 'Rust toolchain 1.85.0');
  });
  test('missing JavaScript packages fail before builds', () => {
    const result = prerequisiteCase({ missingJs: true });
    expectFailure(result, 'JavaScript package typescript-eslint');
    expectFailure(result, 'JavaScript package @types/node');
  });
  for (const [folder, tool] of [['kotlin', 'kotlinc'], ['php', 'php'], ['swift', 'swift'], ['vb', 'dotnet']]) {
    test(`${folder} rejects a missing compiler in its standalone script`, () => {
      const line = readFileSync(join(root, folder, 'gate.sh'), 'utf8').split('\n')
        .find((text) => text.startsWith(`command -v ${tool} `));
      assert.ok(line);
      const result = spawnSync('/bin/bash', ['-c', `${line}\nexit 73`], {
        env: { PATH: '/nonexistent' }, encoding: 'utf8', timeout: 1000,
      });
      expectFailure(result, tool);
    });
  }
  test('gate has no missing-tool skip paths', () => {
    const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
    assert.doesNotMatch(gate, /\bhave(?:_go)?\b|qemu-aarch64-static/);
    const scripts = ['tools/gate.sh', 'tools/lint.sh', 'kotlin/gate.sh', 'php/gate.sh', 'swift/gate.sh', 'vb/gate.sh',
      ...readdirSync(join(root, 'tools/gate.d')).filter((name) => name.endsWith('.sh')).map((name) => `tools/gate.d/${name}`)];
    for (const script of scripts) {
      assert.ok(!/SKIPPED|NOT RUN/.test(readFileSync(join(root, script), 'utf8')), `${script} has a skipped check`);
    }
    assert.doesNotMatch(gate, /python:maturin|python:build/);
    const lint = readFileSync(join(root, 'tools/lint.sh'), 'utf8');
    assert.match(lint, /need mh_style mh_lint mh_metric \|\| return 1/);
    assert.doesNotMatch(lint, /SKIPPED/);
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
    assert.match(workflow, /container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[a-f0-9]{64}/);
    assert.doesNotMatch(workflow, /rustup|dtolnay\/rust-toolchain|setup-node|setup-go/);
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
