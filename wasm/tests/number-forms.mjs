// Number-form coverage and conversion contracts, independently checked against the shared list.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, OrthopolyError } from "../js/orthopoly.js";

const o = await load(await readFile(process.argv[2]));
const rows = (await readFile(new URL('../../docs/number-forms.tsv', import.meta.url), 'utf8')).trimEnd().split('\n');
const header = rows.shift().split('\t');
const table = rows.map(line => Object.fromEntries(line.split('\t').map((v, i) => [header[i], v])));
const { default: examples } = await import("./number-form-examples.mjs");
const page = await readFile(new URL('../js/README.md', import.meta.url), 'utf8');
const camel = name => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase())
  .replace(/^gauss(Lobatto|Radau)Legendre$/, 'gauss$1Legendre');
const rounded = value => {
  if (typeof value === 'number') return Math.fround(value);
  if (ArrayBuffer.isView(value)) return Float32Array.from(value);
  if (Array.isArray(value)) return value.map(rounded);
  if (value && typeof value === 'object') return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, rounded(v)]));
  return value;
};
const input = value => {
  if (Array.isArray(value)) return value.map(input);
  if (value && typeof value === 'object' && 'num' in value) return value.den === "1" ? BigInt(value.num) : { num: BigInt(value.num), den: BigInt(value.den) };
  return value;
};

function verifyForms(api) {
  for (const row of table) {
    const base = camel(row.function);
    for (const [column, ending] of [['f32', 'F32'], ['ratio', 'Ratio']]) {
      for (const precision of ['f64', 'f32']) {
        const fn = api[precision][base + ending];
        if (row[column] === '-') { assert.equal(fn, undefined, base + ending); continue; }
        if (!api[precision][base]) {
          assert.ok(page.includes('`' + row.function + '`'), row.function + ': missing reason');
          continue;
        }
        assert.equal(typeof fn, 'function', base + ending);
        const example = examples[base];
        assert.ok(example, base + ': missing table example');
        const args = column === 'f32' ? example.single : example.ratio.map(input);
        const actual = fn(...args);
        const want = o.f64[base](...(column === 'f32' ? rounded(example.wide) : example.plain));
        assert.deepEqual(actual, column === 'f32' ? rounded(want) : want, precision + '.' + base + ending);
      }
    }
  }
}

test('Given the number-form list, when checked, then every form is callable or reasoned', () => verifyForms(o));

test('Given a missing generated form, when coverage runs, then it fails', () => {
  for (const precision of ['f64', 'f32']) for (const name of ['legendrePF32', 'legendrePRatio']) {
    const saved = o[precision][name];
    delete o[precision][name];
    try { assert.throws(() => verifyForms(o), new RegExp(name)); }
    finally { o[precision][name] = saved; }
  }
});

test('Given rounded ratio forms, when integers lose bits, then they are refused', () => {
  for (const precision of ['f64', 'f32']) {
    const r = o[precision];
    for (const bad of [9007199254740993n, -9007199254740993n, 1n << 63n, -(1n << 63n) - 1n]) {
      assert.throws(() => r.legendrePRatio(1, bad), OrthopolyError);
    }
    assert.equal(r.legendrePRatio(1, 9007199254740994n), 9007199254740994);
    assert.equal(r.legendrePRatio(1, { num: 1n, den: 3n }), 1 / 3);
    assert.equal(r.legendrePRatio(1, { num: 1n, den: -2n }), -0.5);
    assert.equal(r.legendrePRatio(1, { num: 9007199254740993n, den: 9007199254740992n }), 1);
    assert.throws(() => r.legendrePRatio(1, { num: 1n, den: 0n }), OrthopolyError);
    assert.throws(() => r.legendrePRatio(1, { num: 1, den: 2 }), OrthopolyError);
    assert.throws(() => r.legendrePRatio(1, 0.5), OrthopolyError);
    assert.equal(r.jacobiPRatio(1, 0n, { num: 0n, den: 1n }, { num: 1n, den: 2n }), 0.5);
    assert.throws(() => r.legendrePF32(1, 1e40), OrthopolyError);
    assert.throws(() => r.hermiteHF32(40, 10), OrthopolyError);
    assert.throws(() => r.chebyshevSeriesF32([1e40], 0.5), OrthopolyError);
    assert.equal(r.chebyshevSeriesRatio({ 0: 1n, 1: 2n, length: 2 }, 0n), 1);
    assert.equal(r.chebyshevSeriesF32({ 0: 1, 1: 2, length: 2 }, 0), 1);
    assert.equal(r.legendrePRatio(1, { num: -(1n << 63n), den: -(1n << 63n) }), 1);
    assert.equal(r.legendrePF32(1, 0.1), Math.fround(0.1));
  }
});
