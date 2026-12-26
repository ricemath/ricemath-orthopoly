import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { evaluate, setup } from "./page_examples.ts";

const repo = join(import.meta.dirname, "../..");
const MARKER = "<!-- expected output of excel/examples/example.ts -->";
const doc = (): string => readFileSync(join(repo, "docs/excel.md"), "utf8");
const SECTIONS =
  "Install|Quick start|Functions|Uncertainty (optional)|Errors|Number types|Accuracy|Release notes|Help|Technical notes";
/** The ids of the functions that are not a _U function: an id is a _U function when it ends with _U and the rest is another id. */
const plainIds = (ids: string[]): string[] =>
  ids.filter((id: string): boolean => !(id.endsWith("_U") && ids.includes(id.slice(0, -2))));
const source = readFileSync(join(repo, "excel/examples/example.ts"), "utf8");

interface Block {
  first: number; // 1-based document line of the first block line
  lines: string[];
}

/** The fenced block that opens on the first `fence` line after the `marker` line. */
function fenced(text: string, marker: string, fence: string): Block {
  const lines = text.split("\n");
  const at = lines.indexOf(marker);
  assert.ok(at >= 0, `docs/excel.md: marker ${marker} not found`);
  const open = lines.indexOf(fence, at + 1);
  const end = lines.indexOf("```", open + 1);
  assert.ok(open > at && end > open, `docs/excel.md:${String(at + 1)}: no ${fence} block`);
  return { first: open + 2, lines: lines.slice(open + 1, end) };
}

/** Compare a block with actual lines; the message names the first differing document line. */
function compare(block: Block, actual: string[]): string | undefined {
  const n = Math.max(block.lines.length, actual.length);
  for (let i = 0; i < n; i++) {
    if (block.lines[i] !== actual[i]) {
      return `docs/excel.md:${String(block.first + i)}: document has ${JSON.stringify(block.lines[i])}, actual is ${JSON.stringify(actual[i])}`;
    }
  }
  return undefined;
}

function exampleOutput(): string[] {
  const wasm = "target/wasm/ricemath_orthopoly_wasm.wasm"; /*TMP*/
  assert.ok(wasm, "RICEMATH_ORTHOPOLY_WASM must name the wasm module");
  const r = spawnSync(
    process.execPath,
    ["--experimental-strip-types", "--no-warnings", join(repo, "excel/examples/example.ts"), wasm],
    { encoding: "utf8" },
  );
  assert.equal(r.status, 0, r.stderr);
  return r.stdout.replace(/\n$/, "").split("\n");
}

const outputBlock = (text: string): Block => fenced(text, MARKER, "```text");
const sourceBlock = (text: string): Block => fenced(text, "The source:", "```ts");

await test("Given the example, when it runs, then its output equals the document block", (): void => {
  const problem = compare(outputBlock(doc()), exampleOutput());
  assert.equal(problem, undefined, problem);
});

await test("Given one changed output line, when compared, then the check names the line", (): void => {
  const text = doc();
  const block = outputBlock(text);
  const lines = text.split("\n");
  const target = block.first + 1; // second output line, 1-based
  lines[target - 1] = `${lines[target - 1] ?? ""}0`;
  const problem = compare(outputBlock(lines.join("\n")), exampleOutput());
  assert.ok(problem, "a changed line must be found");
  assert.match(problem, new RegExp(`^docs/excel\\.md:${String(target)}: `));
});

await test("Given the document, when read, then the ts block equals the example source", (): void => {
  const problem = compare(sourceBlock(doc()), source.replace(/\n$/, "").split("\n"));
  assert.equal(problem, undefined, problem);
});

await test("Given functions.json, when the document is read, then it names every id", (): void => {
  const json = readFileSync(join(repo, "excel/generated/functions.json"), "utf8");
  const fns = (JSON.parse(json) as { functions: { id: string }[] }).functions;
  const all = fns.map((f: { id: string }): string => f.id);
  const ids = plainIds(all);
  const text = doc();
  const unnamed = (id: string): boolean =>
    !text.includes(`| [\`ORTHOPOLY.${id}\`](#${id.toLowerCase()}) |`);
  assert.deepEqual(ids.filter(unnamed), []);
  assert.equal(ids.length, 69);
  assert.equal(all.length - ids.length, 18);
  const uncertain = all.filter((id: string): boolean => !ids.includes(id));
  assert.deepEqual(
    uncertain.filter((id: string): boolean => !text.includes(`\`${id}\``)),
    [],
    "the _U functions are named in the uncertainty section",
  );
});

await test("Given the document, when read, then it has every section and no TODO", (): void => {
  const text = doc();
  for (const title of SECTIONS.split("|")) {
    assert.ok(text.includes(`\n## ${title}\n`), `section ${title} is missing`);
  }
  assert.match(text, /node excel\/tools\/addin\.mjs build target\/excel\/dist/);
  assert.doesNotMatch(text, /TODO/);
});

await test("Given each excel block of the page, when replayed, then its output equals the next text block", async (): Promise<void> => {
  const wasm = "target/wasm/ricemath_orthopoly_wasm.wasm"; /*TMP*/
  assert.ok(wasm, "RICEMATH_ORTHOPOLY_WASM must name the wasm module");
  await setup(wasm);
  const lines = doc().split("\n");
  let checked = 0;
  for (let i = 0; i < lines.length; i++) {
    if (lines[i] !== "```excel") continue;
    const formula = lines[i + 1] ?? "";
    const open = lines.indexOf("```text", i + 2);
    const end = lines.indexOf("```", open + 1);
    assert.ok(
      open > i && end > open,
      `docs/excel.md:${String(i + 1)}: no text block after the formula`,
    );
    assert.deepEqual(
      lines.slice(open + 1, end),
      evaluate(formula),
      `docs/excel.md:${String(i + 2)}: ${formula}`,
    );
    checked++;
  }
  assert.ok(checked >= 69, "every function has an example");
});

await test("Given the document, when read, then each function has a section with the fixed parts", (): void => {
  const json = readFileSync(join(repo, "excel/generated/functions.json"), "utf8");
  const ids = plainIds(
    (JSON.parse(json) as { functions: { id: string }[] }).functions.map((f) => f.id),
  );
  const text = doc();
  for (const id of ids) {
    const at = text.indexOf(`\n### ${id.toLowerCase()}\n`);
    assert.ok(at >= 0, `section ${id} is missing`);
    const next = text.indexOf("\n## ", at);
    const part = text.slice(at, next < 0 ? undefined : next);
    for (const label of [
      "In plain words",
      "Call",
      "Inputs",
      "Result",
      "Errors",
      "Example",
      "Method",
    ]) {
      assert.ok(part.includes(`**${label}:**`), `${id}: ${label} is missing`);
    }
  }
});
