import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import type { SpawnSyncReturns } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, OrthopolyError, STATUS } from "../../wasm/js/orthopoly.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import {
  chebyshev_t,
  chebyshev_t_with_derivative,
  chebyshev_t_all,
  chebyshev_u,
} from "../src/functions.ts";

await test("Given no engine, when read, then initialization fails", (): void => {
  assert.throws((): void => {
    engine();
  }, /engine/i);
});
const path = process.env.RICEMATH_ORTHOPOLY_WASM;
assert.ok(path, "RICEMATH_ORTHOPOLY_WASM must name the wasm module");
const wrapper = await load(await readFile(path));
setEngine(wrapper);

await test("Given wasm, when dispatched, then all four functions match f64 bits", (): void => {
  for (const x of [-1.5, -1, -0, 0.25, 1, 1.5]) {
    for (const n of [0, 1, 2, 17]) {
      assert.equal(chebyshev_t(n, x), wrapper.f64.chebyshevT(n, x));
      assert.deepEqual(chebyshev_t_with_derivative(n, x), [
        wrapper.f64.chebyshevTWithDerivative(n, x),
      ]);
      assert.equal(chebyshev_u(n, x), wrapper.f64.chebyshevU(n, x));
    }
    assert.deepEqual(
      chebyshev_t_all(x, [
        [0, 0],
        [0, 0],
      ]),
      Array.from(wrapper.f64.chebyshevTAll(x, 4), (value: number): number[] => [value]),
    );
  }
});

await test("Given invalid inputs, when called, then NUM names the input", (): void => {
  for (const n of [-1, 0.5, NaN, Infinity, wrapper.maxOrder + 1]) {
    assert.throws((): number => chebyshev_t(n, 0), /#NUM!.*n/);
  }
  assert.throws((): number => chebyshev_u(1, NaN), /#NUM!.*x/);
  assert.throws((): number[][] => chebyshev_t_all(0, []), /#VALUE!/);
});

await test("Given errors, when mapped, then factory receives codes and other exceptions pass", (): void => {
  const other = new Error("other");
  assert.throws(
    (): never =>
      call((): never => {
        throw other;
      }),
    (error: unknown): boolean => error === other,
  );
  setErrorFactory((code, message): Error => Object.assign(new Error(message), { code }));
  for (const status of [STATUS.INVALID_INPUT, STATUS.ORDER_TOO_LARGE, STATUS.NO_CONVERGENCE]) {
    assert.throws(
      (): never =>
        call((): never => {
          throw new OrthopolyError(status, undefined, "x");
        }),
      (error: unknown): boolean =>
        error instanceof Error &&
        "code" in error &&
        error.code === (status === STATUS.INVALID_INPUT ? "#NUM!" : "#VALUE!") &&
        error.message.includes("x"),
    );
  }
});

await test("Given no value, when mapped, then NUM preserves the input name", (): void => {
  assert.throws(
    (): never =>
      call((): never => {
        throw new OrthopolyError(STATUS.UNKNOWN_ERROR, "no_value", "x");
      }),
    (error: unknown): boolean =>
      error instanceof Error &&
      "code" in error &&
      error.code === "#NUM!" &&
      error.message.includes("x"),
  );
});

const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");

const helpers = gate.slice(gate.indexOf("fail() {"), gate.indexOf("# Only packages present"));
const prerequisites = gate.slice(
  gate.lastIndexOf('JS_TOOLS="${RICEMATH_JS_TOOLS:'),
  gate.indexOf('step "Excel: functions.json'),
);
assert.ok(helpers.includes("require_tool()"));
assert.ok(prerequisites.includes('require_tool "$tool"'));

await test("Given all Excel tools, when prerequisites run, then no build starts", (): void => {
  const result: SpawnSyncReturns<string> = spawnSync("bash", [], {
    input: `set -euo pipefail
${helpers}
command() { return 0; }
${prerequisites}
printf 'PREREQUISITES OK\\n'`,
    encoding: "utf8",
    timeout: 5000,
  });
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, "PREREQUISITES OK\n");
  assert.equal(result.stderr, "");
});

for (const tool of ["eslint", "prettier", "tsc"]) {
  await test(`Given missing ${tool}, when Excel prerequisites run, then the gate fails`, (): void => {
    const result: SpawnSyncReturns<string> = spawnSync("bash", [], {
      input: `set -euo pipefail
${helpers}
command() {
  case "$*" in
    "-v ${tool}") return 1 ;;
    *) return 0 ;;
  esac
}
${prerequisites}`,
      encoding: "utf8",
      timeout: 5000,
    });
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, new RegExp(`MISSING TOOL: ${tool}`));
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
  });
}

await test("Given invalid lint exceptions, when checked, then the file and line are reported", (): void => {
  const checker = gate.split("<<'EXCEL_PY'\n")[1]?.split("\nEXCEL_PY")[0];
  assert.ok(checker);
  for (const suffix of ["", "-next-line", "-next-line no-console"]) {
    const directive = "// eslint-" + "disable" + suffix;
    const result: SpawnSyncReturns<string> = spawnSync(
      "python3",
      [
        "-I",
        "-c",
        `
from pathlib import Path
from unittest.mock import patch
original = Path.read_text
def read(path, *args, **kwargs):
    if path == Path("excel/src/engine.ts"):
        return ${JSON.stringify(directive)}
    return original(path, *args, **kwargs)
with patch.object(Path, "read_text", read):
    exec(${JSON.stringify(checker)})
`,
      ],
      { encoding: "utf8", timeout: 5000 },
    );
    assert.equal(result.status, 1);
    assert.match(result.stderr, /excel\/src\/engine.ts:1: lint exception needs/);
  }
});
