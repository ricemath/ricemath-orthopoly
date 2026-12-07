import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, copyFileSync, mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const tools = ['aarch64-linux-gnu-gcc', 'c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck',
  'g++', 'gcc', 'go', 'gofumpt', 'goimports', 'golangci-lint', 'maturin', 'node',
  'python3', 'qemu-aarch64', 'ruff', 'rustup', 'staticcheck', 'tsc'];
const targets = ['aarch64-unknown-linux-gnu', 'thumbv7em-none-eabihf', 'wasm32-unknown-unknown'];

function checkWorkflowPins(folder) {
  let files;
  try { files = readdirSync(folder); } catch (error) {
    if (error.code === 'ENOENT') return;
    throw error;
  }
  for (const file of files.filter((name) => name.endsWith('.yml'))) {
    for (const line of readFileSync(join(folder, file), 'utf8').split('\n')) {
      if (!/^\s*(?:-\s*)?uses\s*:/.test(line)) continue;
      assert.match(line, /^\s*(?:-\s*)?uses: [\w.-]+\/[\w.-]+(?:\/[\w./-]+)?@[a-fA-F0-9]{40} # \S.*$/, `${file}: action must use a full commit hash and tag comment`);
    }
  }
}

if (process.argv[2] === '--check-workflows') {
  checkWorkflowPins(process.argv[3]);
} else {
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
  test('CI installs prerequisites, tests them, then runs the gate directly', () => {
    const workflow = readFileSync(join(root, '.github/workflows/release-ci.yml'), 'utf8');
    assert.match(workflow, /run: bash \.github\/workflows\/gate-setup\.sh[\s\S]*run: node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*run: nice -n 10 tools\/gate\.sh/);
    assert.doesNotMatch(workflow, /gate\.log|tee /);
    checkWorkflowPins(join(root, '.github/workflows'));
  });
  test('push and pull request CI runs the gate with pinned actions', () => {
    const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
    assert.match(workflow, /^name: gate$/m);
    assert.match(workflow, /^on: \[push, pull_request\]$/m);
    assert.match(workflow, /permissions:\n  contents: read/);
    assert.match(workflow, /jobs:\n  gate:\n    runs-on: ubuntu-24\.04/);
    assert.equal((workflow.match(/^  \w+:$/gm) ?? []).length, 1);
    assert.match(workflow, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt\n\s+rustup default 1\.100\.1/);
    assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
    assert.match(workflow, /node-version: 22/);
    assert.match(workflow, /go-version: '1\.26\.11'\n\s+cache: false/);
    assert.match(workflow, /run: bash \.github\/workflows\/gate-setup\.sh[\s\S]*run: node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*run: nice -n 10 tools\/gate\.sh/);
    checkWorkflowPins(join(root, '.github/workflows'));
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
  test('missing workflow folder passes', () => {
    checkWorkflowPins(join(root, 'target/nonexistent-workflow-folder'));
  });
}
