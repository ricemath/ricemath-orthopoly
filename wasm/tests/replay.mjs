// Replay the Rust core transcript through every wrapper member, comparing exact bits.
import { createReadStream } from "node:fs";
import { readFile } from "node:fs/promises";
import { createInterface } from "node:readline";
import { load, OrthopolyError } from "../js/orthopoly.js";
const o = await load(await readFile(process.argv[2]));
const counts = { f64: 0, f32: 0 }, seen = { f64: new Set(), f32: new Set() };
const failures = [];
const camel = name => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
function codec(type) {
  const wide = type === "f64", d = new DataView(new ArrayBuffer(8));
  const decode = hex => {
    if (hex === "nan") return NaN;
    if (wide) { d.setBigUint64(0, BigInt("0x" + hex)); return d.getFloat64(0); }
    d.setUint32(0, Number.parseInt(hex, 16)); return d.getFloat32(0);
  };
  const bits = x => {
    if (Number.isNaN(x)) return "nan";
    if (wide) { d.setFloat64(0, x); return d.getBigUint64(0).toString(16).padStart(16, "0"); }
    d.setFloat32(0, x); return d.getUint32(0).toString(16).padStart(8, "0");
  };
  const arg = token => {
    const text = token.slice(1);
    switch (token[0]) {
      case "i": return Number(text);
      case "x": return decode(text);
      case "a": return text ? text.split(",").map(decode) : [];
      case "F": {
        const [name, a, b] = text.split(":");
        const f = { name: camel(name) };
        if (name === "gegenbauer") f.lambda = decode(a);
        if (name === "laguerre" || name === "jacobi") f.alpha = decode(a);
        if (name === "jacobi") f.beta = decode(b);
        return f;
      }
      case "o": return Object.fromEntries(text.split(";").map(pair => pair.split("=")));
      default: throw new Error("unknown argument token " + token);
    }
  };
  const output = (value, routine = "") => {
    if (value === undefined) return "";
    if (typeof value === "number") return (integerResults.has(routine) ? "i" + value : "x" + bits(value));
    if (typeof value === "boolean") return value ? "i1" : "i0";
    if (ArrayBuffer.isView(value)) return "a" + Array.from(value, bits).join(",");
    if (Array.isArray(value)) return value.map(output).join(" ");
    if ("alpha" in value) return [value.alpha, value.beta].map(output).join(" ");
    if ("n" in value && "m" in value) return `i${value.n} i${value.m}`;
    if ("value" in value || "re" in value) return Object.values(value).map(v => output(v)).join(" ");
    if ("nodes" in value) return [value.nodes, value.weights].map(output).join(" ");
    throw new Error("unknown result shape");
  };
  return { arg, output };
}
const integerResults = new Set(["zernikeFitWorkLen", "zernikeNmToOsa", "zernikeNmToNoll"]);
const codecs = { f64: codec("f64"), f32: codec("f32") };
// Replay one transcript: the Rust core results of the earlier functions arrive on standard input; the results for the
// associated Legendre and Zernike functions are in the file of the third argument.
async function replayTranscript(input, name) {
let lineNumber = 0, ended = false, calls = 0;
for await (const line of createInterface({ input, crlfDelay: Infinity })) {
  lineNumber++;
  const [tag, type, routine, args, expectedStatus, expectedOutput] = line.split("\t");
  const at = `${name} line ${lineNumber}: ${type} ${routine ?? ""}`;
  if (ended) { failures.push(`${at}: data after END`); continue; }
  if (tag === "END") {
    ended = true;
    if (!/^\d+$/.test(type) || Number(type) !== calls)
      failures.push(`${at}: END count mismatch`);
    continue;
  }
  if (tag !== "CALL" || !codecs[type] || line.split("\t").length !== 6) {
    failures.push(`${at}: malformed CALL`); continue;
  }
  counts[type]++;
  calls++;
  const member = camel(routine), c = codecs[type];
  let status = 0, output = "";
  try {
    if (typeof o[type][member] !== "function") throw new Error("unknown member " + member);
    seen[type].add(member);
    output = c.output(o[type][member](...(args ? args.split(" ").map(c.arg) : [])), member);
  } catch (error) {
    if (!(error instanceof OrthopolyError)) { failures.push(`${at}: ${error}`); continue; }
    status = error.status; output = "-";
  }
  if (String(status) !== expectedStatus || output !== expectedOutput)
    failures.push(`${at}: status ${status}/${expectedStatus}, output ${output === expectedOutput ? "equal" : "differs"}`);
}
if (!ended) failures.push(`${name}: missing END line`);
}
await replayTranscript(process.stdin, "transcript");
if (process.argv[3]) await replayTranscript(createReadStream(process.argv[3]), "special transcript");
else failures.push("missing the transcript of the associated Legendre and Zernike functions (third argument)");
// Scenario 'legendre and zernike replay': every function against the reference files of tests/, with the tolerance of the Rust tests.
const newMembers = ["assocLegendreP", "assocLegendrePWithDtheta", "assocLegendrePAll", "assocLegendrePOrthonormal", "assocLegendrePOrthonormalWithDtheta",
  "assocLegendrePOrthonormalAll", "assocLegendrePSchmidt", "assocLegendrePSchmidtWithDtheta", "assocLegendrePSchmidtAll", "complexSphericalHarmonic",
  "realSphericalHarmonic", "zernikeRadial", "zernikeRadialWithDerivative", "zernike", "zernikeWithGradient", "zernikeWavefront", "zernikeWavefrontWithGradient",
  "zernikeFit", "zernikeRms", "zernikeRmsTotal", "zernikeOsaToNm", "zernikeNollToNm", "zernikeNmToOsa", "zernikeNmToNoll", "zernikeFitWorkLen"];
