// Maker of wasm/js/README.md. It writes the function sections from docs/pages/functions.md and
// wasm/js/orthopoly.d.ts, and it runs each example to get the printed output (no result is typed by hand).
// Run: node wasm/tests/build_readme.mjs <module.wasm>   (default: wasm/js/orthopoly.wasm)
import { spawnSync } from "node:child_process";
import { copyFileSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = fileURLToPath(new URL("../..", import.meta.url));
const jsDir = join(root, "wasm", "js");
const wasmPath = process.argv[2] ?? join(jsDir, "orthopoly.wasm");
const BASE = "https://github.com/ricemath/ricemath-orthopoly/blob/main/";
const read = (p) => readFileSync(join(root, p), "utf8");

const NUMBER_TYPES = `## Number types

Plain calls take JavaScript numbers. Orders, indices and counts stay integers. The existing
\`f64\` and \`f32\` interfaces keep their results and array types.

Both interfaces also offer names ending in \`F32\` and \`Ratio\`, as listed in the shared
[number-form table](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/number-forms.tsv). \`F32\` rounds each real input with
\`Math.fround\`, evaluates in double precision, and rounds each real result to single
precision. Lists return \`Float32Array\`. A finite input or result above the single
precision range is an error.

\`Ratio\` takes each real input as a \`bigint\` or \`{ num, den }\` with bigint parts.
One call can mix these forms. Lists can contain them too. Each integer and ratio part
must fit a signed 64-bit integer, from −9223372036854775808 to 9223372036854775807.
A zero denominator is an error. Integers that cannot be represented exactly as a
JavaScript number are refused, including \`9007199254740993n\` (2^53 + 1). Ratios are
rounded once to double precision. All current ratio forms in the table are rounded,
so their results are numbers (or the plain result structure), including on \`f32\`.
An exact ratio result would have bigint \`num\` and \`den\` parts; the current table has none.

\`\`\`js
import { load } from "@ricemath/orthopoly";
const o = await load();
console.log(o.f64.legendrePF32(1, 0.1));
console.log(o.f64.legendrePRatio(1, 1n));
console.log(o.f64.legendrePRatio(1, { num: 1n, den: 2n }));
\`\`\`

\`\`\`text
0.10000000149011612
1
0.5
\`\`\`

Forms marked \`-\` in the table are absent. This includes ratio forms for the \`All\`
functions, quadrature rules, recurrence coefficients and tables, \`stieltjes\`,
\`lanczos\`, and \`zernikeFit\`: the table provides no ratio form for their output buffers
or family structures. Index conversions and \`zernikeFitWorkLen\` have no real-number
forms. The Rust functions \`eval_batch\`, \`chebyshev_series_batch\` and
\`legendre_series_batch\` have no JavaScript binding: the current wasm ABI has no
batch entry point or caller-provided batch output buffer. Call the scalar or series
binding for each item. JavaScript converts supported lists before calling the
existing binding; these forms add no allocation to the Rust numerical library.
Use one module instance for one thread.

`;

// Fixed text: the Languages line and the footer come from tools/check_pages.py.
const py = read("tools/check_pages.py");
const pyOut = spawnSync("python3", ["-I", "-c",
  "import sys, runpy; m = runpy.run_path(sys.argv[1]); sys.stdout.write(m['LANGUAGES'] + '\\x00' + m['FOOTER'])",
  join(root, "tools/check_pages.py")], { encoding: "utf8" });
if (pyOut.status !== 0 || !py) throw new Error(pyOut.stderr);
const [LANGUAGES, FOOTER] = pyOut.stdout.split("\0");

// Parse the plain-language document.
const fdoc = read("docs/pages/functions.md");
const libWords = fdoc.match(/^## In plain words\n\n(.*?)\n\n/ms)[1];
const norm = (s) => s.toLowerCase().replace(/[^a-z0-9]/g, "");
const docSections = new Map();
for (const m of fdoc.matchAll(/^### (.+?)\n(.*?)(?=^#{1,3} |(?![\s\S]))/gms)) {
  const body = m[2];
  const part = (re) => (body.match(re) ?? [, ""])[1].trim();
  docSections.set(norm(m[1].replace(/`/g, "")), {
    words: part(/\*\*In plain words:\*\*(.*?)\n\s*\n/s),
    inputs: part(/\*\*Inputs:\*\*\n\n(.*?)\n\n\*\*Result/s).split("\n").filter((l) => l.startsWith("- ")),
    fails: part(/\*\*It fails when:\*\*\n\n(.*?)\n\n\*\*Method/s).split("\n").filter((l) => l.startsWith("- ")).map((l) => l.slice(2)),
    method: part(/\*\*Method:\*\*(.*?)(?:\n\s*\n|$)/s),
  });
}

// Parse the type declarations.
const dts = read("wasm/js/orthopoly.d.ts");
const routines = dts.match(/interface Routines<[^{]*\{(.*?)\n\}/s)[1];
const fns = [...routines.replace(/^.*Measured(?:Input|Result|Pair).*\n/gm, "").matchAll(/^\s*(\w+)\((.*?)\): (.*?);$/gm)].map((m) => ({
  name: m[1],
  ret: m[3],
  params: m[2] ? m[2].split(/,\s*(?=\w+:)/).map((p) => { const [n, t] = p.split(/:\s*/); return { n, t }; }) : [],
}));
const docKey = (n) => (n.startsWith("family") ? n : n);
const order = [...docSections.keys()];
fns.sort((a, b) => order.indexOf(norm(docKey(a.name))) - order.indexOf(norm(docKey(b.name))));

const LIMIT_COUNT = "Whole number from 1 to 1,048,577.";
const FAMILY_LIMITS = "`name` is `legendre`, `chebyshevT`, `chebyshevU`, `hermiteH`, `hermiteHe`, `laguerre`, `gegenbauer` or `jacobi`. `laguerre` and `jacobi` need `alpha`, and `jacobi` needs `beta`; each is finite and greater than -1. `gegenbauer` needs `lambda`, finite, greater than -1/2 and not 0.";
const isGauss = (f) => /^gauss/.test(f.name) && f.params.some((p) => p.n === "n") && f.name !== "gaussFromRecurrence";
const isAll = (f) => /All$/.test(f.name);

/** Meaning, unit and limits of one input; custom text for the inputs that differ in JavaScript. */
function inputRow(f, p, doc) {
  if (p.n === "family") return ["the family, as an object", "none", FAMILY_LIMITS];
  if (p.n === "count") {
    if (isAll(f)) return ["the number of orders to return; entry `k` of the result is order `k`", "none", LIMIT_COUNT];
    if (f.name === "recurrenceTable") return ["the number of steps to return; entry `k` of each result array is step `k`", "none", LIMIT_COUNT];
    return ["the number of coefficient pairs to return", "none", "Whole number from 1 up to the length of `nodes`."];
  }
  if (p.n === "n" && isGauss(f)) return ["the number of nodes of the rule", "none", "Whole number from 1 to 1,048,576."];
  if (f.name === "gaussFromRecurrence" && p.n === "alpha") return ["the first number of each recurrence pair", "unit of your variable", "Array of 1 to 1,048,576 finite numbers. `beta` has the same length."];
  if (f.name === "gaussFromRecurrence" && p.n === "beta") return ["the second number of each recurrence pair; entry 0 is the total mass", "unit of the weights", "Same length as `alpha`. Each entry is finite and greater than 0. Give the monic form, not the orthonormal form."];
  const bullet = doc.inputs.find((l) => l.includes("**`" + p.n + "`**"));
  if (!bullet) throw new Error(`no input text for ${f.name}.${p.n}`);
  const text = bullet.replace(/^- .*?\*\*: /, "").replace(/^- \*\*`\w+`\*\*[^:]*: /, "");
  const sentences = text.split(/(?<=\.) /);
  const unitSentence = sentences.find((s) => /unit/.test(s));
  let unit = "none";
  const um = unitSentence?.match(/unit of ([a-z ]+?)\./);
  if (um) unit = `unit of ${um[1]}`;
  const rest = sentences.slice(1).filter((s) => s !== unitSentence);
  if (unitSentence && /whole number/.test(unitSentence)) rest.unshift("Whole number.");
  let limits = rest.join(" ").replace(/`MAX_ORDER`/g, "`maxOrder`");
  if (p.n === "weights") limits += " Same length as `nodes`.";
  return [sentences[0].replace(/\.$/, "").replace(/ \(slice\)/, ""), unit, limits];
}

function resultText(f) {
  const n = f.name;
  if (f.ret === "void") return "Nothing (`undefined`). The call returns when the parameters are allowed.";
  if (f.ret === "boolean") return "`boolean`: `true` or `false`.";
  if (n === "familySupport") return "`[number, number]`: the low end and the high end of the range. An end can be `Infinity` or `-Infinity`. The unit is the unit of your variable.";
  if (f.ret === "[number, number]") return "`[number, number]`: the value and the slope. Both have no unit.";
  if (f.ret === "number") return n.endsWith("Series") ? "`number`: the value of the sum, in the unit of the curve." : "`number`: the value. It has no unit.";
  if (f.ret === "A") return "`Float64Array` (`Float32Array` for `f32`) with `count` entries. Entry `k` is the value for order `k`. It has no unit.";
  if (f.ret === "Coefficients") return "`Coefficients`, an object with two fields: `alpha` (`number`), the first number of the pair, and `beta` (`number`), the second number of the pair.";
  if (f.ret.startsWith("CoefficientTable")) {
    const tail = n === "recurrenceTable" ? "Entry `k` of each array is the pair for step `k`." : "`beta[0]` is the total mass.";
    return `\`CoefficientTable\`, an object with two fields: \`alpha\` and \`beta\`. Each is a \`Float64Array\` (\`Float32Array\` for \`f32\`) with \`count\` entries. ${tail}`;
  }
  if (f.ret.startsWith("Rule")) {
    const len = n === "gaussFromRecurrence" ? "the length of `alpha`" : "`n`";
    return `\`Rule\`, an object with two fields: \`nodes\` (the points, in the unit of your variable) and \`weights\` (the factors). Each is a \`Float64Array\` (\`Float32Array\` for \`f32\`) with ${len} entries.`;
  }
  throw new Error(`no result text for ${n}`);
}

function errorBullets(f, doc) {
  const out = [];
  for (const b of doc.fails) {
    let t = b;
    if (isAll(f)) t = t.replace("`out` is empty.", "`count` is 0.").replace(/`out` has more than 1,048,577 entries/, "`count` is above 1,048,577");
    else if (isGauss(f)) {
      if (/different length/.test(t)) continue;
      t = t.replace("`nodes` is empty.", "`n` is 0.").replace("`nodes` has more than 1,048,576 entries.", "`n` is above 1,048,576.");
    } else if (f.name === "recurrenceTable") {
      if (/different lengths/.test(t)) continue;
      t = t.replace("`alpha` is empty.", "`count` is 0.").replace("`alpha` has more than 1,048,577 entries.", "`count` is above 1,048,577.");
    } else if (f.name === "stieltjes" || f.name === "lanczos") {
      t = t.replace("`weights`, `alpha`, `beta` or `work` has a wrong length.", "`weights` has another length than `nodes`, or `count` is 0 or above the length of `nodes`.");
    } else if (f.name === "gaussFromRecurrence") {
      t = t.replace("`alpha` (the first list) is empty.", "`alpha` is empty.").replace("The five lists have different lengths.", "`alpha` and `beta` have different lengths.");
    }
    out.push(t.replace(/`MAX_ORDER`/g, "`maxOrder`").replace(/\(1,048,576\)/, "(1,048,576)"));
  }
  return out;
}

const VALUES = { n: "3", x: "0.5", alpha: "0.5", beta: "1.5", lambda: "1.5", count: "4", k: "2",
  family: '{ name: "jacobi", alpha: 0.5, beta: 1.5 }', coeffs: "[1, 2, 3]", nodes: "[0, 1, 2, 3]", weights: "[1, 1, 1, 1]" };
function exampleCode(f) {
  const head = 'import { load } from "@ricemath/orthopoly";\n\nconst o = await load();\n';
  if (f.name === "gaussFromRecurrence") {
    return head + 'const table = o.f64.recurrenceTable({ name: "legendre" }, 3);\nconsole.log(o.f64.gaussFromRecurrence(table.alpha, table.beta));\n';
  }
  const args = f.params.map((p) => VALUES[p.n]).join(", ");
  const call = `o.f64.${f.name}(${args})`;
  if (f.ret === "void") return head + `${call};\nconsole.log("the parameters are allowed");\n`;
  return head + `console.log(${call});\n`;
}

// Run examples in a scratch folder, as the README test does.
const tmp = mkdtempSync(join(tmpdir(), "orthopoly-build-"));
copyFileSync(join(jsDir, "orthopoly.js"), join(tmp, "orthopoly.js"));
copyFileSync(wasmPath, join(tmp, "orthopoly.wasm"));
let counter = 0;
function run(code) {
  const file = join(tmp, `example${counter++}.mjs`);
  writeFileSync(file, code.replace('"@ricemath/orthopoly"', JSON.stringify(pathToFileURL(join(tmp, "orthopoly.js")).href)));
  const r = spawnSync(process.execPath, [file], { encoding: "utf8", timeout: 30_000 });
  if (r.status !== 0) throw new Error(`example failed:\n${code}\n${r.stderr}`);
  return r.stdout.trimEnd();
}
const block = (code) => `\`\`\`js\n${code}\`\`\`\n\n\`\`\`text\n${run(code)}\n\`\`\`\n`;

const typeOf = (t) => (t === "A" ? "`Float64Array`" : "`" + t.replace(/\|/g, "\\|") + "`");
const sections = [];
const index = [];
for (const f of fns) {
  const doc = docSections.get(norm(f.name));
  if (!doc) throw new Error(`no document section for ${f.name}`);
  const sig = `${f.name}(${f.params.map((p) => `${p.n}: ${p.t}`).join(", ")}): ${f.ret}`;
  const args = f.params.map((p) => p.n).join(", ");
  const rows = f.params.map((p) => { const [m, u, l] = inputRow(f, p, doc); return `| \`${p.n}\` | ${typeOf(p.t)} | ${u} | ${m} | ${l} |`; });
  const errs = errorBullets(f, doc);
  const lines = [
    `### \`${f.name}\``, "",
    `- **In plain words:** ${doc.words}`, "",
    `- **Call:** \`o.f64.${f.name}(${args})\`. The TypeScript signature is \`${sig}\`.`,
    `  For single precision, call \`o.f32.${f.name}(${args})\`. It takes the same arguments, rounds the inputs to \`f32\` and returns \`Float32Array\` where \`f64\` returns \`Float64Array\`. A \`number\` result is a JavaScript number that holds an \`f32\` value.`,
    "- **Inputs:**", "",
  ];
  if (rows.length) lines.push("  | Name | Type | Unit | Meaning | Limits |", "  |---|---|---|---|---|", ...rows.map((r) => "  " + r));
  else lines.push("  The call has no inputs.");
  lines.push("", `- **Result:** ${resultText(f)}`, "- **Errors:**", "",
    errs.length ? "  The call throws `OrthopolyError` when:" : "  The call throws no `OrthopolyError`.", "");
  for (const e of errs) lines.push(`  - ${e}`);
  if (errs.length) lines.push("", "  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.");
  lines.push("", "- **Example:**", "", block(exampleCode(f)).trimEnd(), "", `- **Method:** ${doc.method}`, "");
  sections.push(lines.join("\n"));
  index.push(`| [\`${f.name}\`](#${norm(f.name)}) | ${doc.words.split(/(?<=\.) /)[0]} |`);
}

// Accuracy figures come from the validation report.
const report = JSON.parse(read("docs/validation-report.json"));
const worst = (type, key) => Math.max(...report.filter((r) => r.type === type).map((r) => r[key]));
const sci = (v) => v.toExponential(3);

// Release notes of this language.
const changelog = read("CHANGELOG.md");
const jsNotes = [...changelog.matchAll(/^## JavaScript (\S+) \((.*?)\)\n\n(.*?)(?=^## |(?![\s\S]))/gms)]
  .map((m) => `**${m[1]} (${m[2]})**\n\n${m[3].trim()}\n`).join("\n");

const quick = block(`import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.legendreP(3, 0.5));
const rule = o.f64.gaussLegendre(3);
console.log(rule.nodes);
console.log(rule.weights);
`);
const quickErr = block(`import { load, OrthopolyError } from "@ricemath/orthopoly";

const o = await load();
try {
  o.f64.gegenbauerC(3, 0, 0.5);
} catch (error) {
  if (!(error instanceof OrthopolyError)) throw error;
  console.log(\`status = \${error.status}, code = \${error.code}, input = \${error.input}\`);
}
`);

const page = `# @ricemath/orthopoly, for JavaScript and TypeScript

${LANGUAGES}

${libWords}

This package runs the library in WebAssembly. Every number comes from the packaged \`orthopoly.wasm\` file. The JavaScript code only passes values to the module and back. The package has type declarations for TypeScript.

## Install

\`\`\`sh
npm install @ricemath/orthopoly
\`\`\`

- Version: 0.1.1 is on npm (released 2026-12-11).
- Node: use Node 22 or later.
- Browsers: any browser that runs WebAssembly and ES modules.
- Format: the package is an ES module only. It has no CommonJS form.
- Import line: \`import { load } from "@ricemath/orthopoly";\`

## Quick start

**Node.** This program gets a value and a Gauss rule:

${quick}
**Node, an error.** A call with a wrong input throws \`OrthopolyError\`:

${quickErr}
**Browser.** Call \`load()\` with no argument. The function finds \`orthopoly.wasm\` at the URL next to \`orthopoly.js\` and fetches it. In Node, it reads the file from the same folder. A bundler can move the file. Then pass the bytes or a compiled module to \`load\`:

\`\`\`js
import { load } from "@ricemath/orthopoly";

const bytes = await (await fetch("/assets/orthopoly.wasm")).arrayBuffer();
const o = await load(bytes);
// Or pass a WebAssembly.Module:
// const o = await load(await WebAssembly.compileStreaming(fetch("/assets/orthopoly.wasm")));
\`\`\`

**TypeScript.** The types come with the package: \`load\` returns \`Promise<Orthopoly>\`. The call \`o.f64.legendreP(3, 0.5)\` has the type \`number\`.

\`load()\` returns \`{ version, maxOrder, exports, f64, f32 }\`. \`version\` is the version string of the module. \`maxOrder\` is the largest order (1,048,576). \`exports\` is the raw WebAssembly exports. The objects \`f64\` and \`f32\` have the same functions. The package also exports \`STATUS\`, \`OrthopolyError\` and \`WASM_FILE\`.

## Functions

Each function is a member of \`o.f64\` and of \`o.f32\`. The table is the index. Each name links to its section.

| Function | What it does |
|---|---|
${index.join("\n")}

${sections.join("\n")}
## Errors

A failed call throws \`OrthopolyError\`, a subclass of \`Error\`. Its fields are:

- \`status\`: the number of the status (see the table).
- \`code\`: the status name in lowercase, for example \`invalid_input\`.
- \`input\`: the name of the input that failed.
- \`reason\`: a short text with the cause.
- \`value\`: the value that failed, when it is a number.
- \`limit\`: the limit or the expected length, when there is one.

| Status | Value | Cause |
|---|---|---|
| \`OK\` | 0 | No error. |
| \`INVALID_INPUT\` | 1 | An input is NaN, infinite or outside its allowed range. |
| \`ORDER_TOO_LARGE\` | 2 | An order or a count is above the largest order. |
| \`LENGTH_MISMATCH\` | 3 | Two arrays must have the same length and do not. |
| \`EMPTY_SLICE\` | 4 | An array has no entry. |
| \`NO_CONVERGENCE\` | 5 | The method did not converge. |
| \`NULL_POINTER\` | 6 | The module got an empty address. |
| \`PANIC\` | 7 | The core stopped on an internal fault. |
| \`UNKNOWN_ERROR\` | 8 | An error with no other name. |
| \`UNKNOWN_FAMILY\` | 9 | The family is not known. |
| \`UNKNOWN_ROUTINE\` | 100 | The routine is not known. |

\`STATUS\` maps these names to the numbers. Two other errors can occur. A failed memory allocation throws \`RangeError\`. A Rust panic is a \`WebAssembly.RuntimeError\`.

${NUMBER_TYPES}## Measured inputs (uncertainty)

This section is separate from the plain calls above. You do not need it to use the package.

The nine value functions and the nine \`WithDerivative\` functions also accept a measured input. A measured input is a record \`{ value, stdDev }\`. You can mix records and plain numbers in the original argument order. The order \`n\` stays a plain number. The call returns \`value\`, \`stdDev\` and \`gradient\` (one partial derivative for each input, in argument order).

Side by side, with the same name:

\`\`\`js
const plain = o.f64.legendreP(3, 0.3);                             // number
const measured = o.f64.legendreP(3, { value: 0.3, stdDev: 0.01 }); // { value, stdDev, gradient, warnings }
// measured.value is bit for bit equal to plain.
\`\`\`

- A plain call is unchanged: the signatures, the types, the errors and the result bits are the same. The wrapper looks for records only when an argument is not a number.
- The inputs are independent. The call assumes that the errors of the inputs have no correlation.
- A \`stdDev\` of zero is exact. A call with only exact inputs returns \`stdDev\` 0.
- For correlated inputs, use the gradient with your own covariance matrix C: the variance of the result is gᵀ C g, where g is \`gradient\`.
- A \`WithDerivative\` call returns an array of two results (the value and the derivative). Its \`unavailable\` field lists each output that is \`null\`, with the reason. The other output is kept. A call with no output left throws.
- If the interval of two standard deviations leaves the valid range of an input, or is near a corner of the function, the result is complete and \`warnings\` has an entry with the kind \`near_limit\` and the name of the input. The wrapper also calls \`console.warn\`.
- A negative, infinite or NaN \`stdDev\` throws \`OrthopolyError\` with \`input\` equal to \`std_dev\`. An object that has a \`gradient\` field (a result of another uncertainty library) throws, because its correlations would be lost. An invalid nominal value throws the plain error.

## Accuracy

The repository has a report of measured errors for each function. It compares each result with a value from a high-precision calculation. The error is in units of \`eps\` times the size of the value: \`eps\` is the spacing of numbers of the type, and the size is the magnitude of the terms that make the value.
- Largest error for the value, type \`f64\`: ${sci(worst("f64", "max_o_err"))}. For the slope: ${sci(worst("f64", "max_d_err"))}.
- Largest error for the value, type \`f32\`: ${sci(worst("f32", "max_o_err"))}. For the slope: ${sci(worst("f32", "max_d_err"))}.

The report covers all 45 functions for both types. The measured cases are not a promise for each accepted input. The JavaScript results are bit for bit equal to the results of the Rust core on the inputs that were replayed.

Measured inputs use the same function names, as described above, so the separate C names have no JavaScript function.

Not in this language: chebyshev_t_u, chebyshev_t_propagate, chebyshev_t_with_derivative_u, chebyshev_t_with_derivative_propagate, chebyshev_u_with_derivative_u, chebyshev_u_with_derivative_propagate, gegenbauer_c_u, gegenbauer_c_propagate, gegenbauer_c_with_derivative_u, gegenbauer_c_with_derivative_propagate, hermite_h_u, hermite_h_propagate, hermite_h_with_derivative_u, hermite_h_with_derivative_propagate, hermite_he_u, hermite_he_propagate, hermite_he_with_derivative_u, hermite_he_with_derivative_propagate, jacobi_p_u, jacobi_p_propagate, jacobi_p_with_derivative_u, jacobi_p_with_derivative_propagate, laguerre_l_u, laguerre_l_propagate, laguerre_l_with_derivative_u, laguerre_l_with_derivative_propagate, gen_laguerre_l_u, gen_laguerre_l_propagate, gen_laguerre_l_with_derivative_u, gen_laguerre_l_with_derivative_propagate, legendre_p_u, legendre_p_propagate, legendre_p_with_derivative_u, legendre_p_with_derivative_propagate

## Release notes

${jsNotes}
The full list is in [CHANGELOG.md](${BASE}CHANGELOG.md).

## Help

If a call fails or a result looks wrong, [open an issue](https://github.com/ricemath/ricemath-orthopoly/issues).

## Technical notes

This part is for people who build or change the package.

- The package has three files: \`orthopoly.js\` (the wrapper), \`orthopoly.wasm\` (the module) and \`orthopoly.d.ts\` (the types). The wrapper copies arrays into the memory of the module and copies the results out. The numerical routines run in WebAssembly; number-form inputs are converted in JavaScript.
- The full description of the module interface, the build and the tests is in ${BASE}docs/wasm.md
- This page is built by \`wasm/tests/build_readme.mjs\`. The tool takes the plain words, the limits and the method of each function from \`docs/pages/functions.md\`, the types from \`orthopoly.d.ts\`, and the output of each example from a real run.
- The test \`wasm/tests/readme.mjs\` runs each example of this page and compares its output with the block after it. It also checks that each function of the type declarations has a section.
- The replay test \`wasm/tests/replay.mjs\` compares the results bit for bit with the Rust core on the fixture inputs.

${FOOTER}
`;
rmSync(tmp, { recursive: true, force: true });
writeFileSync(join(jsDir, "README.md"), page);
console.log(`wrote wasm/js/README.md: ${fns.length} functions`);
