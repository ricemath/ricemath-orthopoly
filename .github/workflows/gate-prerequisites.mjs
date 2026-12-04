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
  function prerequisiteCase({ missingTool, missingTarget, rustupFails = false }) {
    const folder = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
    try {
      const bin = join(folder, 'bin');
      mkdirSync(bin);
      mkdirSync(join(folder, 'tools'));
      copyFileSync(join(root, 'tools/gate.sh'), join(folder, 'tools/gate.sh'));
      symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
      for (const tool of tools) {
        if (tool === missingTool) continue;
        let body = 'exit 0';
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
    assert.ok(result.stderr.includes(message), result.stderr);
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
