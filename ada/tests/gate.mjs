import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = fileURLToPath(new URL('../../', import.meta.url));
const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
const start = gate.indexOf('# Ada tools are optional.');
const end = gate.indexOf('\nstep "Python: ruff check', start);
assert.ok(start >= 0 && end > start);
const steps = gate.slice(start, end);

test('Given no gprbuild, when Ada gate runs, then all five tools skip and no source file appears', () => {
  const run = spawnSync('bash', ['-c', `
set -euo pipefail
step() { :; }
fail() { echo "$*" >&2; exit 1; }
command() {
  if [ "$1" = -v ] && [ "$2" = gprbuild ]; then return 1; fi
  builtin command "$@"
}
${steps}
printf 'GATE GREEN\\n'
`], { cwd: root, encoding: 'utf8', timeout: 10000 });
  assert.equal(run.status, 0, run.stderr);
  assert.deepEqual(run.stdout.trim().split('\n'), [
    'SKIPPED: gprbuild',
    'SKIPPED: gnatformat',
    'SKIPPED: gnatcheck',
    'SKIPPED: gnatprove',
    'SKIPPED: AUnit',
    'GATE GREEN',
  ]);
});

test('Given a present failing builder, when Ada gate runs, then the gate fails', () => {
  const run = spawnSync('bash', ['-c', `
set -euo pipefail
step() { :; }
fail() { exit 1; }
command() { return 0; }
nice() { return 17; }
${steps}
`], { cwd: root, encoding: 'utf8', timeout: 10000 });
  assert.equal(run.status, 17, run.stderr);
});
