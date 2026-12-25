// Add-in tooling: functions.json from the JSDoc, manifest check, build. Standard library only.
import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const args = process.argv.slice(2);
const rootAt = args.indexOf("--root");
const defaultRoot = join(dirname(fileURLToPath(import.meta.url)), "..");
const root = resolve(rootAt >= 0 ? (args.splice(rootAt, 2)[1] ?? ".") : defaultRoot);
const repo = dirname(root);
const [command, ...rest] = args;
// Files the build writes, relative to the build output root. Manifest URLs must name one of them.
const OUTPUTS = [
  "excel/src/functions.html",
  "excel/src/register.js",
  "excel/generated/functions.json",
  "excel/manifest.xml",
];

function fail(message) {
  console.error(`addin: ${message}`);
  process.exit(1);
}

function parseBlocks() {
  const found = [];
  const dir = join(root, "src");
  const pattern =
    /\/\*\*((?:(?!\*\/)[\s\S])*)\*\/\s*export function (\w+)\(([\s\S]*?)\)\s*:\s*([^{]+?)\s*\{/g;
  for (const file of readdirSync(dir)
    .filter((name) => name.endsWith(".ts"))
    .sort()) {
    const text = readFileSync(join(dir, file), "utf8");
    for (const m of text.matchAll(pattern)) {
      const lines = (m[1] ?? "").split("\n").map((l) => l.replace(/^\s*\*? ?/, "").trim());
      if (!lines.some((l) => l.startsWith("@customfunction"))) continue;
      found.push({ lines, signature: m[3] ?? "", returns: (m[4] ?? "").trim() });
    }
  }
  return found;
}

const kind = (type) => ({
  type: "number",
  dimensionality: /\[\]\[\]|Rows|Grid/.test(type) ? "matrix" : "scalar",
});

function buildFunctions() {
  return parseBlocks().map(({ lines, signature, returns }) => {
    const id = lines.find((l) => l.startsWith("@customfunction"))?.split(/\s+/)[1] ?? "";
    if (!id) fail("a @customfunction block has no name");
    const description = [];
    for (const l of lines) {
      if (l.startsWith("@")) break;
      if (l) description.push(l);
    }
    if (description.length === 0) fail(`${id}: the block has no description`);
    const docs = new Map();
    for (const l of lines) {
      const p = /^@param\s+(\w+)\s*(.*)$/.exec(l);
      if (p) docs.set(p[1], (p[2] ?? "").trim());
    }
    const parameters = signature
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean)
      .map((s) => {
        const optional = s.includes("=");
        const [name = "", type = ""] = s.split(/[:=]/).map((t) => t.trim());
        const text = docs.get(name);
        if (!text) fail(`${id}: @param ${name} has no text`);
        return { name, description: text, ...kind(type), ...(optional ? { optional } : {}) };
      });
    const result = lines.find((l) => l.startsWith("@returns"));
    if (!result || result.length <= "@returns".length) fail(`${id}: no @returns text`);
    return { id, name: id, description: description.join(" "), parameters, result: kind(returns) };
  });
}

function runFunctionsJson(check) {
  const expected = `${JSON.stringify({ functions: buildFunctions() }, null, 2)}\n`;
  const path = join(root, "generated", "functions.json");
  if (!check) {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, expected);
    return;
  }
  const have = (existsSync(path) ? readFileSync(path, "utf8") : "").split("\n");
  const want = expected.split("\n");
  for (let i = 0; i < Math.max(have.length, want.length); i++) {
    if (have[i] === want[i]) continue;
    let name = "(file start)";
    for (let j = Math.min(i, want.length - 1); j >= 0; j--) {
      const id = /^\s+"id": "(\w+)"/.exec(want[j] ?? "");
      if (id) {
        name = id[1] ?? name;
        break;
      }
    }
    fail(`functions.json differs at line ${i + 1} (function ${name}): run functions-json`);
  }
  console.log(`functions.json is current (${buildFunctions().length} functions)`);
}

function checkManifest() {
  const text = readFileSync(join(root, "manifest.xml"), "utf8").replace(/<!--[\s\S]*?-->/g, "");
  const stack = [];
  for (const m of text.matchAll(/<(\/?)([\w:.-]+)((?:"[^"]*"|'[^']*'|[^>"'])*?)(\/?)>/g)) {
    if (m[4]) continue;
    if (!m[1]) stack.push(m[2]);
    else if (stack.pop() !== m[2]) fail(`manifest is not well formed near </${m[2]}>`);
  }
  if (stack.length > 0) fail(`manifest is not well formed: <${stack.at(-1)}> is not closed`);
  const id = /<Id>([^<]*)<\/Id>/.exec(text)?.[1] ?? "";
  if (!/^[0-9a-f]{8}-([0-9a-f]{4}-){3}[0-9a-f]{12}$/i.test(id)) fail(`Id is not a GUID: ${id}`);
  const ns = /<bt:String id="Functions\.Namespace" DefaultValue="([^"]*)"/.exec(text)?.[1];
  if (ns !== "ORTHOPOLY") fail(`namespace must be ORTHOPOLY, found ${ns}`);
  const version = JSON.parse(readFileSync(join(root, "package.json"), "utf8")).version;
  const declared = /<Version>([^<]*)<\/Version>/.exec(text)?.[1];
  if (declared !== `${version}.0`) fail(`Version ${declared} must be ${version}.0`);
  for (const m of text.matchAll(/<bt:Url id="([^"]*)" DefaultValue="([^"]*)"/g)) {
    const path = m[2]?.replace(/^https:\/\/localhost:3000\//, "");
    if (!path || !OUTPUTS.includes(path)) {
      fail(`resource ${m[1]} names ${m[2]}, which the build does not write`);
    }
  }
  console.log("manifest is valid");
}

function run(cmd, cmdArgs) {
  const r = spawnSync(cmd, cmdArgs, { stdio: "inherit", cwd: repo });
  if (r.status !== 0) fail(`${cmd} failed`);
}

function build(out) {
  if (!out) fail("build needs an output directory");
  const dist = resolve(out);
  checkManifest();
  runFunctionsJson(true);
  run("tsc", ["-p", join(root, "tsconfig.json"), "--outDir", dist, "--rootDir", repo]);
  const copy = (from, to) => {
    if (!existsSync(from)) fail(`missing file ${from}`);
    mkdirSync(dirname(to), { recursive: true });
    cpSync(from, to);
  };
  copy(join(repo, "wasm/js/orthopoly.js"), join(dist, "wasm/js/orthopoly.js"));
  copy(join(root, "src/functions.html"), join(dist, "excel/src/functions.html"));
  copy(join(root, "generated/functions.json"), join(dist, "excel/generated/functions.json"));
  copy(join(root, "manifest.xml"), join(dist, "excel/manifest.xml"));
  const wasm = join(repo, "target/wasm/ricemath_orthopoly_wasm.wasm");
  if (existsSync(wasm)) copy(wasm, join(dist, "excel/src/ricemath_orthopoly_wasm.wasm"));
  else console.log("the wasm module is not built; skipping it");
  for (const file of OUTPUTS) {
    if (!existsSync(join(dist, file))) fail(`build did not write ${file}`);
  }
  console.log(`built ${dist}`);
}

if (command === "functions-json") runFunctionsJson(rest.includes("--check"));
else if (command === "check-manifest") checkManifest();
else if (command === "build") build(rest[0]);
else fail("usage: addin.mjs functions-json [--check] | check-manifest | build <out> [--root dir]");
