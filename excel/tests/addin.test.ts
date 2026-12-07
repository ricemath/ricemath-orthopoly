import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

const tool = join(import.meta.dirname, "../tools/addin.mjs");
const real = join(import.meta.dirname, "..");

/** Copy the inputs of the tool to a temporary root. */
function copyRoot(): string {
  const dir = join(mkdtempSync(join(tmpdir(), "addin-")), "excel");
  for (const name of ["src", "generated", "manifest.xml", "package.json"]) {
    cpSync(join(real, name), join(dir, name), { recursive: true });
  }
  return dir;
}

function run(root: string, ...args: string[]): { status: number | null; text: string } {
  const r = spawnSync("node", [tool, ...args, "--root", root], { encoding: "utf8" });
  return { status: r.status, text: r.stdout + r.stderr };
}

function edit(path: string, from: string, to: string): void {
  const text = readFileSync(path, "utf8");
  assert.ok(text.includes(from), `${from} not found in ${path}`);
  writeFileSync(path, text.replace(from, to));
}

interface Metadata {
  functions: { id: string }[];
}
const metadata = (): Metadata =>
  JSON.parse(readFileSync(join(real, "generated/functions.json"), "utf8")) as Metadata;

await test("Given the sources, when --check runs, then functions.json is current", (): void => {
  const r = run(real, "functions-json", "--check");
  assert.equal(r.status, 0, r.text);
  assert.equal(metadata().functions.length, 45);
});

await test("Given one changed @param, when --check runs, then it names the function", (): void => {
  const root = copyRoot();
  const file = join(root, "src/functions.ts");
  edit(file, "@param n Dimensionless integer", "@param n Changed integer");
  const r = run(root, "functions-json", "--check");
  assert.notEqual(r.status, 0);
  assert.match(r.text, /CHEBYSHEV_T\b/);
});

await test("Given a @param without text, when generating, then it fails", (): void => {
  const root = copyRoot();
  const file = join(root, "src/functions.ts");
  edit(file, "@param n Dimensionless integer degree, 0..MAX_ORDER.", "@param n");
  const r = run(root, "functions-json");
  assert.notEqual(r.status, 0);
  assert.match(r.text, /CHEBYSHEV_T: @param n/);
});

await test("Given the manifest, when checked, then it passes", (): void => {
  const r = run(real, "check-manifest");
  assert.equal(r.status, 0, r.text);
});

await test("Given a wrong namespace, when checked, then it fails", (): void => {
  const root = copyRoot();
  const from = 'id="Functions.Namespace" DefaultValue="ORTHOPOLY"';
  edit(join(root, "manifest.xml"), from, 'id="Functions.Namespace" DefaultValue="OTHER"');
  const r = run(root, "check-manifest");
  assert.notEqual(r.status, 0);
  assert.match(r.text, /namespace/);
});

await test("Given a resource the build does not write, when checked, then it fails", (): void => {
  const root = copyRoot();
  edit(join(root, "manifest.xml"), "excel/src/register.js", "excel/src/missing.js");
  const r = run(root, "check-manifest");
  assert.notEqual(r.status, 0);
  assert.match(r.text, /missing\.js/);
});

await test("Given register.ts, when read, then its map holds every id and no other", (): void => {
  const source = readFileSync(join(real, "src/register.ts"), "utf8");
  const block = /const FUNCTIONS[^\n]*> = \{([\s\S]*?)\n\};/.exec(source)?.[1] ?? "";
  const keys = [...block.matchAll(/^\s+(\w+):/gm)].map((m): string => m[1] ?? "");
  const ids = metadata().functions.map((fn): string => fn.id);
  assert.deepEqual([...keys].sort(), [...ids].sort());
});
