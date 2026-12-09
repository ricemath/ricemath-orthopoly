// README test: run the Node example of wasm/js/README.md and check its sections and links.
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

const SECTIONS = ["# @ricemath/orthopoly", "## Install", "## Example (Node)", "## Example (browser)", "## Functions",
  "## Errors", "## Numbers and accuracy", "## Documentation", "## Licence"];

/** The text of the `// ` comment lines of an example, one output line each. */
function expectedOutput(/** @type {string} */ code) {
  return code.split("\n").filter((l) => /^\s*\/\/ /.test(l)).map((l) => l.replace(/^\s*\/\/ /, "")).join("\n");
}

test("the first Node example prints the output that its comments give", () => {
  const start = lines.indexOf("## Example (Node)");
  assert.ok(start >= 0);
  const open = lines.findIndex((l, i) => i > start && l === "```js");
  const close = lines.findIndex((l, i) => i > open && l === "```");
  const code = lines.slice(open + 1, close).join("\n");
  assert.ok(existsSync(wasmPath), `missing module ${wasmPath}`);
  const dir = mkdtempSync(join(tmpdir(), "orthopoly-readme-"));
  try {
    copyFileSync(join(jsDir, "orthopoly.js"), join(dir, "orthopoly.js"));
    copyFileSync(wasmPath, join(dir, "orthopoly.wasm"));
    const source = code.replace('"@ricemath/orthopoly"', JSON.stringify(pathToFileURL(join(dir, "orthopoly.js")).href));
    assert.notEqual(source, code, "the example must import @ricemath/orthopoly");
    writeFileSync(join(dir, "example.mjs"), source);
    const r = spawnSync(process.execPath, [join(dir, "example.mjs")], { encoding: "utf8", timeout: 30_000 });
    assert.equal(r.status, 0, r.stderr);
    assert.equal(r.stdout.trimEnd(), expectedOutput(code));
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("the sections are in the order of the row", () => {
  const found = lines.filter((l) => /^#{1,2} /.test(l));
  assert.deepEqual(found, SECTIONS);
});

test("every link starts with https:// and no line names the old repository", () => {
  const bad = [];
  lines.forEach((l, i) => {
    if (l.includes("ricemath-orthopoly-rust")) bad.push(`line ${i + 1}: names ricemath-orthopoly-rust: ${l}`);
    for (const m of l.matchAll(/\]\(([^)]*)\)/g)) if (!m[1].startsWith("https://")) bad.push(`line ${i + 1}: link ${m[1]}`);
    for (const m of l.matchAll(/\b(?:http|ftp):\/\/\S+/g)) bad.push(`line ${i + 1}: link ${m[0]}`);
  });
  assert.deepEqual(bad, []);
});
