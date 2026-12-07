import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

const repo = join(import.meta.dirname, "../..");
const MARKER = "<!-- expected output of excel/examples/example.ts -->";
const doc = (): string => readFileSync(join(repo, "docs/excel.md"), "utf8");
const source = readFileSync(join(repo, "excel/examples/example.ts"), "utf8");

interface Block {
  first: number; // 1-based document line of the first block line
  lines: string[];
}

/** The fenced block that starts on the line after `after`; throws when it is missing. */
function fenced(text: string, after: (line: string) => boolean, fence: string): Block {
  const lines = text.split("\n");
  const at = lines.findIndex(after);
  assert.ok(at >= 0, "docs/excel.md: block marker not found");
  assert.equal(lines[at + 1], fence, `docs/excel.md:${String(at + 2)}: expected ${fence}`);
  const end = lines.indexOf("```", at + 2);
  assert.ok(end > at, `docs/excel.md:${String(at + 2)}: block is not closed`);
  return { first: at + 3, lines: lines.slice(at + 2, end) };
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
  const wasm = process.env.RICEMATH_ORTHOPOLY_WASM;
  assert.ok(wasm, "RICEMATH_ORTHOPOLY_WASM must name the wasm module");
  const r = spawnSync(
    process.execPath,
    ["--experimental-strip-types", "--no-warnings", join(repo, "excel/examples/example.ts"), wasm],
    { encoding: "utf8" },
  );
  assert.equal(r.status, 0, r.stderr);
  return r.stdout.replace(/\n$/, "").split("\n");
}

const outputBlock = (text: string): Block =>
  fenced(text, (line: string): boolean => line === MARKER, "```text");
const sourceBlock = (text: string): Block =>
  fenced(text, (line: string): boolean => line === "The source:", "")
    .lines[0] === "```ts"
    ? fenced(text, (line: string): boolean => line === "The source:", "")
    : fenced(text, (line: string): boolean => line === "The source:", "```ts");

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
  const block = sourceBlock(doc());
  const ts = { first: block.first + 1, lines: block.lines.slice(1) };
  const problem = compare(ts, source.replace(/\n$/, "").split("\n"));
  assert.equal(problem, undefined, problem);
});

await test("Given functions.json, when the document is read, then it names every id", (): void => {
  const metadata = JSON.parse(
    readFileSync(join(repo, "excel/generated/functions.json"), "utf8"),
  ) as { functions: { id: string }[] };
  const text = doc();
  const missing = metadata.functions
    .map((fn: { id: string }): string => fn.id)
    .filter((id: string): boolean => !text.includes(`| \`ORTHOPOLY.${id}\` |`));
  assert.deepEqual(missing, []);
  assert.equal(metadata.functions.length, 45);
});

await test("Given the document, when read, then it has every section and no TODO", (): void => {
  const text = doc();
  for (const title of [
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(text.includes(`\n## ${title}\n`), `section ${title} is missing`);
  }
  assert.match(text, /## Build and sideload\n\nThese are owner steps\./);
  assert.doesNotMatch(text, /TODO/);
});
