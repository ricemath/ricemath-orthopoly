import { readFileSync } from "node:fs";

export interface Call {
  routine: string;
  args: string[];
  status: number;
  output: string;
}

export interface Fixture {
  columns: string[];
  rows: string[][];
}

const view = new DataView(new ArrayBuffer(8));

/** Turn 16 hex digits into a double; a `-` field is none and is never parsed as hex. */
export function fromBits(hex: string): number | undefined {
  if (hex === "-") return undefined;
  if (hex === "nan") return NaN;
  view.setBigUint64(0, BigInt("0x" + hex));
  return view.getFloat64(0);
}

/** Turn a double into 16 hex digits, or `nan`. */
export function toBits(value: number): string {
  if (Number.isNaN(value)) return "nan";
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}

/** Read the f64 `CALL` lines of the results file; other precisions are skipped. */
export function readResults(path: string): Call[] {
  const calls: Call[] = [];
  for (const line of readFileSync(path, "utf8").split("\n")) {
    const [tag, type, routine = "", args = "", status = "", output = ""] = line.split("\t");
    if (tag !== "CALL" || type !== "f64") continue;
    const split = args === "" ? [] : args.split(" ");
    calls.push({ routine, args: split, status: Number(status), output });
  }
  return calls;
}

/** Read a fixture file: `#` lines are skipped, fields are split at tabs. */
export function readFixture(path: string): Fixture {
  const lines = readFileSync(path, "utf8")
    .split("\n")
    .filter((line: string): boolean => line !== "" && !line.startsWith("#"))
    .map((line: string): string[] => line.split("\t"));
  return { columns: lines[0] ?? [], rows: lines.slice(1) };
}
