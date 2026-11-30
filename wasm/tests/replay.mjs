// Replay the Rust core transcript through every wrapper member, comparing exact bits.
import { readFile } from "node:fs/promises";
import { createInterface } from "node:readline";
import { load, OrthopolyError } from "../js/orthopoly.js";

const o = await load(await readFile(process.argv[2]));
const counts = { f64: 0, f32: 0 }, seen = { f64: new Set(), f32: new Set() };
const failures = [];
let lineNumber = 0, ended = false;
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
      default: throw new Error("unknown argument token " + token);
    }
  };
  const output = value => {
    if (value === undefined) return "";
    if (typeof value === "number") return "x" + bits(value);
    if (typeof value === "boolean") return value ? "i1" : "i0";
    if (ArrayBuffer.isView(value)) return "a" + Array.from(value, bits).join(",");
    if (Array.isArray(value)) return value.map(output).join(" ");
    if ("alpha" in value) return [value.alpha, value.beta].map(output).join(" ");
    if ("nodes" in value) return [value.nodes, value.weights].map(output).join(" ");
    throw new Error("unknown result shape");
  };
  return { arg, output };
}
const codecs = { f64: codec("f64"), f32: codec("f32") };
for await (const line of createInterface({ input: process.stdin, crlfDelay: Infinity })) {
  lineNumber++;
  const [tag, type, routine, args, expectedStatus, expectedOutput] = line.split("\t");
  const at = `line ${lineNumber}: ${type} ${routine ?? ""}`;
  if (ended) { failures.push(`${at}: data after END`); continue; }
  if (tag === "END") {
    ended = true;
    if (!/^\d+$/.test(type) || Number(type) !== counts.f64 + counts.f32)
      failures.push(`${at}: END count mismatch`);
    continue;
  }
  if (tag !== "CALL" || !codecs[type] || line.split("\t").length !== 6) {
    failures.push(`${at}: malformed CALL`); continue;
  }
  counts[type]++;
  const member = camel(routine), c = codecs[type];
  let status = 0, output = "";
  try {
    if (typeof o[type][member] !== "function") throw new Error("unknown member " + member);
    seen[type].add(member);
    output = c.output(o[type][member](...(args ? args.split(" ").map(c.arg) : [])));
  } catch (error) {
    if (!(error instanceof OrthopolyError)) { failures.push(`${at}: ${error}`); continue; }
    status = error.status; output = "-";
  }
  if (String(status) !== expectedStatus || output !== expectedOutput)
    failures.push(`${at}: status ${status}/${expectedStatus}, output ${output === expectedOutput ? "equal" : "differs"}`);
}
if (!ended) failures.push("missing END line");
for (const type of ["f64", "f32"])
  for (const member of Object.keys(o[type]))
    if (!seen[type].has(member)) failures.push(`${type}: uncalled member ${member}`);
if (failures.length) {
  console.error(failures.slice(0, 20).join("\n"));
  process.exitCode = 1;
} else console.log(`wasm replay: ${counts.f64} f64 calls and ${counts.f32} f32 calls with equal bits`);
