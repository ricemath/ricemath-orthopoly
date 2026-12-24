// README test: run each example of wasm/js/README.md, compare its output with the block after it,
// and check the sections, the function sections and the links.
// Run: node --test wasm/tests/readme.mjs with RICEMATH_ORTHOPOLY_WASM=<module>. Default: wasm/js/orthopoly.wasm.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = fileURLToPath(new URL("../..", import.meta.url));
const jsDir = join(root, "wasm", "js");
const wasmPath = process.env.RICEMATH_ORTHOPOLY_WASM ?? join(jsDir, "orthopoly.wasm");
const text = await readFile(join(jsDir, "README.md"), "utf8");
const lines = text.split("\n");

const SECTIONS = ["## Install", "## Quick start", "## Functions", "## Errors", "## Number types", "## Measured inputs (uncertainty)", "## Accuracy",
  "## Release notes", "## Help", "## Technical notes"];

/** Each ```js block that a ```text block follows: the code and the output that the page shows. */
function examples() {
  const out = [];
  const re = /```js\n((?:(?!```)[\s\S])*)```\n\n```text\n([\s\S]*?)\n```\n/g;
  for (const m of text.matchAll(re)) out.push({ code: m[1], shown: m[2], at: text.slice(0, m.index).split("\n").length });
  return out;
}

test("each example of the page prints the output that the page shows", () => {
  const all = examples();
  assert.ok(all.length >= 50, `found only ${all.length} examples`);
  assert.ok(existsSync(wasmPath), `missing module ${wasmPath}`);
  const dir = mkdtempSync(join(tmpdir(), "orthopoly-readme-"));
  try {
    copyFileSync(join(jsDir, "orthopoly.js"), join(dir, "orthopoly.js"));
    copyFileSync(wasmPath, join(dir, "orthopoly.wasm"));
    const spec = JSON.stringify(pathToFileURL(join(dir, "orthopoly.js")).href);
    all.forEach(({ code, shown, at }, i) => {
      const source = code.replace('"@ricemath/orthopoly"', spec);
      assert.notEqual(source, code, `line ${at}: the example must import @ricemath/orthopoly`);
      writeFileSync(join(dir, `example${i}.mjs`), source);
      const r = spawnSync(process.execPath, [join(dir, `example${i}.mjs`)], { encoding: "utf8", timeout: 30_000 });
      assert.equal(r.status, 0, `line ${at}: ${r.stderr}`);
      assert.equal(r.stdout.trimEnd(), shown, `line ${at}: output differs`);
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("the page has a section for each function of the type declarations", async () => {
  const dts = await readFile(join(jsDir, "orthopoly.d.ts"), "utf8");
  const block = dts.match(/interface Routines<[^{]*\{([\s\S]*?)\n\}/)[1];
  const names = [...block.matchAll(/^\s*(\w+)\(/gm)].map((m) => m[1]);
  assert.ok(names.length >= 48);
  const headers = new Set(lines.filter((l) => l.startsWith("### ")).map((l) => l.slice(4).replaceAll("`", "")));
  assert.deepEqual(names.filter((n) => !headers.has(n)), []);
  // Each section has the parts of the row, in order.
  for (const name of names) {
    const start = lines.indexOf(`### \`${name}\``);
    const end = lines.findIndex((l, i) => i > start && l.startsWith("#"));
    const body = lines.slice(start, end < 0 ? undefined : end).join("\n");
    const at = ["**In plain words:**", "**Call:**", "**Inputs:**", "**Result:**", "**Errors:**", "**Example:**", "**Method:**"]
      .map((k) => body.indexOf(k));
    assert.ok(at.every((p, i) => p >= 0 && (i === 0 || p > at[i - 1])), `${name}: parts are missing or out of order`);
  }
});

test("the sections are in the order of the row", () => {
  const found = lines.filter((l) => /^## /.test(l));
  assert.deepEqual(found, SECTIONS);
  assert.ok(lines[0].startsWith("# @ricemath/orthopoly, for JavaScript and TypeScript"));
  assert.ok(lines[2].startsWith("**Languages:**"));
});

test("every link starts with https:// or is a # link inside the page", () => {
  const bad = [];
  lines.forEach((l, i) => {
    if (l.includes("ricemath-orthopoly-rust")) bad.push(`line ${i + 1}: names ricemath-orthopoly-rust: ${l}`);
    for (const m of l.matchAll(/\]\(([^)]*)\)/g)) if (!m[1].startsWith("https://") && !m[1].startsWith("#")) bad.push(`line ${i + 1}: link ${m[1]}`);
    for (const m of l.matchAll(/\b(?:http|ftp):\/\/\S+/g)) bad.push(`line ${i + 1}: link ${m[0]}`);
  });
  assert.deepEqual(bad, []);
  const anchors = new Set(lines.filter((l) => l.startsWith("### ")).map((l) => l.slice(4).replaceAll("`", "").toLowerCase()));
  for (const m of text.matchAll(/\]\(#([^)]*)\)/g)) assert.ok(anchors.has(m[1]), `no section for #${m[1]}`);
});
