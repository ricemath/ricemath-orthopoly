# Excel add-in (Office.js custom functions)

The add-in in `excel/` makes the double-precision routines of the crate available
as Excel custom functions. It is a thin layer over the WebAssembly module and
JavaScript wrapper of [docs/wasm.md](wasm.md), with no algorithm of its own.

## Status

Nothing is published: there is no AppSource listing and no npm package. The owner
sideloads the add-in for local use (see [Build and sideload](#build-and-sideload)).
A native XLL chain follows in a later row.

## Functions

Every function is in the namespace `ORTHOPOLY`, so a cell calls it as
`=ORTHOPOLY.<ID>(...)`. All arguments and results are double precision (f64);
the add-in has no f32 functions. All quantities are dimensionless. `MAX_ORDER`
is the degree limit of the crate. A range argument gives its size to the call:
its cell count, counted row by row, is the number of degrees, points or
coefficients; its cell values are not read unless the text says so. A range
result spills into the cells below and to the right of the formula.

The table lists every id of `excel/generated/functions.json`, in the same order.
The last column is the Rust function in `src/` (module and name) that gives the bits.

| Excel name | Arguments (units and ranges) | Result | Rust function |
|---|---|---|---|
| `ORTHOPOLY.CHEBYSHEV_T` | `n`: Dimensionless integer degree, 0..MAX_ORDER.<br>`x`: Finite dimensionless coordinate; outside [-1, 1] overflow is possible. | number | `chebyshev::chebyshev_t` |
| `ORTHOPOLY.CHEBYSHEV_T_WITH_DERIVATIVE` | `n`: Dimensionless integer degree, 0..MAX_ORDER.<br>`x`: Finite dimensionless coordinate; outside [-1, 1] overflow is possible. | range (spills) | `chebyshev::chebyshev_t_with_derivative` |
| `ORTHOPOLY.CHEBYSHEV_T_ALL` | `x`: Finite dimensionless coordinate; outside [-1, 1] overflow is possible.<br>`out` (range): Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row. | range (spills) | `chebyshev::chebyshev_t_all` |
| `ORTHOPOLY.CHEBYSHEV_U` | `n`: Dimensionless integer degree, 0..MAX_ORDER.<br>`x`: Finite dimensionless coordinate; outside [-1, 1] overflow is possible. | number | `chebyshev::chebyshev_u` |
| `ORTHOPOLY.CHEBYSHEV_U_WITH_DERIVATIVE` | `n`: Dimensionless integer degree, 0..MAX_ORDER.<br>`x`: Finite dimensionless coordinate; outside [-1, 1] overflow is possible. | range (spills) | `chebyshev::chebyshev_u_with_derivative` |
| `ORTHOPOLY.CHEBYSHEV_U_ALL` | `x`: Finite dimensionless coordinate; outside [-1, 1] overflow is possible.<br>`out` (range): Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row. | range (spills) | `chebyshev::chebyshev_u_all` |
| `ORTHOPOLY.GAUSS_CHEBYSHEV_T` | `nodes` (range): Dimensionless range for the nodes; its cell count is the rule size.<br>`weights` (range): Dimensionless range for the weights; same cell count as nodes. | range (spills) | `gauss_chebyshev::gauss_chebyshev_t` |
| `ORTHOPOLY.GAUSS_CHEBYSHEV_U` | `nodes` (range): Dimensionless range for the nodes; its cell count is the rule size.<br>`weights` (range): Dimensionless range for the weights; same cell count as nodes. | range (spills) | `gauss_chebyshev::gauss_chebyshev_u` |
| `ORTHOPOLY.STIELTJES` | `nodes` (range): Dimensionless range of the support points of the measure.<br>`weights` (range): Dimensionless range of the point weights; same cell count as nodes.<br>`alpha` (range): Dimensionless range for the alpha coefficients; its cell count is the output size.<br>`beta` (range): Dimensionless range for the beta coefficients; same cell count as alpha.<br>`work` (range): Unused scratch range, kept for the Rust argument list. | range (spills) | `discrete::stieltjes` |
| `ORTHOPOLY.LANCZOS` | `nodes` (range): Dimensionless range of the support points of the measure.<br>`weights` (range): Dimensionless range of the point weights; same cell count as nodes.<br>`alpha` (range): Dimensionless range for the alpha coefficients; its cell count is the output size.<br>`beta` (range): Dimensionless range for the beta coefficients; same cell count as alpha.<br>`work` (range): Unused scratch range, kept for the Rust argument list. | range (spills) | `discrete::lanczos` |
| `ORTHOPOLY.GEGENBAUER_C` | `n`: Dimensionless integer degree, 0..MAX_ORDER.<br>`lambda`: Finite dimensionless parameter, greater than -1/2 and not zero.<br>`x`: Finite dimensionless coordinate; outside [-1, 1] overflow is possible. | number | `gegenbauer::gegenbauer_c` |
| `ORTHOPOLY.GEGENBAUER_C_WITH_DERIVATIVE` | `n`: Dimensionless integer degree, 0..MAX_ORDER.<br>`lambda`: Finite dimensionless parameter, greater than -1/2 and not zero.<br>`x`: Finite dimensionless coordinate; outside [-1, 1] overflow is possible. | range (spills) | `gegenbauer::gegenbauer_c_with_derivative` |
| `ORTHOPOLY.GEGENBAUER_C_ALL` | `lambda`: Finite dimensionless parameter, greater than -1/2 and not zero.<br>`x`: Finite dimensionless coordinate; outside [-1, 1] overflow is possible.<br>`out` (range): Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row. | range (spills) | `gegenbauer::gegenbauer_c_all` |
| `ORTHOPOLY.GAUSS_FROM_RECURRENCE` | `alpha` (range): Dimensionless range of the alpha coefficients; its cell count is the rule size.<br>`beta` (range): Dimensionless range of the beta coefficients; same cell count as alpha.<br>`nodes` (range): Unused output range, kept for the Rust argument list.<br>`weights` (range): Unused output range, kept for the Rust argument list.<br>`work` (range): Unused scratch range, kept for the Rust argument list. | range (spills) | `golub_welsch::gauss_from_recurrence` |
| `ORTHOPOLY.HERMITE_H` | `n`: Dimensionless integer degree, 0..MAX_ORDER.<br>`x`: Finite dimensionless coordinate; overflow gives a signed infinity. | number | `hermite::hermite_h` |
| `ORTHOPOLY.HERMITE_H_WITH_DERIVATIVE` | `n`: Dimensionless integer degree, 0..MAX_ORDER.<br>`x`: Finite dimensionless coordinate; overflow gives a signed infinity. | range (spills) | `hermite::hermite_h_with_derivative` |
| `ORTHOPOLY.HERMITE_H_ALL` | `x`: Finite dimensionless coordinate; overflow gives a signed infinity.<br>`out` (range): Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row. | range (spills) | `hermite::hermite_h_all` |
| `ORTHOPOLY.HERMITE_HE` | `n`: Dimensionless integer degree, 0..MAX_ORDER.<br>`x`: Finite dimensionless coordinate; overflow gives a signed infinity. | number | `hermite::hermite_he` |
| `ORTHOPOLY.HERMITE_HE_WITH_DERIVATIVE` | `n`: Dimensionless integer degree, 0..MAX_ORDER.<br>`x`: Finite dimensionless coordinate; overflow gives a signed infinity. | range (spills) | `hermite::hermite_he_with_derivative` |
| `ORTHOPOLY.HERMITE_HE_ALL` | `x`: Finite dimensionless coordinate; overflow gives a signed infinity.<br>`out` (range): Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row. | range (spills) | `hermite::hermite_he_all` |
| `ORTHOPOLY.JACOBI_P` | `n`: Dimensionless integer degree, 0..MAX_ORDER.<br>`alpha`: Finite dimensionless parameter, greater than -1.<br>`beta`: Finite dimensionless parameter, greater than -1.<br>`x`: Finite dimensionless coordinate; outside [-1, 1] overflow is possible. | number | `jacobi::jacobi_p` |
| `ORTHOPOLY.JACOBI_P_WITH_DERIVATIVE` | `n`: Dimensionless integer degree, 0..MAX_ORDER.<br>`alpha`: Finite dimensionless parameter, greater than -1.<br>`beta`: Finite dimensionless parameter, greater than -1.<br>`x`: Finite dimensionless coordinate; outside [-1, 1] overflow is possible. | range (spills) | `jacobi::jacobi_p_with_derivative` |
| `ORTHOPOLY.JACOBI_P_ALL` | `alpha`: Finite dimensionless parameter, greater than -1.<br>`beta`: Finite dimensionless parameter, greater than -1.<br>`x`: Finite dimensionless coordinate; outside [-1, 1] overflow is possible.<br>`out` (range): Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row. | range (spills) | `jacobi::jacobi_p_all` |
| `ORTHOPOLY.LAGUERRE_L` | `n`: Dimensionless integer degree, 0..MAX_ORDER.<br>`x`: Finite dimensionless coordinate; negative x is accepted. | number | `laguerre::laguerre_l` |
| `ORTHOPOLY.LAGUERRE_L_WITH_DERIVATIVE` | `n`: Dimensionless integer degree, 0..MAX_ORDER.<br>`x`: Finite dimensionless coordinate; negative x is accepted. | range (spills) | `laguerre::laguerre_l_with_derivative` |
| `ORTHOPOLY.LAGUERRE_L_ALL` | `x`: Finite dimensionless coordinate; negative x is accepted.<br>`out` (range): Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row. | range (spills) | `laguerre::laguerre_l_all` |
| `ORTHOPOLY.GEN_LAGUERRE_L` | `n`: Dimensionless integer degree, 0..MAX_ORDER.<br>`alpha`: Finite dimensionless parameter, greater than -1.<br>`x`: Finite dimensionless coordinate; negative x is accepted. | number | `laguerre::gen_laguerre_l` |
| `ORTHOPOLY.GEN_LAGUERRE_L_WITH_DERIVATIVE` | `n`: Dimensionless integer degree, 0..MAX_ORDER.<br>`alpha`: Finite dimensionless parameter, greater than -1.<br>`x`: Finite dimensionless coordinate; negative x is accepted. | range (spills) | `laguerre::gen_laguerre_l_with_derivative` |
| `ORTHOPOLY.GEN_LAGUERRE_L_ALL` | `alpha`: Finite dimensionless parameter, greater than -1.<br>`x`: Finite dimensionless coordinate; negative x is accepted.<br>`out` (range): Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row. | range (spills) | `laguerre::gen_laguerre_l_all` |
| `ORTHOPOLY.LEGENDRE_P` | `n`: Dimensionless integer degree, 0..MAX_ORDER.<br>`x`: Finite dimensionless coordinate; outside [-1, 1] overflow is possible. | number | `legendre::legendre_p` |
| `ORTHOPOLY.LEGENDRE_P_WITH_DERIVATIVE` | `n`: Dimensionless integer degree, 0..MAX_ORDER.<br>`x`: Finite dimensionless coordinate; outside [-1, 1] overflow is possible. | range (spills) | `legendre::legendre_p_with_derivative` |
| `ORTHOPOLY.LEGENDRE_P_ALL` | `x`: Finite dimensionless coordinate; outside [-1, 1] overflow is possible.<br>`out` (range): Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row. | range (spills) | `legendre::legendre_p_all` |
| `ORTHOPOLY.GAUSS_LEGENDRE` | `nodes` (range): Dimensionless range for the nodes; its cell count is the rule size.<br>`weights` (range): Dimensionless range for the weights; same cell count as nodes. | range (spills) | `gauss_legendre::gauss_legendre` |
| `ORTHOPOLY.GAUSS_LOBATTO_LEGENDRE` | `nodes` (range): Dimensionless range for the nodes; its cell count is the rule size.<br>`weights` (range): Dimensionless range for the weights; same cell count as nodes. | range (spills) | `gauss_lobatto::gauss_lobatto_legendre` |
| `ORTHOPOLY.GAUSS_RADAU_LEGENDRE` | `nodes` (range): Dimensionless range for the nodes; its cell count is the rule size.<br>`weights` (range): Dimensionless range for the weights; same cell count as nodes. | range (spills) | `gauss_lobatto::gauss_radau_legendre` |
| `ORTHOPOLY.RECURRENCE_COEFFICIENTS` | `code`: Family number: 0 Legendre, 1 Chebyshev T, 2 Chebyshev U, 3 Hermite H, 4 Hermite He, 5 Laguerre, 6 Gegenbauer, 7 Jacobi.<br>`k`: Dimensionless integer index, 0..MAX_ORDER.<br>`a`: Optional dimensionless first parameter: alpha (5, 7) or lambda (6).<br>`b`: Optional dimensionless beta of Jacobi. | range (spills) | `recurrence::recurrence_coefficients` |
| `ORTHOPOLY.RECURRENCE_TABLE` | `code`: Family number: 0 Legendre, 1 Chebyshev T, 2 Chebyshev U, 3 Hermite H, 4 Hermite He, 5 Laguerre, 6 Gegenbauer, 7 Jacobi.<br>`alpha` (range): Dimensionless range for the alpha coefficients; its cell count is the table size.<br>`beta` (range): Dimensionless range for the beta coefficients; same cell count as alpha.<br>`a`: Optional dimensionless first parameter: alpha (5, 7) or lambda (6).<br>`b`: Optional dimensionless beta of Jacobi. | range (spills) | `recurrence::recurrence_table` |
| `ORTHOPOLY.GAUSS_HERMITE` | `nodes` (range): Dimensionless range for the nodes; its cell count is the rule size.<br>`weights` (range): Dimensionless range for the weights; same cell count as nodes.<br>`work` (range): Dimensionless scratch range; same cell count as nodes. | range (spills) | `gauss_classical::gauss_hermite` |
| `ORTHOPOLY.GAUSS_HERMITE_E` | `nodes` (range): Dimensionless range for the nodes; its cell count is the rule size.<br>`weights` (range): Dimensionless range for the weights; same cell count as nodes.<br>`work` (range): Dimensionless scratch range; same cell count as nodes. | range (spills) | `gauss_classical::gauss_hermite_e` |
| `ORTHOPOLY.GAUSS_LAGUERRE` | `nodes` (range): Dimensionless range for the nodes; its cell count is the rule size.<br>`weights` (range): Dimensionless range for the weights; same cell count as nodes.<br>`work` (range): Dimensionless scratch range; same cell count as nodes. | range (spills) | `gauss_classical::gauss_laguerre` |
| `ORTHOPOLY.GAUSS_GEN_LAGUERRE` | `alpha`: Finite dimensionless parameter, greater than -1.<br>`nodes` (range): Dimensionless range for the nodes; its cell count is the rule size.<br>`weights` (range): Dimensionless range for the weights; same cell count as nodes.<br>`work` (range): Dimensionless scratch range; same cell count as nodes. | range (spills) | `gauss_classical::gauss_gen_laguerre` |
| `ORTHOPOLY.GAUSS_GEGENBAUER` | `lambda`: Finite dimensionless parameter, greater than -1/2 and not zero.<br>`nodes` (range): Dimensionless range for the nodes; its cell count is the rule size.<br>`weights` (range): Dimensionless range for the weights; same cell count as nodes.<br>`work` (range): Dimensionless scratch range; same cell count as nodes. | range (spills) | `gauss_classical::gauss_gegenbauer` |
| `ORTHOPOLY.GAUSS_JACOBI` | `alpha`: Finite dimensionless parameter, greater than -1.<br>`beta`: Finite dimensionless parameter, greater than -1.<br>`nodes` (range): Dimensionless range for the nodes; its cell count is the rule size.<br>`weights` (range): Dimensionless range for the weights; same cell count as nodes.<br>`work` (range): Dimensionless scratch range; same cell count as nodes. | range (spills) | `gauss_classical::gauss_jacobi` |
| `ORTHOPOLY.CHEBYSHEV_SERIES` | `coeffs` (range): Dimensionless range of coefficients, counted row by row, at least one cell.<br>`x`: Finite dimensionless coordinate. | number | `series::chebyshev_series` |
| `ORTHOPOLY.LEGENDRE_SERIES` | `coeffs` (range): Dimensionless range of coefficients, counted row by row, at least one cell.<br>`x`: Finite dimensionless coordinate. | number | `series::legendre_series` |

## Errors

The wrapper raises a structured error with an ABI status, an argument name and a
reason. The add-in maps it to an Excel error cell:

| Wrapper error | Excel cell |
|---|---|
| status `INVALID_INPUT` (argument out of its range, a degree that is not an integer in `0..MAX_ORDER`) or the code `no_value` | `#NUM!` |
| every other status (`LENGTH_MISMATCH` for two ranges of different size, `EMPTY_SLICE`, `UNKNOWN_FAMILY`, `ORDER_TOO_LARGE`, `NO_CONVERGENCE`, and the rest) | `#VALUE!` |

The hover message of the error cell is `<argument>: <reason>`, for example
`n: must be an integer in 0..MAX_ORDER` or `weights: ranges differ in size`.
An error that is not from the wrapper is not mapped: Excel shows its own error.

## How it works

- `excel/src/functions.html` is the shared runtime page (the manifest sets
  `SharedRuntime` and `CustomFunctionsRuntime`; runtime lifetime `long`). It loads
  `excel/src/register.ts`.
- `register.ts` waits for `Office.onReady()`, fetches
  `ricemath_orthopoly_wasm.wasm` next to the page, loads it with
  `wasm/js/orthopoly.js`, gives it to `setEngine`, installs an error factory that
  makes `CustomFunctions.Error` values, and calls `CustomFunctions.associate`
  once for each id.
- `excel/src/functions.ts` holds one exported function per id. Its JSDoc block
  (`@customfunction`, `@param`, `@returns`) is the source of
  `excel/generated/functions.json`; `node excel/tools/addin.mjs functions-json`
  writes the file and `--check` fails when it is not current.
- The Rust bits: each function calls the `f64` side of the wrapper, which calls
  the WebAssembly module, which calls the C ABI of `capi/`, which calls the Rust
  function named in the table. The Node tests check that the add-in returns the
  same bits as the wrapper and as the fixture results.

## Build and sideload

These are owner steps. The gate builds the add-in but does not serve or sideload it.

1. Build the WebAssembly module as in [docs/wasm.md](wasm.md) and copy it to
   `target/wasm/ricemath_orthopoly_wasm.wasm`.
2. Build the add-in:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The output holds the compiled scripts, `functions.html`, `functions.json`,
   `manifest.xml`, the wrapper and the module.
3. Serve `target/excel/dist` over HTTPS on `localhost:3000` with a certificate that
   the computer trusts.
4. In Excel: Insert > Add-ins > Upload My Add-in, and select
   `target/excel/dist/excel/manifest.xml`.

The `https://localhost:3000/` URLs in `excel/manifest.xml` are placeholders for the
sideload; replace them when the add-in is hosted. The online check
`office-addin-manifest validate` is an owner check; the gate runs only the offline
`node excel/tools/addin.mjs check-manifest`.

## Lint and tests

The gate (`tools/gate.sh`) runs these Excel steps:

- `node excel/tools/addin.mjs functions-json --check`
- `tsc -p excel/tsconfig.json --noEmit`, and `tsc --strict --noEmit` over `excel/tests/*.test.ts`
- `eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests`
  (typescript-eslint strict) and `prettier --config excel/package.json --check excel`
- `node excel/tools/addin.mjs check-manifest`
- `node --experimental-strip-types --test excel/tests/*.test.ts`, with
  `RICEMATH_ORTHOPOLY_WASM` naming the module and `RICEMATH_ORTHOPOLY_RESULTS` the
  fixture results; no Excel is needed
- `node excel/tools/addin.mjs build target/excel/dist`

The tools are not in the repository. Install them once on the host:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

A lint exception must be on one line, with a rule name and a reason after `--`:

```ts
// eslint-disable-next-line @typescript-eslint/no-non-null-assertion -- reason in words
```

The gate rejects every other `eslint-disable` form under `excel/`.

## Example

[`excel/examples/example.ts`](../excel/examples/example.ts) loads the module named
by its first argument, gives it to `setEngine` and prints a small sheet: formulas
of five modules with their values (12 significant digits, as the General format
shows them), one spilled Gauss rule, and two error cells with their hover
messages. Run it with the module copied by the gate:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_orthopoly_wasm.wasm
```

`excel/tests/docs.test.ts` keeps the block below equal to the output.

<!-- expected output of excel/examples/example.ts -->
```text
Cell  Formula                                  Result
A1    =ORTHOPOLY.LEGENDRE_P(3, 0.3)            -0.3825
A2    =ORTHOPOLY.CHEBYSHEV_T(7, 0.3)           -0.8461632
A3    =ORTHOPOLY.HERMITE_H(4, 1.5)             -15
A4    =ORTHOPOLY.JACOBI_P(2, 0.5, 1.5, 0.25)   -0.703125
A5    =ORTHOPOLY.GAUSS_LEGENDRE(C1:C3, D1:D3)  spills 3 rows:
                                               -0.774596669241  0.555555555556
                                               0  0.888888888889
                                               0.774596669241  0.555555555556
A6    =ORTHOPOLY.LEGENDRE_P(-1, 0.3)           #NUM!  (hover: n: must be an integer in 0..MAX_ORDER)
A7    =ORTHOPOLY.GAUSS_LEGENDRE(C1:C2, D1:D3)  #VALUE!  (hover: weights: ranges differ in size)
```

The source:

```ts
// Print a small sheet of ORTHOPOLY formulas and their cells, as an Excel user sees them.
// Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/orthopoly.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import type { ExcelErrorCode } from "../src/engine.ts";
import * as f from "../src/functions.ts";

/** An Excel error cell: the code in the cell and the hover message. */
class CellError extends Error {
  code: ExcelErrorCode;
  constructor(code: ExcelErrorCode, message: string) {
    super(message);
    this.code = code;
  }
}

const path = process.argv[2];
if (!path) throw new Error("usage: example.ts <ricemath_orthopoly_wasm.wasm>");
setEngine(await load(await readFile(path)));
setErrorFactory((code: ExcelErrorCode, message: string): Error => new CellError(code, message));

/** Show a number as the General format shows it, with 12 significant digits. */
const show = (value: number): string => String(Number(value.toPrecision(12)));
const range = (n: number): number[][] => Array.from({ length: n }, (): number[] => [0]);

const rows: [string, string, () => number | number[][]][] = [
  ["A1", "=ORTHOPOLY.LEGENDRE_P(3, 0.3)", () => f.legendre_p(3, 0.3)],
  ["A2", "=ORTHOPOLY.CHEBYSHEV_T(7, 0.3)", () => f.chebyshev_t(7, 0.3)],
  ["A3", "=ORTHOPOLY.HERMITE_H(4, 1.5)", () => f.hermite_h(4, 1.5)],
  ["A4", "=ORTHOPOLY.JACOBI_P(2, 0.5, 1.5, 0.25)", () => f.jacobi_p(2, 0.5, 1.5, 0.25)],
  ["A5", "=ORTHOPOLY.GAUSS_LEGENDRE(C1:C3, D1:D3)", () => f.gauss_legendre(range(3), range(3))],
  ["A6", "=ORTHOPOLY.LEGENDRE_P(-1, 0.3)", () => f.legendre_p(-1, 0.3)],
  ["A7", "=ORTHOPOLY.GAUSS_LEGENDRE(C1:C2, D1:D3)", () => f.gauss_legendre(range(2), range(3))],
];

console.log("Cell  Formula                                  Result");
for (const [cell, formula, run] of rows) {
  const head = `${cell.padEnd(6)}${formula.padEnd(41)}`;
  try {
    const value = run();
    if (typeof value === "number") {
      console.log(`${head}${show(value)}`);
    } else {
      console.log(`${head}spills ${String(value.length)} rows:`);
      for (const row of value) console.log(`${" ".repeat(47)}${row.map(show).join("  ")}`);
    }
  } catch (error) {
    if (!(error instanceof CellError)) throw error;
    console.log(`${head}${error.code}  (hover: ${error.message})`);
  }
}
```