for (const type of ["f64", "f32"])
  for (const member of newMembers)
    if (!seen[type].has(member)) failures.push(`${type}: new member ${member} is not in the replay`);
const fixtureRows = async (name, kind) => (await readFile(new URL(`../../tests/fixtures/${name}.tsv`, import.meta.url), "utf8"))
  .split("\n").filter(l => l && !l.startsWith("#")).map(l => l.split("\t")).filter(f => f[0] === kind);
const number = text => (text === "pi" ? Math.PI : Number(text));
const miss = (got, want, rel, abs) => Math.abs(got - want) / (Math.abs(want) * rel + abs);
let compared = 0;
const near = (what, got, want, rel, abs, slack = 1) => {
  compared++;
  if (!(miss(got, want, rel, abs) / slack <= 1)) failures.push(`reference ${what}: got ${got}, want ${want}`);
};
{
  const f64 = o.f64, names = ["assocLegendreP", "assocLegendrePOrthonormal", "assocLegendrePSchmidt"];
  for (const kind of ["val", "dth"]) for (const f of await fixtureRows("assoc_legendre", kind)) {
    const l = Number(f[1]), m = Number(f[2]), arg = number(f[3]);
    for (const [k, name] of names.entries()) {
      if (f[4 + k] === "NA") continue;
      for (const phase of ["condonShortley", "omitted"]) {
        const sign = phase === "omitted" && m % 2 === 1 ? -1 : 1, want = Number(f[4 + k]) * sign;
        const slack = kind === "val" ? (l >= 200 && Math.abs(arg) > 0.99 ? 50 : 1) : (l >= 200 ? 50 : 1);
        const got = kind === "val" ? f64[name](l, m, arg, { phase }) : f64[name + "WithDtheta"](l, m, arg, { phase }).dtheta;
        near(`${name} ${kind} l=${l} m=${m} arg=${f[3]}`, got, want, 2e-11, 1e-14, slack);
      }
    }
  }
  for (const f of await fixtureRows("zernike", "rad")) {
    const n = Number(f[1]), m = Number(f[2]), rho = number(f[3]);
    const { value, derivative } = f64.zernikeRadialWithDerivative(n, m, rho);
    near(`radial ${n} ${m} ${rho}`, value, number(f[4]), 1e-10, 1e-12);
    near(`radial slope ${n} ${m} ${rho}`, derivative, number(f[5]), 1e-10, 1e-12);
    if (f64.zernikeRadial(n, -m, rho) !== value) failures.push(`radial sign of m, ${n} ${m}`);
  }
  for (const f of await fixtureRows("zernike", "xy")) {
    const n = Number(f[1]), m = Number(f[2]), x = number(f[3]), y = number(f[4]);
    for (const [k, norm] of ["unit", "orthonormal"].entries()) {
      const g = f64.zernikeWithGradient(n, m, x, y, { norm }), w = f.slice(5 + 3 * k, 8 + 3 * k).map(number);
      [g.value, g.dx, g.dy].forEach((v, i) => near(`zernike ${norm} ${n} ${m} ${x} ${y} #${i}`, v, w[i], 1e-10, 1e-12));
      near(`zernike polar ${norm} ${n} ${m}`, f64.zernike(n, m, Math.hypot(x, y), Math.atan2(y, x), { norm }), w[0], 1e-10, 1e-12);
    }
  }
  for (const f of await fixtureRows("zernike", "ms")) {
    const n = Number(f[1]), m = Number(f[2]), j = f64.zernikeNmToOsa(n, m), c = new Array(j + 1).fill(0);
    c[j] = 1;
    near(`mean square ${n} ${m}`, f64.zernikeRmsTotal(c, { norm: "unit" }) ** 2, number(f[4]), 1e-12, 0);
  }
}
// Scenario 'legendre and zernike invalid input': the C ABI status comes back as an OrthopolyError, never a trap or another exception.
{
  const bad = [
    ["assocLegendreP", [2, 3, 0.5], 1], ["assocLegendreP", [2, 1, 2], 1], ["assocLegendreP", [2, 1, 0.5, { phase: "sideways" }], 1],
    ["assocLegendrePAll", [4294967295, 0.5], 2], ["realSphericalHarmonic", [2, 3, 0.5, 0.5], 1],
    ["zernikeRadial", [2, 0, 1.5], 1], ["zernike", [2, 1, 0.5, 0.5], 1], ["zernikeRms", [[]], 4],
    ["zernikeFit", [[0.1], [0.1, 0.2], [1], 1], 3], ["zernikeNmToOsa", [1, 2], 1], ["zernikeOsaToNm", [-1], 1],
  ];
  for (const type of ["f64", "f32"]) for (const [member, args, status] of bad) {
    try { o[type][member](...args); failures.push(`${type} ${member}: no error`); } catch (error) {
      if (!(error instanceof OrthopolyError) || error.status !== status) failures.push(`${type} ${member}: ${error?.status ?? error}, want status ${status}`);
    }
  }
}
// Generated F32/Ratio members are exercised by wasm/tests/number-forms.mjs.
// Scenario 'existing results unchanged': the replay above compares every earlier member bit for bit; the count includes the new members.
if (counts.f64 < 1000 || counts.f32 < 1000) failures.push("replay count is too small");
for (const type of ["f64", "f32"])
  for (const member of Object.keys(o[type]).filter(name => !/(F32|Ratio)$/.test(name)))
    if (!seen[type].has(member)) failures.push(`${type}: uncalled member ${member}`);
if (failures.length) {
  console.error(failures.slice(0, 20).join("\n"));
  process.exitCode = 1;
} else console.log(`wasm replay: ${counts.f64} f64 calls and ${counts.f32} f32 calls with equal bits; ${compared} reference values within tolerance`);
