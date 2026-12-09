# @ricemath/orthopoly

This package calculates classical orthogonal polynomials (Legendre, Chebyshev, Hermite, Laguerre, Gegenbauer and Jacobi) and Gauss quadrature rules. Every number comes from the packaged `orthopoly.wasm` file. The JavaScript code only passes values to the module and back.

## Install

```sh
npm install @ricemath/orthopoly
```

Use Node 22 or later. The package is an ES module only.

## Example (Node)

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(`P_3(0.5) = ${o.f64.legendreP(3, 0.5).toPrecision(15)}`);
// P_3(0.5) = -0.437500000000000
const rule = o.f64.gaussLegendre(3);
console.log(rule.nodes[2].toPrecision(15), rule.weights[0].toPrecision(15));
// 0.774596669241483 0.555555555555555
try {
  o.f64.gegenbauerC(3, 0, 0.5);
} catch (error) {
  console.log(`status = ${error.status}, code = ${error.code}, input = ${error.input}`);
  // status = 1, code = invalid_input, input = lambda
}
```

## Example (browser)

Call `load()` with no argument. The function finds `orthopoly.wasm` at the URL next to `orthopoly.js` and fetches it. In Node, it reads the file from the same folder.

A bundler can move the file. Then pass the bytes or a compiled module to `load`:

```js
import { load } from "@ricemath/orthopoly";

const bytes = await (await fetch("/assets/orthopoly.wasm")).arrayBuffer();
const o = await load(bytes);
// Or pass a WebAssembly.Module:
// const o = await load(await WebAssembly.compileStreaming(fetch("/assets/orthopoly.wasm")));
```

## Functions

`load()` returns `{ version, maxOrder, exports, f64, f32 }`. The objects `f64` and `f32` have the same members. The `.d.ts` file declares all of them.

| Function or group | What it does |
|---|---|
| `legendreP`, `chebyshevT`, `chebyshevU`, `hermiteH`, `hermiteHe`, `laguerreL` | Value of one polynomial of order `n` at `x`. |
| `genLaguerreL`, `gegenbauerC`, `jacobiP` | Value of a polynomial with parameters (`alpha`, `lambda`, `beta`). |
| `...WithDerivative` | The pair `[value, derivative]` for each polynomial above. |
| `...All` | An array of the values for orders 0 to `count - 1`. |
| `familyCheck`, `familySupport`, `familyIsSymmetric` | Check the parameters of a family; give its support and symmetry. |
| `recurrenceCoefficients`, `recurrenceTable` | Recurrence coefficients `alpha` and `beta` of a family. |
| `chebyshevSeries`, `legendreSeries` | Value of a series from its coefficients. |
| `gaussLegendre`, `gaussChebyshevT`, `gaussChebyshevU`, `gaussLobattoLegendre`, `gaussRadauLegendre`, `gaussHermite`, `gaussHermiteE`, `gaussLaguerre`, `gaussGenLaguerre`, `gaussGegenbauer`, `gaussJacobi` | Gauss rule `{ nodes, weights }` of `n` points. |
| `gaussFromRecurrence`, `stieltjes`, `lanczos` | Rule or recurrence table from given coefficients, or from given nodes and weights. |

The package also exports `STATUS`, `OrthopolyError` and `WASM_FILE`.

## Errors

A failed call throws `OrthopolyError`. The error has these fields: `status` (number), `code` (lowercase status name), `input`, `reason`, `value` and `limit`.

| Status | Value |
|---|---|
| OK | 0 |
| INVALID_INPUT | 1 |
| ORDER_TOO_LARGE | 2 |
| LENGTH_MISMATCH | 3 |
| EMPTY_SLICE | 4 |
| NO_CONVERGENCE | 5 |
| NULL_POINTER | 6 |
| PANIC | 7 |
| UNKNOWN_ERROR | 8 |
| UNKNOWN_FAMILY | 9 |
| UNKNOWN_ROUTINE | 100 |

`STATUS` maps these names to the numbers. A failed memory allocation throws `RangeError`. A Rust panic is a `WebAssembly.RuntimeError`.

## Numbers and accuracy

All scalar arguments and results are JavaScript numbers. Orders, indices and counts must be nonnegative integers. The `f64` interface returns `Float64Array` values. The `f32` interface rounds inputs to `f32` and returns `Float32Array` values.

Evaluation accepts a finite `x`. Measured accuracy is in the validation report of the repository. Measured coverage is not a promise for each accepted input. Results are bit for bit equal to the Rust core on the replayed fixture inputs.

Use one module instance for one thread.

## Documentation

The full interface is in https://github.com/ricemath/ricemath-orthopoly/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
