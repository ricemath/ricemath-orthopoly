# @ricemath/orthopoly

Classical orthogonal polynomials (Legendre, Chebyshev, Gegenbauer, Laguerre, Hermite, Jacobi) and Gauss
quadrature in JavaScript. The package is a thin wrapper over the WebAssembly build of the Rust crate
`ricemath-orthopoly`; all computation happens in the shipped `orthopoly.wasm` module. Node 22 or later.

## Install

```sh
npm install @ricemath/orthopoly
```

## Example (Node)

```js
import { load } from "@ricemath/orthopoly";

// With no argument, load() reads the orthopoly.wasm file shipped in the package.
const o = await load();
console.log(o.version, o.maxOrder);
console.log(o.f64.legendreP(3, 0.5)); // P_3(0.5) = -0.4375
```

`load(bytes)` also accepts module bytes or a compiled `WebAssembly.Module`. In a browser, `load()` fetches
`orthopoly.wasm` from the URL next to `orthopoly.js`.

The full interface, the error model and the precision rules are in
[docs/wasm.md](https://github.com/ricemath/ricemath-orthopoly-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
