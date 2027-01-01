import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const wrapperUrl = new URL('../js/orthopoly.js', import.meta.url);
const read = path => readFile(new URL(path, import.meta.url), 'utf8');
function sameNames(actual, expected, label) {
  const missing = expected.filter(name => !actual.includes(name));
  const extra = actual.filter(name => !expected.includes(name));
  assert.equal(missing.length + extra.length, 0,
    `${label}: missing [${missing.join(', ')}]; extra [${extra.join(', ')}]`);
  assert.equal(new Set(actual).size, actual.length, `${label}: duplicate names`);
}
function members(text, name) {
  const body = text.match(new RegExp(`^export interface ${name}(?:<[^\\n]+>)?(?: extends \\w+)? \\{([\\s\\S]*?)^\\}`, 'm'));
  assert.ok(body, `${name}: interface body missing`);
  return [...body[1].matchAll(/^\s*([A-Za-z_$][\w$]*)\s*(?:\(|:)/gm)].map(m => m[1]);
}
try {
  assert.equal(process.argv.length, 3, 'usage: node wasm/tests/check-types.mjs <module.wasm>');
  // Given strict lint options and adjacent declarations, when tsc checks the explicit
  // JavaScript source, then the implementation must pass without declaration shadowing.
  const { compilerOptions } = JSON.parse(await read('../../tools/lint/tsconfig.lint.json'));
  const options = Object.entries(compilerOptions)
    // Empty --types is not accepted on the CLI; an isolated type root also excludes ambient packages.
    .filter(([name]) => name !== 'types')
    .flatMap(([name, value]) => [
      `--${name}`, Array.isArray(value) ? value.join(',') : String(value),
    ]);
  const checked = spawnSync('tsc', [
    ...options, '--typeRoots', fileURLToPath(new URL('../js', import.meta.url)), fileURLToPath(wrapperUrl),
  ], { encoding: 'utf8', timeout: 30_000 });
  if (checked.error?.code === 'ENOENT') {
    console.log('SKIPPED: tsc is not installed; JavaScript strict types');
  } else {
    assert.ifError(checked.error);
    assert.equal(checked.status, 0, `JavaScript strict types: ${checked.stdout}${checked.stderr}`);
  }
  const js = await read('../js/orthopoly.js');
  assert.ok(!/^export\s+(?:\{|default\b)/m.test(js), 'unsupported export list or default export');
  const values = [...js.matchAll(/^export\s+(?:async\s+)?(?:function|const|let|class)\s+([A-Za-z_$][\w$]*)/gm)].map(m => m[1]);
  const wrapper = await import(wrapperUrl);
  sameNames(values, Object.keys(wrapper), 'wrapper value exports');
  const dts = await read('../js/orthopoly.d.ts');
  const declarations = [...dts.matchAll(/^export\s+(?:declare\s+)?(function|const|let|class|interface|type)\s+([A-Za-z_$][\w$]*)/gm)];
  const declaredValues = declarations.filter(m => ['function', 'const', 'let', 'class'].includes(m[1])).map(m => m[2]);
  sameNames(declaredValues, values, 'value declarations');
  const o = await wrapper.load(await readFile(process.argv[2]));
  // Measured overloads repeat a name: the unique names are the routines.
  const routines = [...new Set([...members(dts, 'Routines'), ...members(dts, 'NumberForms')])];
  for (const precision of ['f64', 'f32']) {
    sameNames(routines, Object.keys(o[precision]), `${precision} Routines`);
    assert.equal(routines.length, 174, `${precision}: expected 73 routines`);
  }
  sameNames(members(dts, 'Orthopoly'), Object.keys(o), 'Orthopoly');
  const pkg = JSON.parse(await read('../js/package.json'));
  assert.ok(!Object.hasOwn(pkg, 'private'), 'npm package must not be private');
  assert.equal(pkg.name, '@ricemath/orthopoly', 'package name');
  assert.equal(pkg.type, 'module', 'package type');
  assert.ok(!Object.hasOwn(pkg, 'dependencies'), 'package must have no dependencies field');
  console.log(`types check: ${values.length} exports, ${declarations.length} declarations, ${routines.length} members match`);
} catch (error) {
  console.error(`types check failed: ${error.message}`);
  process.exitCode = 1;
}
