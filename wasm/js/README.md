# @ricemath/orthopoly, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orthopoly/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orthopoly/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-orthopoly/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orthopoly/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orthopoly/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orthopoly/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orthopoly/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orthopoly/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orthopoly/blob/main/cobol/README.md)

This library gives you the values of special families of curves, and short lists of points and factors that find the area under a curve. The library works on small devices, makes no memory requests and gives the same result on every platform.

This package runs the library in WebAssembly. Every number comes from the packaged `orthopoly.wasm` file. The JavaScript code only passes values to the module and back. The package has type declarations for TypeScript.

## Install

```sh
npm install @ricemath/orthopoly
```

- Version: the package is on npm as `@ricemath/orthopoly`.
- Node: use Node 22 or later.
- Browsers: any browser that runs WebAssembly and ES modules.
- Format: the package is an ES module only. It has no CommonJS form.
- Import line: `import { load } from "@ricemath/orthopoly";`

## Quick start

**Node.** This program gets a value and a Gauss rule:

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.legendreP(3, 0.5));
const rule = o.f64.gaussLegendre(3);
console.log(rule.nodes);
console.log(rule.weights);
```

```text
-0.4375
Float64Array(3) [ -0.7745966692414834, 0, 0.7745966692414834 ]
Float64Array(3) [
  0.5555555555555555,
  0.8888888888888888,
  0.5555555555555555
]
```

**Node, an error.** A call with a wrong input throws `OrthopolyError`:

```js
import { load, OrthopolyError } from "@ricemath/orthopoly";

const o = await load();
try {
  o.f64.gegenbauerC(3, 0, 0.5);
} catch (error) {
  if (!(error instanceof OrthopolyError)) throw error;
  console.log(`status = ${error.status}, code = ${error.code}, input = ${error.input}`);
}
```

```text
status = 1, code = invalid_input, input = lambda
```

**Browser.** Call `load()` with no argument. The function finds `orthopoly.wasm` at the URL next to `orthopoly.js` and fetches it. In Node, it reads the file from the same folder. A bundler can move the file. Then pass the bytes or a compiled module to `load`:

```js
import { load } from "@ricemath/orthopoly";

const bytes = await (await fetch("/assets/orthopoly.wasm")).arrayBuffer();
const o = await load(bytes);
// Or pass a WebAssembly.Module:
// const o = await load(await WebAssembly.compileStreaming(fetch("/assets/orthopoly.wasm")));
```

**TypeScript.** The types come with the package: `load` returns `Promise<Orthopoly>`. The call `o.f64.legendreP(3, 0.5)` has the type `number`.

`load()` returns `{ version, maxOrder, exports, f64, f32 }`. `version` is the version string of the module. `maxOrder` is the largest order (1,048,576). `exports` is the raw WebAssembly exports. The objects `f64` and `f32` have the same functions. The package also exports `STATUS`, `OrthopolyError` and `WASM_FILE`.

## Functions

Each function is a member of `o.f64` and of `o.f32`. The table is the index. Each name links to its section.

| Function | What it does |
|---|---|
| [`legendreP`](#legendrep) | Tells you the value of the Legendre polynomial of order `n` at the point `x`. |
| [`legendrePWithDerivative`](#legendrepwithderivative) | Tells you the value of the Legendre polynomial and its slope at the point `x`. |
| [`legendrePAll`](#legendrepall) | Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. |
| [`chebyshevT`](#chebyshevt) | Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. |
| [`chebyshevTWithDerivative`](#chebyshevtwithderivative) | Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. |
| [`chebyshevTAll`](#chebyshevtall) | Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. |
| [`chebyshevU`](#chebyshevu) | Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. |
| [`chebyshevUWithDerivative`](#chebyshevuwithderivative) | Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. |
| [`chebyshevUAll`](#chebyshevuall) | Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. |
| [`hermiteH`](#hermiteh) | Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. |
| [`hermiteHWithDerivative`](#hermitehwithderivative) | Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. |
| [`hermiteHAll`](#hermitehall) | Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. |
| [`hermiteHe`](#hermitehe) | Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. |
| [`hermiteHeWithDerivative`](#hermitehewithderivative) | Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. |
| [`hermiteHeAll`](#hermiteheall) | Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. |
| [`laguerreL`](#laguerrel) | Tells you the value of the Laguerre polynomial of order `n` at the point `x`. |
| [`laguerreLWithDerivative`](#laguerrelwithderivative) | Tells you the value of the Laguerre polynomial and its slope at the point `x`. |
| [`laguerreLAll`](#laguerrelall) | Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. |
| [`genLaguerreL`](#genlaguerrel) | Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. |
| [`genLaguerreLWithDerivative`](#genlaguerrelwithderivative) | Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. |
| [`genLaguerreLAll`](#genlaguerrelall) | Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. |
| [`gegenbauerC`](#gegenbauerc) | Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. |
| [`gegenbauerCWithDerivative`](#gegenbauercwithderivative) | Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. |
| [`gegenbauerCAll`](#gegenbauercall) | Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. |
| [`jacobiP`](#jacobip) | Tells you the value of the Jacobi polynomial of order `n` at the point `x`. |
| [`jacobiPWithDerivative`](#jacobipwithderivative) | Tells you the value of the Jacobi polynomial and its slope at the point `x`. |
| [`jacobiPAll`](#jacobipall) | Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. |
| [`recurrenceCoefficients`](#recurrencecoefficients) | Tells you the two numbers that link order `k` of a family to the next order, in the monic form. |
| [`recurrenceTable`](#recurrencetable) | Fills two lists with the recurrence coefficients of a family for many steps at once. |
| [`gaussLegendre`](#gausslegendre) | Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. |
| [`gaussChebyshevT`](#gausschebyshevt) | Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. |
| [`gaussChebyshevU`](#gausschebyshevu) | Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. |
| [`gaussLobattoLegendre`](#gausslobattolegendre) | Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. |
| [`gaussRadauLegendre`](#gaussradaulegendre) | Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. |
| [`gaussHermite`](#gausshermite) | Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). |
| [`gaussHermiteE`](#gausshermitee) | Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). |
| [`gaussLaguerre`](#gausslaguerre) | Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. |
| [`gaussGenLaguerre`](#gaussgenlaguerre) | Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. |
| [`gaussGegenbauer`](#gaussgegenbauer) | Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. |
| [`gaussJacobi`](#gaussjacobi) | Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. |
| [`gaussFromRecurrence`](#gaussfromrecurrence) | Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. |
| [`chebyshevSeries`](#chebyshevseries) | Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. |
| [`legendreSeries`](#legendreseries) | Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. |
| [`stieltjes`](#stieltjes) | Finds the recurrence coefficients of a list of weighted points. |
| [`lanczos`](#lanczos) | Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. |
| [`familyCheck`](#familycheck) | Tells you if the shape parameters of a family are allowed. |
| [`familySupport`](#familysupport) | Tells you the range where the weight of the family lives. |
| [`familyIsSymmetric`](#familyissymmetric) | Tells you if the polynomials of the family are mirror images about zero. |
| [`assocLegendreP`](#assoclegendrep) | Tells you the value of the associated Legendre function of degree `l` and order `m` at `x`, in the classical plain scale. |
| [`assocLegendrePWithDtheta`](#assoclegendrepwithdtheta) | Tells you the value of the associated Legendre function (the classical plain scale) and its slope in the angle `theta`. |
| [`assocLegendrePAll`](#assoclegendrepall) | Gives you the values of the associated Legendre function (the classical plain scale) for every degree up to `lmax` and every order up to the degree. |
| [`assocLegendrePOrthonormal`](#assoclegendreporthonormal) | Tells you the value of the associated Legendre function of degree `l` and order `m` at `x`, in the orthonormal scale, `sqrt((2l+1)/(4 pi) (l-m)!/(l+m)!)` times the plain function. |
| [`assocLegendrePOrthonormalWithDtheta`](#assoclegendreporthonormalwithdtheta) | Tells you the value of the associated Legendre function (the orthonormal scale, `sqrt((2l+1)/(4 pi) (l-m)!/(l+m)!)` times the plain function) and its slope in the angle `theta`. |
| [`assocLegendrePOrthonormalAll`](#assoclegendreporthonormalall) | Gives you the values of the associated Legendre function (the orthonormal scale, `sqrt((2l+1)/(4 pi) (l-m)!/(l+m)!)` times the plain function) for every degree up to `lmax` and every order up to the degree. |
| [`assocLegendrePSchmidt`](#assoclegendrepschmidt) | Tells you the value of the associated Legendre function of degree `l` and order `m` at `x`, in the Schmidt scale, `sqrt((2 - delta_m0)(l-m)!/(l+m)!)` times the plain function. |
| [`assocLegendrePSchmidtWithDtheta`](#assoclegendrepschmidtwithdtheta) | Tells you the value of the associated Legendre function (the Schmidt scale, `sqrt((2 - delta_m0)(l-m)!/(l+m)!)` times the plain function) and its slope in the angle `theta`. |
| [`assocLegendrePSchmidtAll`](#assoclegendrepschmidtall) | Gives you the values of the associated Legendre function (the Schmidt scale, `sqrt((2 - delta_m0)(l-m)!/(l+m)!)` times the plain function) for every degree up to `lmax` and every order up to the degree. |
| [`complexSphericalHarmonic`](#complexsphericalharmonic) | Tells you the complex spherical harmonic of degree `l` and order `m` at the colatitude `theta` and the azimuth `phi`. |
| [`realSphericalHarmonic`](#realsphericalharmonic) | Tells you the real spherical harmonic of degree `l` and order `m` at the colatitude `theta` and the azimuth `phi`. |
| [`zernikeRadial`](#zernikeradial) | Tells you the radial part of a Zernike term at the radius `rho`. |
| [`zernikeRadialWithDerivative`](#zernikeradialwithderivative) | Tells you the radial part of a Zernike term and its slope in `rho`. |
| [`zernike`](#zernike) | Tells you the value of a Zernike polynomial at the polar point `rho`, `theta`. |
| [`zernikeWithGradient`](#zernikewithgradient) | Tells you the value of a Zernike polynomial at the point `x`, `y` and its slope in `x` and `y`. |
| [`zernikeWavefront`](#zernikewavefront) | Tells you the sum of Zernike terms, each times its coefficient, at the polar point `rho`, `theta`. |
| [`zernikeWavefrontWithGradient`](#zernikewavefrontwithgradient) | Tells you the wavefront at the point `x`, `y` and its slope in `x` and `y`. |
| [`zernikeFit`](#zernikefit) | Finds the Zernike coefficients that fit measured wavefront values at points on the disc, by least squares. |
| [`zernikeFitWorkLen`](#zernikefitworklen) | Tells you how much working memory the fit needs for a number of coefficients. |
| [`zernikeRms`](#zernikerms) | Tells you the root-mean-square size of a wavefront from its coefficients, with the piston term (the flat offset) left out. |
| [`zernikeRmsTotal`](#zernikermstotal) | Tells you the root-mean-square size of a wavefront from its coefficients, with the piston term kept. |
| [`zernikeOsaToNm`](#zernikeosatonm) | Turns an OSA/ANSI term index into its orders `n` and `m`. |
| [`zernikeNollToNm`](#zernikenolltonm) | Turns a Noll term index (from 1) into its orders `n` and `m`. |
| [`zernikeNmToOsa`](#zernikenmtoosa) | Turns the orders `n` and `m` into the OSA/ANSI term index. |
| [`zernikeNmToNoll`](#zernikenmtonoll) | Turns the orders `n` and `m` into the Noll term index. |

### `legendreP`

- **In plain words:** Tells you the value of the Legendre polynomial of order `n` at the point `x`. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.

- **Call:** `o.f64.legendreP(n, x)`. The TypeScript signature is `legendreP(n: number, x: number): number`.
  For single precision, call `o.f32.legendreP(n, x)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the order of the polynomial | Whole number. It must be 0 or more and at most `maxOrder` (1,048,576). |
  | `x` | `number` | none | the point where you want the value | It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |

- **Result:** `number`: the value. It has no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is above `maxOrder` (1,048,576).
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.legendreP(3, 0.5));
```

```text
-0.4375
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `legendrePWithDerivative`

- **In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `o.f64.legendrePWithDerivative(n, x)`. The TypeScript signature is `legendrePWithDerivative(n: number, x: number): [number, number]`.
  For single precision, call `o.f32.legendrePWithDerivative(n, x)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the order of the polynomial | Whole number. It must be 0 or more and at most `maxOrder` (1,048,576). |
  | `x` | `number` | none | the point where you want the value | It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |

- **Result:** `[number, number]`: the value and the slope. Both have no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is above `maxOrder` (1,048,576).
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.legendrePWithDerivative(3, 0.5));
```

```text
[ -0.4375, 0.3750000000000001 ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `legendrePAll`

- **In plain words:** Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `o.f64.legendrePAll(x, count)`. The TypeScript signature is `legendrePAll(x: number, count: number): A`.
  For single precision, call `o.f32.legendrePAll(x, count)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | the point where you want the values | It must be finite (not NaN and not infinite). |
  | `count` | `number` | none | the number of orders to return; entry `k` of the result is order `k` | Whole number from 1 to 1,048,577. |

- **Result:** `Float64Array` (`Float32Array` for `f32`) with `count` entries. Entry `k` is the value for order `k`. It has no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `count` is 0.
  - `count` is above 1,048,577 (the order is above `maxOrder`).
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.legendrePAll(0.5, 4));
```

```text
Float64Array(4) [ 1, 0.5, -0.125, -0.4375 ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshevT`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

- **Call:** `o.f64.chebyshevT(n, x)`. The TypeScript signature is `chebyshevT(n: number, x: number): number`.
  For single precision, call `o.f32.chebyshevT(n, x)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the order of the polynomial | Whole number. It must be 0 or more and at most `maxOrder` (1,048,576). |
  | `x` | `number` | none | the point where you want the value | It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |

- **Result:** `number`: the value. It has no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is above `maxOrder` (1,048,576).
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.chebyshevT(3, 0.5));
```

```text
-1
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshevTWithDerivative`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `o.f64.chebyshevTWithDerivative(n, x)`. The TypeScript signature is `chebyshevTWithDerivative(n: number, x: number): [number, number]`.
  For single precision, call `o.f32.chebyshevTWithDerivative(n, x)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the order of the polynomial | Whole number. It must be 0 or more and at most `maxOrder` (1,048,576). |
  | `x` | `number` | none | the point where you want the value | It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |

- **Result:** `[number, number]`: the value and the slope. Both have no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is above `maxOrder` (1,048,576).
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.chebyshevTWithDerivative(3, 0.5));
```

```text
[ -1, 0 ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshevTAll`

- **In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `o.f64.chebyshevTAll(x, count)`. The TypeScript signature is `chebyshevTAll(x: number, count: number): A`.
  For single precision, call `o.f32.chebyshevTAll(x, count)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | the point where you want the values | It must be finite (not NaN and not infinite). |
  | `count` | `number` | none | the number of orders to return; entry `k` of the result is order `k` | Whole number from 1 to 1,048,577. |

- **Result:** `Float64Array` (`Float32Array` for `f32`) with `count` entries. Entry `k` is the value for order `k`. It has no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `count` is 0.
  - `count` is above 1,048,577 (the order is above `maxOrder`).
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.chebyshevTAll(0.5, 4));
```

```text
Float64Array(4) [ 1, 0.5, -0.5, -1 ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshevU`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

- **Call:** `o.f64.chebyshevU(n, x)`. The TypeScript signature is `chebyshevU(n: number, x: number): number`.
  For single precision, call `o.f32.chebyshevU(n, x)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the order of the polynomial | Whole number. It must be 0 or more and at most `maxOrder` (1,048,576). |
  | `x` | `number` | none | the point where you want the value | It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |

- **Result:** `number`: the value. It has no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is above `maxOrder` (1,048,576).
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.chebyshevU(3, 0.5));
```

```text
-1
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshevUWithDerivative`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `o.f64.chebyshevUWithDerivative(n, x)`. The TypeScript signature is `chebyshevUWithDerivative(n: number, x: number): [number, number]`.
  For single precision, call `o.f32.chebyshevUWithDerivative(n, x)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the order of the polynomial | Whole number. It must be 0 or more and at most `maxOrder` (1,048,576). |
  | `x` | `number` | none | the point where you want the value | It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |

- **Result:** `[number, number]`: the value and the slope. Both have no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is above `maxOrder` (1,048,576).
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.chebyshevUWithDerivative(3, 0.5));
```

```text
[ -1, 2 ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshevUAll`

- **In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `o.f64.chebyshevUAll(x, count)`. The TypeScript signature is `chebyshevUAll(x: number, count: number): A`.
  For single precision, call `o.f32.chebyshevUAll(x, count)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | the point where you want the values | It must be finite (not NaN and not infinite). |
  | `count` | `number` | none | the number of orders to return; entry `k` of the result is order `k` | Whole number from 1 to 1,048,577. |

- **Result:** `Float64Array` (`Float32Array` for `f32`) with `count` entries. Entry `k` is the value for order `k`. It has no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `count` is 0.
  - `count` is above 1,048,577 (the order is above `maxOrder`).
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.chebyshevUAll(0.5, 4));
```

```text
Float64Array(4) [ 1, 1, 0, -1 ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermiteH`

- **In plain words:** Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

- **Call:** `o.f64.hermiteH(n, x)`. The TypeScript signature is `hermiteH(n: number, x: number): number`.
  For single precision, call `o.f32.hermiteH(n, x)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the order of the polynomial | Whole number. It must be 0 or more and at most `maxOrder` (1,048,576). |
  | `x` | `number` | none | the point where you want the value | It must be finite (not NaN and not infinite). Any finite number is allowed. |

- **Result:** `number`: the value. It has no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is above `maxOrder` (1,048,576).
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.hermiteH(3, 0.5));
```

```text
-5
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermiteHWithDerivative`

- **In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `o.f64.hermiteHWithDerivative(n, x)`. The TypeScript signature is `hermiteHWithDerivative(n: number, x: number): [number, number]`.
  For single precision, call `o.f32.hermiteHWithDerivative(n, x)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the order of the polynomial | Whole number. It must be 0 or more and at most `maxOrder` (1,048,576). |
  | `x` | `number` | none | the point where you want the value | It must be finite (not NaN and not infinite). Any finite number is allowed. |

- **Result:** `[number, number]`: the value and the slope. Both have no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is above `maxOrder` (1,048,576).
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.hermiteHWithDerivative(3, 0.5));
```

```text
[ -5, -6 ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermiteHAll`

- **In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `o.f64.hermiteHAll(x, count)`. The TypeScript signature is `hermiteHAll(x: number, count: number): A`.
  For single precision, call `o.f32.hermiteHAll(x, count)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | the point where you want the values | It must be finite (not NaN and not infinite). |
  | `count` | `number` | none | the number of orders to return; entry `k` of the result is order `k` | Whole number from 1 to 1,048,577. |

- **Result:** `Float64Array` (`Float32Array` for `f32`) with `count` entries. Entry `k` is the value for order `k`. It has no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `count` is 0.
  - `count` is above 1,048,577 (the order is above `maxOrder`).
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.hermiteHAll(0.5, 4));
```

```text
Float64Array(4) [ 1, 1, -1, -5 ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermiteHe`

- **In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems with the bell curve of statistics.

- **Call:** `o.f64.hermiteHe(n, x)`. The TypeScript signature is `hermiteHe(n: number, x: number): number`.
  For single precision, call `o.f32.hermiteHe(n, x)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the order of the polynomial | Whole number. It must be 0 or more and at most `maxOrder` (1,048,576). |
  | `x` | `number` | none | the point where you want the value | It must be finite (not NaN and not infinite). Any finite number is allowed. |

- **Result:** `number`: the value. It has no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is above `maxOrder` (1,048,576).
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.hermiteHe(3, 0.5));
```

```text
-1.375
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermiteHeWithDerivative`

- **In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `o.f64.hermiteHeWithDerivative(n, x)`. The TypeScript signature is `hermiteHeWithDerivative(n: number, x: number): [number, number]`.
  For single precision, call `o.f32.hermiteHeWithDerivative(n, x)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the order of the polynomial | Whole number. It must be 0 or more and at most `maxOrder` (1,048,576). |
  | `x` | `number` | none | the point where you want the value | It must be finite (not NaN and not infinite). Any finite number is allowed. |

- **Result:** `[number, number]`: the value and the slope. Both have no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is above `maxOrder` (1,048,576).
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.hermiteHeWithDerivative(3, 0.5));
```

```text
[ -1.375, -2.25 ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermiteHeAll`

- **In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `o.f64.hermiteHeAll(x, count)`. The TypeScript signature is `hermiteHeAll(x: number, count: number): A`.
  For single precision, call `o.f32.hermiteHeAll(x, count)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | the point where you want the values | It must be finite (not NaN and not infinite). |
  | `count` | `number` | none | the number of orders to return; entry `k` of the result is order `k` | Whole number from 1 to 1,048,577. |

- **Result:** `Float64Array` (`Float32Array` for `f32`) with `count` entries. Entry `k` is the value for order `k`. It has no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `count` is 0.
  - `count` is above 1,048,577 (the order is above `maxOrder`).
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.hermiteHeAll(0.5, 4));
```

```text
Float64Array(4) [ 1, 0.5, -0.75, -1.375 ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `laguerreL`

- **In plain words:** Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

- **Call:** `o.f64.laguerreL(n, x)`. The TypeScript signature is `laguerreL(n: number, x: number): number`.
  For single precision, call `o.f32.laguerreL(n, x)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the order of the polynomial | Whole number. It must be 0 or more and at most `maxOrder` (1,048,576). |
  | `x` | `number` | none | the point where you want the value | It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family. |

- **Result:** `number`: the value. It has no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is above `maxOrder` (1,048,576).
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.laguerreL(3, 0.5));
```

```text
-0.14583333333333331
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `laguerreLWithDerivative`

- **In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `o.f64.laguerreLWithDerivative(n, x)`. The TypeScript signature is `laguerreLWithDerivative(n: number, x: number): [number, number]`.
  For single precision, call `o.f32.laguerreLWithDerivative(n, x)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the order of the polynomial | Whole number. It must be 0 or more and at most `maxOrder` (1,048,576). |
  | `x` | `number` | none | the point where you want the value | It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family. |

- **Result:** `[number, number]`: the value and the slope. Both have no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is above `maxOrder` (1,048,576).
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.laguerreLWithDerivative(3, 0.5));
```

```text
[ -0.14583333333333331, -1.625 ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `laguerreLAll`

- **In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `o.f64.laguerreLAll(x, count)`. The TypeScript signature is `laguerreLAll(x: number, count: number): A`.
  For single precision, call `o.f32.laguerreLAll(x, count)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | the point where you want the values | It must be finite (not NaN and not infinite). |
  | `count` | `number` | none | the number of orders to return; entry `k` of the result is order `k` | Whole number from 1 to 1,048,577. |

- **Result:** `Float64Array` (`Float32Array` for `f32`) with `count` entries. Entry `k` is the value for order `k`. It has no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `count` is 0.
  - `count` is above 1,048,577 (the order is above `maxOrder`).
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.laguerreLAll(0.5, 4));
```

```text
Float64Array(4) [ 1, 0.5, 0.125, -0.14583333333333331 ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `genLaguerreL`

- **In plain words:** Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.

- **Call:** `o.f64.genLaguerreL(n, alpha, x)`. The TypeScript signature is `genLaguerreL(n: number, alpha: number, x: number): number`.
  For single precision, call `o.f32.genLaguerreL(n, alpha, x)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the order of the polynomial | Whole number. It must be 0 or more and at most `maxOrder` (1,048,576). |
  | `alpha` | `number` | none | the shape parameter | It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial. |
  | `x` | `number` | none | the point where you want the value | It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family. |

- **Result:** `number`: the value. It has no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is above `maxOrder` (1,048,576).
  - `alpha` is NaN, infinite or outside its allowed range.
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.genLaguerreL(3, 0.5, 0.5));
```

```text
0.41666666666666663
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `genLaguerreLWithDerivative`

- **In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `o.f64.genLaguerreLWithDerivative(n, alpha, x)`. The TypeScript signature is `genLaguerreLWithDerivative(n: number, alpha: number, x: number): [number, number]`.
  For single precision, call `o.f32.genLaguerreLWithDerivative(n, alpha, x)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the order of the polynomial | Whole number. It must be 0 or more and at most `maxOrder` (1,048,576). |
  | `alpha` | `number` | none | the shape parameter | It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial. |
  | `x` | `number` | none | the point where you want the value | It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family. |

- **Result:** `[number, number]`: the value and the slope. Both have no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is above `maxOrder` (1,048,576).
  - `alpha` is NaN, infinite or outside its allowed range.
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.genLaguerreLWithDerivative(3, 0.5, 0.5));
```

```text
[ 0.41666666666666663, -2.7499999999999996 ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `genLaguerreLAll`

- **In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `o.f64.genLaguerreLAll(alpha, x, count)`. The TypeScript signature is `genLaguerreLAll(alpha: number, x: number, count: number): A`.
  For single precision, call `o.f32.genLaguerreLAll(alpha, x, count)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `number` | none | the shape parameter | It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial. |
  | `x` | `number` | none | the point where you want the values | It must be finite (not NaN and not infinite). |
  | `count` | `number` | none | the number of orders to return; entry `k` of the result is order `k` | Whole number from 1 to 1,048,577. |

- **Result:** `Float64Array` (`Float32Array` for `f32`) with `count` entries. Entry `k` is the value for order `k`. It has no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `count` is 0.
  - `count` is above 1,048,577 (the order is above `maxOrder`).
  - `alpha` is NaN, infinite or outside its allowed range.
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.genLaguerreLAll(0.5, 0.5, 4));
```

```text
Float64Array(4) [ 1, 1, 0.75, 0.41666666666666663 ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gegenbauerC`

- **In plain words:** Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.

- **Call:** `o.f64.gegenbauerC(n, lambda, x)`. The TypeScript signature is `gegenbauerC(n: number, lambda: number, x: number): number`.
  For single precision, call `o.f32.gegenbauerC(n, lambda, x)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the order of the polynomial | Whole number. It must be 0 or more and at most `maxOrder` (1,048,576). |
  | `lambda` | `number` | none | the shape parameter | It must be finite, greater than -1/2 and not 0. |
  | `x` | `number` | none | the point where you want the value | It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |

- **Result:** `number`: the value. It has no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is above `maxOrder` (1,048,576).
  - `lambda` is NaN, infinite or outside its allowed range.
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.gegenbauerC(3, 1.5, 0.5));
```

```text
-1.5625
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gegenbauerCWithDerivative`

- **In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `o.f64.gegenbauerCWithDerivative(n, lambda, x)`. The TypeScript signature is `gegenbauerCWithDerivative(n: number, lambda: number, x: number): [number, number]`.
  For single precision, call `o.f32.gegenbauerCWithDerivative(n, lambda, x)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the order of the polynomial | Whole number. It must be 0 or more and at most `maxOrder` (1,048,576). |
  | `lambda` | `number` | none | the shape parameter | It must be finite, greater than -1/2 and not 0. |
  | `x` | `number` | none | the point where you want the value | It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |

- **Result:** `[number, number]`: the value and the slope. Both have no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is above `maxOrder` (1,048,576).
  - `lambda` is NaN, infinite or outside its allowed range.
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.gegenbauerCWithDerivative(3, 1.5, 0.5));
```

```text
[ -1.5625, 5.625 ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gegenbauerCAll`

- **In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `o.f64.gegenbauerCAll(lambda, x, count)`. The TypeScript signature is `gegenbauerCAll(lambda: number, x: number, count: number): A`.
  For single precision, call `o.f32.gegenbauerCAll(lambda, x, count)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `number` | none | the shape parameter | It must be finite, greater than -1/2 and not 0. |
  | `x` | `number` | none | the point where you want the values | It must be finite (not NaN and not infinite). |
  | `count` | `number` | none | the number of orders to return; entry `k` of the result is order `k` | Whole number from 1 to 1,048,577. |

- **Result:** `Float64Array` (`Float32Array` for `f32`) with `count` entries. Entry `k` is the value for order `k`. It has no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `count` is 0.
  - `count` is above 1,048,577 (the order is above `maxOrder`).
  - `lambda` is NaN, infinite or outside its allowed range.
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.gegenbauerCAll(1.5, 0.5, 4));
```

```text
Float64Array(4) [ 1, 1.5, 0.375, -1.5625 ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `jacobiP`

- **In plain words:** Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

- **Call:** `o.f64.jacobiP(n, alpha, beta, x)`. The TypeScript signature is `jacobiP(n: number, alpha: number, beta: number, x: number): number`.
  For single precision, call `o.f32.jacobiP(n, alpha, beta, x)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the order of the polynomial | Whole number. It must be 0 or more and at most `maxOrder` (1,048,576). |
  | `alpha` | `number` | none | the first shape parameter | It must be finite and greater than -1. |
  | `beta` | `number` | none | the second shape parameter | It must be finite and greater than -1. |
  | `x` | `number` | none | the point where you want the value | It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |

- **Result:** `number`: the value. It has no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is above `maxOrder` (1,048,576).
  - `alpha` is NaN, infinite or outside its allowed range.
  - `beta` is NaN, infinite or outside its allowed range.
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.jacobiP(3, 0.5, 1.5, 0.5));
```

```text
-0.65625
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `jacobiPWithDerivative`

- **In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `o.f64.jacobiPWithDerivative(n, alpha, beta, x)`. The TypeScript signature is `jacobiPWithDerivative(n: number, alpha: number, beta: number, x: number): [number, number]`.
  For single precision, call `o.f32.jacobiPWithDerivative(n, alpha, beta, x)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the order of the polynomial | Whole number. It must be 0 or more and at most `maxOrder` (1,048,576). |
  | `alpha` | `number` | none | the first shape parameter | It must be finite and greater than -1. |
  | `beta` | `number` | none | the second shape parameter | It must be finite and greater than -1. |
  | `x` | `number` | none | the point where you want the value | It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |

- **Result:** `[number, number]`: the value and the slope. Both have no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is above `maxOrder` (1,048,576).
  - `alpha` is NaN, infinite or outside its allowed range.
  - `beta` is NaN, infinite or outside its allowed range.
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.jacobiPWithDerivative(3, 0.5, 1.5, 0.5));
```

```text
[ -0.65625, 2.220446049250313e-16 ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `jacobiPAll`

- **In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `o.f64.jacobiPAll(alpha, beta, x, count)`. The TypeScript signature is `jacobiPAll(alpha: number, beta: number, x: number, count: number): A`.
  For single precision, call `o.f32.jacobiPAll(alpha, beta, x, count)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `number` | none | the first shape parameter | It must be finite and greater than -1. |
  | `beta` | `number` | none | the second shape parameter | It must be finite and greater than -1. |
  | `x` | `number` | none | the point where you want the values | It must be finite (not NaN and not infinite). |
  | `count` | `number` | none | the number of orders to return; entry `k` of the result is order `k` | Whole number from 1 to 1,048,577. |

- **Result:** `Float64Array` (`Float32Array` for `f32`) with `count` entries. Entry `k` is the value for order `k`. It has no unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `count` is 0.
  - `count` is above 1,048,577 (the order is above `maxOrder`).
  - `alpha` is NaN, infinite or outside its allowed range.
  - `beta` is NaN, infinite or outside its allowed range.
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.jacobiPAll(0.5, 1.5, 0.5, 4));
```

```text
Float64Array(4) [ 1, 0.5, -0.3125, -0.65625 ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `recurrenceCoefficients`

- **In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

- **Call:** `o.f64.recurrenceCoefficients(family, k)`. The TypeScript signature is `recurrenceCoefficients(family: Family, k: number): Coefficients`.
  For single precision, call `o.f32.recurrenceCoefficients(family, k)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `Family` | none | the family, as an object | `name` is `legendre`, `chebyshevT`, `chebyshevU`, `hermiteH`, `hermiteHe`, `laguerre`, `gegenbauer` or `jacobi`. `laguerre` and `jacobi` need `alpha`, and `jacobi` needs `beta`; each is finite and greater than -1. `gegenbauer` needs `lambda`, finite, greater than -1/2 and not 0. |
  | `k` | `number` | none | the step | Whole number. It must be 0 or more and at most `maxOrder` (1,048,576). |

- **Result:** `Coefficients`, an object with two fields: `alpha` (`number`), the first number of the pair, and `beta` (`number`), the second number of the pair.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `k` is above `maxOrder`.
  - A shape parameter of `family` is NaN, infinite or outside its allowed range.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.recurrenceCoefficients({ name: "jacobi", alpha: 0.5, beta: 1.5 }, 2));
```

```text
{ alpha: 0.041666666666666664, beta: 0.2222222222222222 }
```

- **Method:** It uses closed formulas for each family.

### `recurrence_coefficients_u`

- **In plain words:** Tells you the two recurrence numbers `alpha_k` and `beta_k` of `recurrence_coefficients` for family parameters with an uncertainty, together with the uncertainty of each result. Use it when a parameter of the family is a measured number.

- **Call:** `o.f64.recurrenceCoefficients(family, k)` with a `{ value, stdDev }` record for a family parameter. The TypeScript overload takes a `MeasuredFamily`.

- **Inputs:** `family` with `alpha`, `lambda` or `beta` as a number or a `{ value, stdDev }` record; `k` as in `recurrenceCoefficients`.

- **Result:** `{ alpha, beta }`, each a record with `value`, `stdDev`, `gradient` (two partial derivatives) and `warnings`, or `null` when the output is unavailable.

- **Errors:** a parameter outside its range raises the same error as the plain call (for example `lambda` equal to 0); a negative, infinite or NaN standard deviation raises the bad standard deviation error.

### `recurrence_coefficients_propagate`

- **In plain words:** Tells you `alpha_k` and `beta_k` with their uncertainty and the full gradient. Use it when the two family parameters are correlated or when you need the partial derivatives.

- **Call:** The same call returns the gradient of each coefficient over the two family parameters in `gradient`.

- **Inputs:** as for `recurrence_coefficients_u`. The inputs are independent.

- **Result:** as for `recurrence_coefficients_u`.

- **Errors:** a parameter outside its range raises the same error as the plain call (for example `lambda` equal to 0); a negative, infinite or NaN standard deviation raises the bad standard deviation error.

### `recurrenceTable`

- **In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

- **Call:** `o.f64.recurrenceTable(family, count)`. The TypeScript signature is `recurrenceTable(family: Family, count: number): CoefficientTable<A>`.
  For single precision, call `o.f32.recurrenceTable(family, count)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `Family` | none | the family, as an object | `name` is `legendre`, `chebyshevT`, `chebyshevU`, `hermiteH`, `hermiteHe`, `laguerre`, `gegenbauer` or `jacobi`. `laguerre` and `jacobi` need `alpha`, and `jacobi` needs `beta`; each is finite and greater than -1. `gegenbauer` needs `lambda`, finite, greater than -1/2 and not 0. |
  | `count` | `number` | none | the number of steps to return; entry `k` of each result array is step `k` | Whole number from 1 to 1,048,577. |

- **Result:** `CoefficientTable`, an object with two fields: `alpha` and `beta`. Each is a `Float64Array` (`Float32Array` for `f32`) with `count` entries. Entry `k` of each array is the pair for step `k`.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `count` is 0.
  - `count` is above 1,048,577.
  - A shape parameter of `family` is NaN, infinite or outside its allowed range.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.recurrenceTable({ name: "jacobi", alpha: 0.5, beta: 1.5 }, 4));
```

```text
{
  alpha: Float64Array(4) [
    0.25,
    0.08333333333333333,
    0.041666666666666664,
    0.025
  ],
  beta: Float64Array(4) [
    1.5707963267948968,
    0.1875,
    0.2222222222222222,
    0.234375
  ]
}
```

- **Method:** It uses closed formulas for each family.

### `gaussLegendre`

- **In plain words:** Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.

- **Call:** `o.f64.gaussLegendre(n)`. The TypeScript signature is `gaussLegendre(n: number): Rule<A>`.
  For single precision, call `o.f32.gaussLegendre(n)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the number of nodes of the rule | Whole number from 1 to 1,048,576. |

- **Result:** `Rule`, an object with two fields: `nodes` (the points, in the unit of your variable) and `weights` (the factors). Each is a `Float64Array` (`Float32Array` for `f32`) with `n` entries.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is 0.
  - `n` is above 1,048,576.
  - The method does not converge.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.gaussLegendre(3));
```

```text
{
  nodes: Float64Array(3) [ -0.7745966692414834, 0, 0.7745966692414834 ],
  weights: Float64Array(3) [
    0.5555555555555555,
    0.8888888888888888,
    0.5555555555555555
  ]
}
```

- **Method:** It refines each node with Newton steps on the Legendre polynomial.

### `gaussChebyshevT`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.

- **Call:** `o.f64.gaussChebyshevT(n)`. The TypeScript signature is `gaussChebyshevT(n: number): Rule<A>`.
  For single precision, call `o.f32.gaussChebyshevT(n)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the number of nodes of the rule | Whole number from 1 to 1,048,576. |

- **Result:** `Rule`, an object with two fields: `nodes` (the points, in the unit of your variable) and `weights` (the factors). Each is a `Float64Array` (`Float32Array` for `f32`) with `n` entries.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is 0.
  - `n` is above 1,048,576.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.gaussChebyshevT(3));
```

```text
{
  nodes: Float64Array(3) [ -0.8660254037844387, 0, 0.8660254037844387 ],
  weights: Float64Array(3) [
    1.0471975511965976,
    1.0471975511965976,
    1.0471975511965976
  ]
}
```

- **Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

### `gaussChebyshevU`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.

- **Call:** `o.f64.gaussChebyshevU(n)`. The TypeScript signature is `gaussChebyshevU(n: number): Rule<A>`.
  For single precision, call `o.f32.gaussChebyshevU(n)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the number of nodes of the rule | Whole number from 1 to 1,048,576. |

- **Result:** `Rule`, an object with two fields: `nodes` (the points, in the unit of your variable) and `weights` (the factors). Each is a `Float64Array` (`Float32Array` for `f32`) with `n` entries.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is 0.
  - `n` is above 1,048,576.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.gaussChebyshevU(3));
```

```text
{
  nodes: Float64Array(3) [ -0.7071067811865476, 0, 0.7071067811865476 ],
  weights: Float64Array(3) [
    0.3926990816987241,
    0.7853981633974483,
    0.3926990816987241
  ]
}
```

- **Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

### `gaussLobattoLegendre`

- **In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.

- **Call:** `o.f64.gaussLobattoLegendre(n)`. The TypeScript signature is `gaussLobattoLegendre(n: number): Rule<A>`.
  For single precision, call `o.f32.gaussLobattoLegendre(n)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the number of nodes of the rule | Whole number from 1 to 1,048,576. |

- **Result:** `Rule`, an object with two fields: `nodes` (the points, in the unit of your variable) and `weights` (the factors). Each is a `Float64Array` (`Float32Array` for `f32`) with `n` entries.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is 0.
  - `n` is above 1,048,576.
  - `nodes` has exactly 1 entry.
  - The Newton steps do not converge in 64 steps. Then the outputs may be partly written.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.gaussLobattoLegendre(3));
```

```text
{
  nodes: Float64Array(3) [ -1, -0, 1 ],
  weights: Float64Array(3) [
    0.3333333333333333,
    1.3333333333333333,
    0.3333333333333333
  ]
}
```

- **Method:** It finds the inner nodes with Newton steps on the slope of a Legendre polynomial.

### `gaussRadauLegendre`

- **In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.

- **Call:** `o.f64.gaussRadauLegendre(n)`. The TypeScript signature is `gaussRadauLegendre(n: number): Rule<A>`.
  For single precision, call `o.f32.gaussRadauLegendre(n)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the number of nodes of the rule | Whole number from 1 to 1,048,576. |

- **Result:** `Rule`, an object with two fields: `nodes` (the points, in the unit of your variable) and `weights` (the factors). Each is a `Float64Array` (`Float32Array` for `f32`) with `n` entries.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is 0.
  - `n` is above 1,048,576.
  - The Newton steps do not converge in 64 steps. Then the outputs may be partly written.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.gaussRadauLegendre(3));
```

```text
{
  nodes: Float64Array(3) [ -1, -0.28989794855663564, 0.6898979485566356 ],
  weights: Float64Array(3) [
    0.2222222222222222,
    1.0249716523768433,
    0.7528061254009356
  ]
}
```

- **Method:** It finds the other nodes with Newton steps on a mix of two Legendre polynomials.

### `gaussHermite`

- **In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.

- **Call:** `o.f64.gaussHermite(n)`. The TypeScript signature is `gaussHermite(n: number): Rule<A>`.
  For single precision, call `o.f32.gaussHermite(n)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the number of nodes of the rule | Whole number from 1 to 1,048,576. |

- **Result:** `Rule`, an object with two fields: `nodes` (the points, in the unit of your variable) and `weights` (the factors). Each is a `Float64Array` (`Float32Array` for `f32`) with `n` entries.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is 0.
  - `n` is above 1,048,576.
  - The method does not converge, or a node or weight cannot be stored as a number of the chosen type.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.gaussHermite(3));
```

```text
{
  nodes: Float64Array(3) [ -1.2247448713915892, 0, 1.2247448713915892 ],
  weights: Float64Array(3) [
    0.2954089751509193,
    1.1816359006036772,
    0.2954089751509193
  ]
}
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gaussHermiteE`

- **In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.

- **Call:** `o.f64.gaussHermiteE(n)`. The TypeScript signature is `gaussHermiteE(n: number): Rule<A>`.
  For single precision, call `o.f32.gaussHermiteE(n)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the number of nodes of the rule | Whole number from 1 to 1,048,576. |

- **Result:** `Rule`, an object with two fields: `nodes` (the points, in the unit of your variable) and `weights` (the factors). Each is a `Float64Array` (`Float32Array` for `f32`) with `n` entries.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is 0.
  - `n` is above 1,048,576.
  - The method does not converge, or a node or weight cannot be stored as a number of the chosen type.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.gaussHermiteE(3));
```

```text
{
  nodes: Float64Array(3) [ -1.7320508075688774, 0, 1.7320508075688774 ],
  weights: Float64Array(3) [
    0.41777137910516665,
    1.6710855164206668,
    0.41777137910516665
  ]
}
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gaussLaguerre`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.

- **Call:** `o.f64.gaussLaguerre(n)`. The TypeScript signature is `gaussLaguerre(n: number): Rule<A>`.
  For single precision, call `o.f32.gaussLaguerre(n)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the number of nodes of the rule | Whole number from 1 to 1,048,576. |

- **Result:** `Rule`, an object with two fields: `nodes` (the points, in the unit of your variable) and `weights` (the factors). Each is a `Float64Array` (`Float32Array` for `f32`) with `n` entries.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is 0.
  - `n` is above 1,048,576.
  - The method does not converge, or a node or weight cannot be stored as a number of the chosen type.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.gaussLaguerre(3));
```

```text
{
  nodes: Float64Array(3) [
    0.415774556783479,
    2.294280360279042,
    6.2899450829374794
  ],
  weights: Float64Array(3) [
    0.711093009929173,
    0.2785177335692408,
    0.010389256501586133
  ]
}
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gaussGenLaguerre`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. Use it when your integral has this kind of weight in it.

- **Call:** `o.f64.gaussGenLaguerre(alpha, n)`. The TypeScript signature is `gaussGenLaguerre(alpha: number, n: number): Rule<A>`.
  For single precision, call `o.f32.gaussGenLaguerre(alpha, n)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `number` | none | the shape parameter | It must be finite and greater than -1. |
  | `n` | `number` | none | the number of nodes of the rule | Whole number from 1 to 1,048,576. |

- **Result:** `Rule`, an object with two fields: `nodes` (the points, in the unit of your variable) and `weights` (the factors). Each is a `Float64Array` (`Float32Array` for `f32`) with `n` entries.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is 0.
  - `n` is above 1,048,576.
  - `alpha` is NaN, infinite or outside its allowed range.
  - The method does not converge, or a node or weight cannot be stored as a number of the chosen type.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.gaussGenLaguerre(0.5, 3));
```

```text
{
  nodes: Float64Array(3) [
    0.666325907702371,
    2.8007750541502565,
    7.032899038147373
  ],
  weights: Float64Array(3) [
    0.5671862778403114,
    0.3053717688445466,
    0.013668878767900128
  ]
}
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gaussGegenbauer`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.

- **Call:** `o.f64.gaussGegenbauer(lambda, n)`. The TypeScript signature is `gaussGegenbauer(lambda: number, n: number): Rule<A>`.
  For single precision, call `o.f32.gaussGegenbauer(lambda, n)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `number` | none | the shape parameter | It must be finite, greater than -1/2 and not 0. |
  | `n` | `number` | none | the number of nodes of the rule | Whole number from 1 to 1,048,576. |

- **Result:** `Rule`, an object with two fields: `nodes` (the points, in the unit of your variable) and `weights` (the factors). Each is a `Float64Array` (`Float32Array` for `f32`) with `n` entries.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is 0.
  - `n` is above 1,048,576.
  - `lambda` is NaN, infinite or outside its allowed range.
  - The method does not converge, or a node or weight cannot be stored as a number of the chosen type.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.gaussGegenbauer(1.5, 3));
```

```text
{
  nodes: Float64Array(3) [ -0.6546536707079771, 0, 0.6546536707079771 ],
  weights: Float64Array(3) [
    0.31111111111111117,
    0.711111111111111,
    0.31111111111111117
  ]
}
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gaussJacobi`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.

- **Call:** `o.f64.gaussJacobi(alpha, beta, n)`. The TypeScript signature is `gaussJacobi(alpha: number, beta: number, n: number): Rule<A>`.
  For single precision, call `o.f32.gaussJacobi(alpha, beta, n)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `number` | none | the first shape parameter | It must be finite and greater than -1. |
  | `beta` | `number` | none | the second shape parameter | It must be finite and greater than -1. |
  | `n` | `number` | none | the number of nodes of the rule | Whole number from 1 to 1,048,576. |

- **Result:** `Rule`, an object with two fields: `nodes` (the points, in the unit of your variable) and `weights` (the factors). Each is a `Float64Array` (`Float32Array` for `f32`) with `n` entries.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `n` is 0.
  - `n` is above 1,048,576.
  - `alpha` or `beta` is NaN, infinite or outside its allowed range.
  - The method does not converge, or a node or weight cannot be stored as a number of the chosen type.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.gaussJacobi(0.5, 1.5, 3));
```

```text
{
  nodes: Float64Array(3) [
    -0.5379862043520485,
    0.15282886386478045,
    0.760157340487268
  ],
  weights: Float64Array(3) [
    0.2415939231255808,
    0.8030739600082109,
    0.5261284436611051
  ]
}
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gaussFromRecurrence`

- **In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

- **Call:** `o.f64.gaussFromRecurrence(alpha, beta)`. The TypeScript signature is `gaussFromRecurrence(alpha: ArrayLike<number>, beta: ArrayLike<number>): Rule<A>`.
  For single precision, call `o.f32.gaussFromRecurrence(alpha, beta)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `ArrayLike<number>` | unit of your variable | the first number of each recurrence pair | Array of 1 to 1,048,576 finite numbers. `beta` has the same length. |
  | `beta` | `ArrayLike<number>` | unit of the weights | the second number of each recurrence pair; entry 0 is the total mass | Same length as `alpha`. Each entry is finite and greater than 0. Give the monic form, not the orthonormal form. |

- **Result:** `Rule`, an object with two fields: `nodes` (the points, in the unit of your variable) and `weights` (the factors). Each is a `Float64Array` (`Float32Array` for `f32`) with the length of `alpha` entries.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `alpha` is empty.
  - The length is above 1,048,576.
  - `alpha` and `beta` have different lengths.
  - An entry of `alpha` is NaN or infinite, or an entry of `beta` is NaN, infinite or not above 0.
  - The method uses more than 30 times the length of QL sweeps, a value overflows, or a node or weight cannot be stored.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
const table = o.f64.recurrenceTable({ name: "legendre" }, 3);
console.log(o.f64.gaussFromRecurrence(table.alpha, table.beta));
```

```text
{
  nodes: Float64Array(3) [ -0.7745966692414833, 0, 0.7745966692414833 ],
  weights: Float64Array(3) [
    0.5555555555555556,
    0.8888888888888888,
    0.5555555555555556
  ]
}
```

- **Method:** It finds the nodes as the eigenvalues of a small matrix that the coefficients make (Golub–Welsch method).

### `chebyshevSeries`

- **In plain words:** Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

- **Call:** `o.f64.chebyshevSeries(coeffs, x)`. The TypeScript signature is `chebyshevSeries(coeffs: ArrayLike<number>, x: number): number`.
  For single precision, call `o.f32.chebyshevSeries(coeffs, x)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `ArrayLike<number>` | unit of the curve | the factor of each polynomial; entry `k` goes with order `k` | It must have 1 or more entries. Each entry must be finite. |
  | `x` | `number` | none | the point | It must be finite. The accuracy limits hold for `x` from -1 to 1. |

- **Result:** `number`: the value of the sum, in the unit of the curve.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `coeffs` is empty.
  - `coeffs` has more than 1,048,577 entries.
  - An entry of `coeffs` is NaN or infinite.
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.chebyshevSeries([1, 2, 3], 0.5));
```

```text
0.5
```

- **Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

### `legendreSeries`

- **In plain words:** Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

- **Call:** `o.f64.legendreSeries(coeffs, x)`. The TypeScript signature is `legendreSeries(coeffs: ArrayLike<number>, x: number): number`.
  For single precision, call `o.f32.legendreSeries(coeffs, x)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `ArrayLike<number>` | unit of the curve | the factor of each polynomial; entry `k` goes with order `k` | It must have 1 or more entries. Each entry must be finite. |
  | `x` | `number` | none | the point | It must be finite. The accuracy limits hold for `x` from -1 to 1. |

- **Result:** `number`: the value of the sum, in the unit of the curve.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `coeffs` is empty.
  - `coeffs` has more than 1,048,577 entries.
  - An entry of `coeffs` is NaN or infinite.
  - `x` is NaN or infinite.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.legendreSeries([1, 2, 3], 0.5));
```

```text
1.625
```

- **Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

### `stieltjes`

- **In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

- **Call:** `o.f64.stieltjes(nodes, weights, count)`. The TypeScript signature is `stieltjes(nodes: ArrayLike<number>, weights: ArrayLike<number>, count: number): CoefficientTable<A>`.
  For single precision, call `o.f32.stieltjes(nodes, weights, count)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nodes` | `ArrayLike<number>` | unit of your variable | the points, `N` of them, in the unit of your variable | Each must be finite. `N` is from 1 to 1,048,576. |
  | `weights` | `ArrayLike<number>` | none | the mass of each point, `N` of them | Each must be finite and greater than 0. Same length as `nodes`. |
  | `count` | `number` | none | the number of coefficient pairs to return | Whole number from 1 up to the length of `nodes`. |

- **Result:** `CoefficientTable`, an object with two fields: `alpha` and `beta`. Each is a `Float64Array` (`Float32Array` for `f32`) with `count` entries. `beta[0]` is the total mass.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `nodes` is empty.
  - `nodes` has more than 1,048,576 entries.
  - `weights` has another length than `nodes`, or `count` is 0 or above the length of `nodes`.
  - A node is NaN or infinite, or a weight is NaN, infinite or not above 0.
  - A residual norm is not above 0 or is not finite. This happens when there are too few different points.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.stieltjes([0, 1, 2, 3], [1, 1, 1, 1], 4));
```

```text
{
  alpha: Float64Array(4) [
    1.5,
    1.4999999999999998,
    1.5000000000000004,
    1.4999999999999991
  ],
  beta: Float64Array(4) [ 4, 1.25, 0.8000000000000002, 0.44999999999999996 ]
}
```

- **Method:** It builds each polynomial from the two before it and measures its size with the weights (the discrete Stieltjes procedure).

### `lanczos`

- **In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

- **Call:** `o.f64.lanczos(nodes, weights, count)`. The TypeScript signature is `lanczos(nodes: ArrayLike<number>, weights: ArrayLike<number>, count: number): CoefficientTable<A>`.
  For single precision, call `o.f32.lanczos(nodes, weights, count)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nodes` | `ArrayLike<number>` | unit of your variable | the points, `N` of them, in the unit of your variable | Each must be finite. `N` is from 1 to 1,048,576. |
  | `weights` | `ArrayLike<number>` | none | the mass of each point, `N` of them | Each must be finite and greater than 0. Same length as `nodes`. |
  | `count` | `number` | none | the number of coefficient pairs to return | Whole number from 1 up to the length of `nodes`. |

- **Result:** `CoefficientTable`, an object with two fields: `alpha` and `beta`. Each is a `Float64Array` (`Float32Array` for `f32`) with `count` entries. `beta[0]` is the total mass.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `nodes` is empty.
  - `nodes` has more than 1,048,576 entries.
  - `weights` has another length than `nodes`, or `count` is 0 or above the length of `nodes`.
  - A node is NaN or infinite, or a weight is NaN, infinite or not above 0.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.lanczos([0, 1, 2, 3], [1, 1, 1, 1], 4));
```

```text
{
  alpha: Float64Array(4) [
    1.5000000000000007,
    1.5,
    1.5000000000000004,
    1.5000000000000004
  ],
  beta: Float64Array(4) [
    4,
    1.2500000000000007,
    0.7999999999999999,
    0.45000000000000046
  ]
}
```

- **Method:** It turns the problem into a matrix and reduces it with plane rotations (the Lanczos method).

### `familyCheck`

- **In plain words:** Tells you if the shape parameters of a family are allowed. Use it before you build a rule.

- **Call:** `o.f64.familyCheck(family)`. The TypeScript signature is `familyCheck(family: Family): void`.
  For single precision, call `o.f32.familyCheck(family)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `Family` | none | the family, as an object | `name` is `legendre`, `chebyshevT`, `chebyshevU`, `hermiteH`, `hermiteHe`, `laguerre`, `gegenbauer` or `jacobi`. `laguerre` and `jacobi` need `alpha`, and `jacobi` needs `beta`; each is finite and greater than -1. `gegenbauer` needs `lambda`, finite, greater than -1/2 and not 0. |

- **Result:** Nothing (`undefined`). The call returns when the parameters are allowed.
- **Errors:**

  The call throws `OrthopolyError` when:

  - A shape parameter is NaN, infinite or outside its allowed range.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
o.f64.familyCheck({ name: "jacobi", alpha: 0.5, beta: 1.5 });
console.log("the parameters are allowed");
```

```text
the parameters are allowed
```

- **Method:** It compares each parameter with its bound.

### `familySupport`

- **In plain words:** Tells you the range where the weight of the family lives. Use it to know where the nodes of a rule will fall.

- **Call:** `o.f64.familySupport(family)`. The TypeScript signature is `familySupport(family: Family): [number, number]`.
  For single precision, call `o.f32.familySupport(family)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `Family` | none | the family, as an object | `name` is `legendre`, `chebyshevT`, `chebyshevU`, `hermiteH`, `hermiteHe`, `laguerre`, `gegenbauer` or `jacobi`. `laguerre` and `jacobi` need `alpha`, and `jacobi` needs `beta`; each is finite and greater than -1. `gegenbauer` needs `lambda`, finite, greater than -1/2 and not 0. |

- **Result:** `[number, number]`: the low end and the high end of the range. An end can be `Infinity` or `-Infinity`. The unit is the unit of your variable.
- **Errors:**

  The call throws `OrthopolyError` when:

  - It does not fail. It does not check the parameters.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.familySupport({ name: "jacobi", alpha: 0.5, beta: 1.5 }));
```

```text
[ -1, 1 ]
```

- **Method:** It reads the range from a table of families.

### `familyIsSymmetric`

- **In plain words:** Tells you if the polynomials of the family are mirror images about zero. Use it to know if the nodes of a rule come in pairs of equal size and opposite sign.

- **Call:** `o.f64.familyIsSymmetric(family)`. The TypeScript signature is `familyIsSymmetric(family: Family): boolean`.
  For single precision, call `o.f32.familyIsSymmetric(family)`. It takes the same arguments, rounds the inputs to `f32` and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `Family` | none | the family, as an object | `name` is `legendre`, `chebyshevT`, `chebyshevU`, `hermiteH`, `hermiteHe`, `laguerre`, `gegenbauer` or `jacobi`. `laguerre` and `jacobi` need `alpha`, and `jacobi` needs `beta`; each is finite and greater than -1. `gegenbauer` needs `lambda`, finite, greater than -1/2 and not 0. |

- **Result:** `boolean`: `true` or `false`.
- **Errors:**

  The call throws `OrthopolyError` when:

  - It does not fail.

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.familyIsSymmetric({ name: "jacobi", alpha: 0.5, beta: 1.5 }));
```

```text
false
```

- **Method:** It reads the answer from a table of families.

### `assocLegendreP`

- **In plain words:** Tells you the value of the associated Legendre function of degree `l` and order `m` at `x`, in the classical plain scale. Use it when you need one value at one point.

- **Call:** `o.f64.assocLegendreP(l, m, x[, options])`. The TypeScript signature is `assocLegendreP(l: number, m: number, x: number, options?: AssocOptions): number`.
  For single precision, call `o.f32.assocLegendreP(l, m, x, options)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `l` | `number` | none | the degree | Whole number from 0 to `maxOrder` (1,048,576). |
  | `m` | `number` | none | the order | Whole number from 0 to `l`. |
  | `x` | `number` | none | the cosine of the colatitude, `cos(theta)` | From -1 to 1. |
  | `options` | `object` | none | `{ phase: "condonShortley" \| "omitted" }`. The default `condonShortley` keeps the factor (-1)^m in the function; `omitted` leaves it out. | Optional. Leave it out for the default. |

- **Result:** `number`: the value. It has no unit. For high degrees the plain scale can overflow to infinity; use the orthonormal call then.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `m` is above `l`, or `x` is outside -1 to 1 or NaN (status 1, `INVALID_INPUT`).
  - `l` is above `maxOrder` (status 2, `ORDER_TOO_LARGE`).
  - An option has an unknown value (status 1).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.assocLegendreP(2, 1, 0.5));
console.log(o.f64.assocLegendreP(2, 1, 0.5, { phase: "omitted" }));
```

```text
-1.299038105676658
1.299038105676658
```

- **Method:** The recurrence in the degree, run on a scaled copy so that nothing underflows.

### `assocLegendrePWithDtheta`

- **In plain words:** Tells you the value of the associated Legendre function (the classical plain scale) and its slope in the angle `theta`. Use it when you need both. The slope is finite at both poles.

- **Call:** `o.f64.assocLegendrePWithDtheta(l, m, theta[, options])`. The TypeScript signature is `assocLegendrePWithDtheta(l: number, m: number, theta: number, options?: AssocOptions): ValueSlope`.
  For single precision, call `o.f32.assocLegendrePWithDtheta(l, m, theta, options)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `l` | `number` | none | the degree | Whole number from 0 to `maxOrder` (1,048,576). |
  | `m` | `number` | none | the order | Whole number from 0 to `l`. |
  | `theta` | `number` | radians | the colatitude, measured from the pole | From 0 to pi. |
  | `options` | `object` | none | `{ phase: "condonShortley" \| "omitted" }`. The default `condonShortley` keeps the factor (-1)^m in the function; `omitted` leaves it out. | Optional. Leave it out for the default. |

- **Result:** `{ value, dtheta }`: the value and `d value / d theta`, both without a unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `m` is above `l`, or `theta` is outside 0 to pi or NaN (status 1, `INVALID_INPUT`).
  - `l` is above `maxOrder` (status 2, `ORDER_TOO_LARGE`).
  - An option has an unknown value (status 1).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.assocLegendrePWithDtheta(2, 1, 1));
```

```text
{ value: -1.3639461402385227, dtheta: 1.2484405096414268 }
```

- **Method:** The recurrence is differentiated; there is no division by `sin(theta)`.

### `assocLegendrePAll`

- **In plain words:** Gives you the values of the associated Legendre function (the classical plain scale) for every degree up to `lmax` and every order up to the degree. Use it when you need a whole table at one point.

- **Call:** `o.f64.assocLegendrePAll(lmax, x[, options])`. The TypeScript signature is `assocLegendrePAll(lmax: number, x: number, options?: AssocOptions): A`.
  For single precision, call `o.f32.assocLegendrePAll(lmax, x, options)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lmax` | `number` | none | the largest degree | Whole number from 0 to `maxOrder` (1,048,576). |
  | `x` | `number` | none | the cosine of the colatitude, `cos(theta)` | From -1 to 1. |
  | `options` | `object` | none | `{ phase: "condonShortley" \| "omitted" }`. The default `condonShortley` keeps the factor (-1)^m in the function; `omitted` leaves it out. | Optional. Leave it out for the default. |

- **Result:** `A`: a list of `(lmax + 1)(lmax + 2) / 2` values. The value for degree `l` and order `m` is at index `l (l + 1) / 2 + m`.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `x` is outside -1 to 1 or NaN (status 1, `INVALID_INPUT`).
  - `lmax` is above `maxOrder` (status 2, `ORDER_TOO_LARGE`).
  - An option has an unknown value (status 1).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.assocLegendrePAll(2, 0.5));
```

```text
Float64Array(6) [
  1,
  0.5,
  -0.8660254037844386,
  -0.125,
  -1.299038105676658,
  2.25
]
```

- **Method:** One run of the recurrence fills the whole table.

### `assocLegendrePOrthonormal`

- **In plain words:** Tells you the value of the associated Legendre function of degree `l` and order `m` at `x`, in the orthonormal scale, `sqrt((2l+1)/(4 pi) (l-m)!/(l+m)!)` times the plain function. Use it when you need one value at one point.

- **Call:** `o.f64.assocLegendrePOrthonormal(l, m, x[, options])`. The TypeScript signature is `assocLegendrePOrthonormal(l: number, m: number, x: number, options?: AssocOptions): number`.
  For single precision, call `o.f32.assocLegendrePOrthonormal(l, m, x, options)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `l` | `number` | none | the degree | Whole number from 0 to `maxOrder` (1,048,576). |
  | `m` | `number` | none | the order | Whole number from 0 to `l`. |
  | `x` | `number` | none | the cosine of the colatitude, `cos(theta)` | From -1 to 1. |
  | `options` | `object` | none | `{ phase: "condonShortley" \| "omitted" }`. The default `condonShortley` keeps the factor (-1)^m in the function; `omitted` leaves it out. | Optional. Leave it out for the default. |

- **Result:** `number`: the value. It has no unit. For high degrees the plain scale can overflow to infinity; use the orthonormal call then.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `m` is above `l`, or `x` is outside -1 to 1 or NaN (status 1, `INVALID_INPUT`).
  - `l` is above `maxOrder` (status 2, `ORDER_TOO_LARGE`).
  - An option has an unknown value (status 1).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.assocLegendrePOrthonormal(2, 1, 0.5));
console.log(o.f64.assocLegendrePOrthonormal(2, 1, 0.5, { phase: "omitted" }));
```

```text
-0.33452327177864455
0.33452327177864455
```

- **Method:** The recurrence in the degree, run on a scaled copy so that nothing underflows.

### `assocLegendrePOrthonormalWithDtheta`

- **In plain words:** Tells you the value of the associated Legendre function (the orthonormal scale, `sqrt((2l+1)/(4 pi) (l-m)!/(l+m)!)` times the plain function) and its slope in the angle `theta`. Use it when you need both. The slope is finite at both poles.

- **Call:** `o.f64.assocLegendrePOrthonormalWithDtheta(l, m, theta[, options])`. The TypeScript signature is `assocLegendrePOrthonormalWithDtheta(l: number, m: number, theta: number, options?: AssocOptions): ValueSlope`.
  For single precision, call `o.f32.assocLegendrePOrthonormalWithDtheta(l, m, theta, options)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `l` | `number` | none | the degree | Whole number from 0 to `maxOrder` (1,048,576). |
  | `m` | `number` | none | the order | Whole number from 0 to `l`. |
  | `theta` | `number` | radians | the colatitude, measured from the pole | From 0 to pi. |
  | `options` | `object` | none | `{ phase: "condonShortley" \| "omitted" }`. The default `condonShortley` keeps the factor (-1)^m in the function; `omitted` leaves it out. | Optional. Leave it out for the default. |

- **Result:** `{ value, dtheta }`: the value and `d value / d theta`, both without a unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `m` is above `l`, or `theta` is outside 0 to pi or NaN (status 1, `INVALID_INPUT`).
  - `l` is above `maxOrder` (status 2, `ORDER_TOO_LARGE`).
  - An option has an unknown value (status 1).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.assocLegendrePOrthonormalWithDtheta(2, 1, 1));
```

```text
{ value: -0.35123813794882985, dtheta: 0.32149357442344423 }
```

- **Method:** The recurrence is differentiated; there is no division by `sin(theta)`.

### `assocLegendrePOrthonormalAll`

- **In plain words:** Gives you the values of the associated Legendre function (the orthonormal scale, `sqrt((2l+1)/(4 pi) (l-m)!/(l+m)!)` times the plain function) for every degree up to `lmax` and every order up to the degree. Use it when you need a whole table at one point.

- **Call:** `o.f64.assocLegendrePOrthonormalAll(lmax, x[, options])`. The TypeScript signature is `assocLegendrePOrthonormalAll(lmax: number, x: number, options?: AssocOptions): A`.
  For single precision, call `o.f32.assocLegendrePOrthonormalAll(lmax, x, options)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lmax` | `number` | none | the largest degree | Whole number from 0 to `maxOrder` (1,048,576). |
  | `x` | `number` | none | the cosine of the colatitude, `cos(theta)` | From -1 to 1. |
  | `options` | `object` | none | `{ phase: "condonShortley" \| "omitted" }`. The default `condonShortley` keeps the factor (-1)^m in the function; `omitted` leaves it out. | Optional. Leave it out for the default. |

- **Result:** `A`: a list of `(lmax + 1)(lmax + 2) / 2` values. The value for degree `l` and order `m` is at index `l (l + 1) / 2 + m`.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `x` is outside -1 to 1 or NaN (status 1, `INVALID_INPUT`).
  - `lmax` is above `maxOrder` (status 2, `ORDER_TOO_LARGE`).
  - An option has an unknown value (status 1).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.assocLegendrePOrthonormalAll(2, 0.5));
```

```text
Float64Array(6) [
  0.28209479177387814,
  0.24430125595145993,
  -0.2992067103010745,
  -0.07884789131313,
  -0.33452327177864455,
  0.28970565151739214
]
```

- **Method:** One run of the recurrence fills the whole table.

### `assocLegendrePSchmidt`

- **In plain words:** Tells you the value of the associated Legendre function of degree `l` and order `m` at `x`, in the Schmidt scale, `sqrt((2 - delta_m0)(l-m)!/(l+m)!)` times the plain function. Use it when you need one value at one point.

- **Call:** `o.f64.assocLegendrePSchmidt(l, m, x[, options])`. The TypeScript signature is `assocLegendrePSchmidt(l: number, m: number, x: number, options?: AssocOptions): number`.
  For single precision, call `o.f32.assocLegendrePSchmidt(l, m, x, options)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `l` | `number` | none | the degree | Whole number from 0 to `maxOrder` (1,048,576). |
  | `m` | `number` | none | the order | Whole number from 0 to `l`. |
  | `x` | `number` | none | the cosine of the colatitude, `cos(theta)` | From -1 to 1. |
  | `options` | `object` | none | `{ phase: "condonShortley" \| "omitted" }`. The default `condonShortley` keeps the factor (-1)^m in the function; `omitted` leaves it out. | Optional. Leave it out for the default. |

- **Result:** `number`: the value. It has no unit. For high degrees the plain scale can overflow to infinity; use the orthonormal call then.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `m` is above `l`, or `x` is outside -1 to 1 or NaN (status 1, `INVALID_INPUT`).
  - `l` is above `maxOrder` (status 2, `ORDER_TOO_LARGE`).
  - An option has an unknown value (status 1).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.assocLegendrePSchmidt(2, 1, 0.5));
console.log(o.f64.assocLegendrePSchmidt(2, 1, 0.5, { phase: "omitted" }));
```

```text
-0.7499999999999999
0.7499999999999999
```

- **Method:** The recurrence in the degree, run on a scaled copy so that nothing underflows.

### `assocLegendrePSchmidtWithDtheta`

- **In plain words:** Tells you the value of the associated Legendre function (the Schmidt scale, `sqrt((2 - delta_m0)(l-m)!/(l+m)!)` times the plain function) and its slope in the angle `theta`. Use it when you need both. The slope is finite at both poles.

- **Call:** `o.f64.assocLegendrePSchmidtWithDtheta(l, m, theta[, options])`. The TypeScript signature is `assocLegendrePSchmidtWithDtheta(l: number, m: number, theta: number, options?: AssocOptions): ValueSlope`.
  For single precision, call `o.f32.assocLegendrePSchmidtWithDtheta(l, m, theta, options)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `l` | `number` | none | the degree | Whole number from 0 to `maxOrder` (1,048,576). |
  | `m` | `number` | none | the order | Whole number from 0 to `l`. |
  | `theta` | `number` | radians | the colatitude, measured from the pole | From 0 to pi. |
  | `options` | `object` | none | `{ phase: "condonShortley" \| "omitted" }`. The default `condonShortley` keeps the factor (-1)^m in the function; `omitted` leaves it out. | Optional. Leave it out for the default. |

- **Result:** `{ value, dtheta }`: the value and `d value / d theta`, both without a unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `m` is above `l`, or `theta` is outside 0 to pi or NaN (status 1, `INVALID_INPUT`).
  - `l` is above `maxOrder` (status 2, `ORDER_TOO_LARGE`).
  - An option has an unknown value (status 1).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.assocLegendrePSchmidtWithDtheta(2, 1, 1));
```

```text
{ value: -0.7874746712268622, dtheta: 0.7207874643087114 }
```

- **Method:** The recurrence is differentiated; there is no division by `sin(theta)`.

### `assocLegendrePSchmidtAll`

- **In plain words:** Gives you the values of the associated Legendre function (the Schmidt scale, `sqrt((2 - delta_m0)(l-m)!/(l+m)!)` times the plain function) for every degree up to `lmax` and every order up to the degree. Use it when you need a whole table at one point.

- **Call:** `o.f64.assocLegendrePSchmidtAll(lmax, x[, options])`. The TypeScript signature is `assocLegendrePSchmidtAll(lmax: number, x: number, options?: AssocOptions): A`.
  For single precision, call `o.f32.assocLegendrePSchmidtAll(lmax, x, options)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lmax` | `number` | none | the largest degree | Whole number from 0 to `maxOrder` (1,048,576). |
  | `x` | `number` | none | the cosine of the colatitude, `cos(theta)` | From -1 to 1. |
  | `options` | `object` | none | `{ phase: "condonShortley" \| "omitted" }`. The default `condonShortley` keeps the factor (-1)^m in the function; `omitted` leaves it out. | Optional. Leave it out for the default. |

- **Result:** `A`: a list of `(lmax + 1)(lmax + 2) / 2` values. The value for degree `l` and order `m` is at index `l (l + 1) / 2 + m`.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `x` is outside -1 to 1 or NaN (status 1, `INVALID_INPUT`).
  - `lmax` is above `maxOrder` (status 2, `ORDER_TOO_LARGE`).
  - An option has an unknown value (status 1).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.assocLegendrePSchmidtAll(2, 0.5));
```

```text
Float64Array(6) [
  1.0000000000000002,
  0.5,
  -0.8660254037844385,
  -0.12499999999999996,
  -0.7499999999999999,
  0.6495190528383289
]
```

- **Method:** One run of the recurrence fills the whole table.

### `complexSphericalHarmonic`

- **In plain words:** Tells you the complex spherical harmonic of degree `l` and order `m` at the colatitude `theta` and the azimuth `phi`. Use it for fields on a sphere at one point.

- **Call:** `o.f64.complexSphericalHarmonic(l, m, theta, phi[, options])`. The TypeScript signature is `complexSphericalHarmonic(l: number, m: number, theta: number, phi: number, options?: AssocOptions): Complex`.
  For single precision, call `o.f32.complexSphericalHarmonic(l, m, theta, phi, options)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `l` | `number` | none | the degree | Whole number from 0 to `maxOrder` (1,048,576). |
  | `m` | `number` | none | the order | Whole number from `-l` to `l`. |
  | `theta` | `number` | radians | the colatitude, measured from the pole | From 0 to pi. |
  | `phi` | `number` | radians | the azimuth | Finite number. |
  | `options` | `object` | none | `{ phase: "condonShortley" \| "omitted" }`. The default `condonShortley` keeps the factor (-1)^m in the function; `omitted` leaves it out. | Optional. Leave it out for the default. |

- **Result:** `{ re, im }`: the real and the imaginary part, without a unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `|m|` is above `l`, or `theta` is outside 0 to pi or NaN (status 1, `INVALID_INPUT`).
  - `l` is above `maxOrder` (status 2, `ORDER_TOO_LARGE`).
  - An option has an unknown value (status 1).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.complexSphericalHarmonic(1, 1, 1, 0.5));
```

```text
{ re: -0.2551337003467925, im: -0.1393801757425123 }
```

- **Method:** The normalised associated Legendre function times `e^(i m phi)`.

### `realSphericalHarmonic`

- **In plain words:** Tells you the real spherical harmonic of degree `l` and order `m` at the colatitude `theta` and the azimuth `phi`. Use it when you want real numbers only, for example in a geophysical model.

- **Call:** `o.f64.realSphericalHarmonic(l, m, theta, phi[, options])`. The TypeScript signature is `realSphericalHarmonic(l: number, m: number, theta: number, phi: number, options?: AssocOptions): number`.
  For single precision, call `o.f32.realSphericalHarmonic(l, m, theta, phi, options)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `l` | `number` | none | the degree | Whole number from 0 to `maxOrder` (1,048,576). |
  | `m` | `number` | none | the order | Whole number from `-l` to `l`. |
  | `theta` | `number` | radians | the colatitude, measured from the pole | From 0 to pi. |
  | `phi` | `number` | radians | the azimuth | Finite number. |
  | `options` | `object` | none | `{ phase: "condonShortley" \| "omitted" }`. The default `condonShortley` keeps the factor (-1)^m in the function; `omitted` leaves it out. | Optional. Leave it out for the default. |

- **Result:** `number`: the value, without a unit.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `|m|` is above `l`, or `theta` is outside 0 to pi or NaN (status 1, `INVALID_INPUT`).
  - `l` is above `maxOrder` (status 2, `ORDER_TOO_LARGE`).
  - An option has an unknown value (status 1).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.realSphericalHarmonic(1, 1, 1, 0.5));
```

```text
-0.36081353924886717
```

- **Method:** `sqrt(2)` times the real part (`m > 0`) or the imaginary part (`m < 0`) of the complex harmonic, and the plain harmonic for `m = 0`.

### `zernikeRadial`

- **In plain words:** Tells you the radial part of a Zernike term at the radius `rho`. Use it when you need the profile along the radius only.

- **Call:** `o.f64.zernikeRadial(n, m, rho)`. The TypeScript signature is `zernikeRadial(n: number, m: number, rho: number): number`.
  For single precision, call `o.f32.zernikeRadial(n, m, rho)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the radial order | Whole number from 0 to `maxOrder`; `n - \|m\|` must be even. |
  | `m` | `number` | none | the azimuthal order | Whole number with `\|m\|` at most `n`; `m >= 0` is the cosine term, `m < 0` the sine term. |
  | `rho` | `number` | disc radius | the radius | From 0 to 1. |

- **Result:** `number`: the value; it is 1 at the rim.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `|m|` is above `n`, `n - |m|` is odd, or `rho` is outside 0 to 1 or NaN (status 1, `INVALID_INPUT`).
  - `n` is above `maxOrder` (status 2, `ORDER_TOO_LARGE`).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.zernikeRadial(2, 0, 0.5));
```

```text
-0.5
```

- **Method:** A Jacobi polynomial in `rho^2`, run by the stable three-term recurrence.

### `zernikeRadialWithDerivative`

- **In plain words:** Tells you the radial part of a Zernike term and its slope in `rho`. Use it when you need both.

- **Call:** `o.f64.zernikeRadialWithDerivative(n, m, rho)`. The TypeScript signature is `zernikeRadialWithDerivative(n: number, m: number, rho: number): RadialValue`.
  For single precision, call `o.f32.zernikeRadialWithDerivative(n, m, rho)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the radial order | Whole number from 0 to `maxOrder`; `n - \|m\|` must be even. |
  | `m` | `number` | none | the azimuthal order | Whole number with `\|m\|` at most `n`; `m >= 0` is the cosine term, `m < 0` the sine term. |
  | `rho` | `number` | disc radius | the radius | From 0 to 1. |

- **Result:** `{ value, derivative }`: the value and its slope in `rho`.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `|m|` is above `n`, `n - |m|` is odd, or `rho` is outside 0 to 1 or NaN (status 1, `INVALID_INPUT`).
  - `n` is above `maxOrder` (status 2, `ORDER_TOO_LARGE`).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.zernikeRadialWithDerivative(2, 0, 0.5));
```

```text
{ value: -0.5, derivative: 2 }
```

- **Method:** The recurrence is differentiated.

### `zernike`

- **In plain words:** Tells you the value of a Zernike polynomial at the polar point `rho`, `theta`. Use it to describe one term of a wavefront on a round pupil.

- **Call:** `o.f64.zernike(n, m, rho, theta[, options])`. The TypeScript signature is `zernike(n: number, m: number, rho: number, theta: number, options?: ZernikeOptions): number`.
  For single precision, call `o.f32.zernike(n, m, rho, theta, options)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the radial order | Whole number from 0 to `maxOrder`; `n - \|m\|` must be even. |
  | `m` | `number` | none | the azimuthal order | Whole number with `\|m\|` at most `n`; `m >= 0` is the cosine term, `m < 0` the sine term. |
  | `rho` | `number` | disc radius | the radius | From 0 to 1. |
  | `theta` | `number` | radians | the angle around the disc | Finite number. |
  | `options` | `object` | none | `{ norm }`. `norm: "unit" \| "orthonormal"`. The default `orthonormal` gives each term mean square 1 on the disc; `unit` gives the radial part the value 1 at the rim. | Optional. Leave it out for the default. |

- **Result:** `number`: the value, in the unit of the normalisation.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `|m|` is above `n`, `n - |m|` is odd, or a position is outside the disc or NaN (status 1, `INVALID_INPUT`).
  - `n` is above `maxOrder` (status 2, `ORDER_TOO_LARGE`).
  - An option has an unknown value (status 1).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.zernike(2, 0, 0.5, 0));
console.log(o.f64.zernike(2, 0, 0.5, 0, { norm: "unit" }));
```

```text
-0.8660254037844386
-0.5
```

- **Method:** The radial part times `cos(m theta)` for `m >= 0` or `sin(|m| theta)` for `m < 0`, times the factor of the normalisation.

### `zernikeWithGradient`

- **In plain words:** Tells you the value of a Zernike polynomial at the point `x`, `y` and its slope in `x` and `y`. Use it when you need the gradient of a wavefront term. The slope is finite at the centre.

- **Call:** `o.f64.zernikeWithGradient(n, m, x, y[, options])`. The TypeScript signature is `zernikeWithGradient(n: number, m: number, x: number, y: number, options?: ZernikeOptions): ZernikeGradient`.
  For single precision, call `o.f32.zernikeWithGradient(n, m, x, y, options)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the radial order | Whole number from 0 to `maxOrder`; `n - \|m\|` must be even. |
  | `m` | `number` | none | the azimuthal order | Whole number with `\|m\|` at most `n`; `m >= 0` is the cosine term, `m < 0` the sine term. |
  | `x` | `number` | disc radius | the horizontal position | `x` and `y` together must lie inside the unit disc. |
  | `y` | `number` | disc radius | the vertical position | See `x`. |
  | `options` | `object` | none | `{ norm }`. `norm: "unit" \| "orthonormal"`. The default `orthonormal` gives each term mean square 1 on the disc; `unit` gives the radial part the value 1 at the rim. | Optional. Leave it out for the default. |

- **Result:** `{ value, dx, dy }`: the value and the slopes in `x` and `y`.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `|m|` is above `n`, `n - |m|` is odd, or a position is outside the disc or NaN (status 1, `INVALID_INPUT`).
  - `n` is above `maxOrder` (status 2, `ORDER_TOO_LARGE`).
  - An option has an unknown value (status 1).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.zernikeWithGradient(2, 2, 0.3, 0.4));
```

```text
{
  value: -0.17146428199482253,
  dx: 1.4696938456699067,
  dy: -1.9595917942265424
}
```

- **Method:** The term is the real or imaginary part of `(x + i y)^|m|` times a polynomial in `x^2 + y^2`, so the gradient is a polynomial.

### `zernikeWavefront`

- **In plain words:** Tells you the sum of Zernike terms, each times its coefficient, at the polar point `rho`, `theta`. Use it to evaluate a measured or fitted wavefront.

- **Call:** `o.f64.zernikeWavefront(coeffs, rho, theta[, options])`. The TypeScript signature is `zernikeWavefront(coeffs: ArrayLike<number>, rho: number, theta: number, options?: WavefrontOptions): number`.
  For single precision, call `o.f32.zernikeWavefront(coeffs, rho, theta, options)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `ArrayLike<number>` | your wavefront unit | one coefficient per Zernike term, in the numbering of `options.order` | At least 1 and at most 1,048,577 entries. |
  | `rho` | `number` | disc radius | the radius | From 0 to 1. |
  | `theta` | `number` | radians | the angle around the disc | Finite number. |
  | `options` | `object` | none | `{ order, norm }`. `order: "osa" \| "noll"` says how the coefficients are numbered (default `osa`: coefficient `i` is OSA index `i`; `noll`: coefficient `i` is Noll index `i + 1`). `norm: "unit" \| "orthonormal"`. The default `orthonormal` gives each term mean square 1 on the disc; `unit` gives the radial part the value 1 at the rim. | Optional. Leave it out for the default. |

- **Result:** `number`: the wavefront, in the unit of the coefficients.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `coeffs` is empty (status 4, `EMPTY_SLICE`).
  - A position is outside the disc or NaN, or a coefficient is not finite (status 1, `INVALID_INPUT`).
  - `coeffs` has more terms than `maxOrder` allows (status 2, `ORDER_TOO_LARGE`).
  - An option has an unknown value (status 1).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.zernikeWavefront([0, 0.5, -0.25, 0.1], 0.5, 1));
```

```text
0.34134278394062945
```

- **Method:** The sum of the terms, each from the Zernike polynomial of its index.

### `zernikeWavefrontWithGradient`

- **In plain words:** Tells you the wavefront at the point `x`, `y` and its slope in `x` and `y`. Use it to find the tilt of a wavefront at a point.

- **Call:** `o.f64.zernikeWavefrontWithGradient(coeffs, x, y[, options])`. The TypeScript signature is `zernikeWavefrontWithGradient(coeffs: ArrayLike<number>, x: number, y: number, options?: WavefrontOptions): ZernikeGradient`.
  For single precision, call `o.f32.zernikeWavefrontWithGradient(coeffs, x, y, options)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `ArrayLike<number>` | your wavefront unit | one coefficient per Zernike term, in the numbering of `options.order` | At least 1 and at most 1,048,577 entries. |
  | `x` | `number` | disc radius | the horizontal position | `x` and `y` together must lie inside the unit disc. |
  | `y` | `number` | disc radius | the vertical position | See `x`. |
  | `options` | `object` | none | `{ order, norm }`. `order: "osa" \| "noll"` says how the coefficients are numbered (default `osa`: coefficient `i` is OSA index `i`; `noll`: coefficient `i` is Noll index `i + 1`). `norm: "unit" \| "orthonormal"`. The default `orthonormal` gives each term mean square 1 on the disc; `unit` gives the radial part the value 1 at the rim. | Optional. Leave it out for the default. |

- **Result:** `{ value, dx, dy }`: the wavefront and its slopes, in the unit of the coefficients per disc radius.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `coeffs` is empty (status 4, `EMPTY_SLICE`).
  - A position is outside the disc or NaN, or a coefficient is not finite (status 1, `INVALID_INPUT`).
  - `coeffs` has more terms than `maxOrder` allows (status 2, `ORDER_TOO_LARGE`).
  - An option has an unknown value (status 1).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.zernikeWavefrontWithGradient([0, 0.5, -0.25, 0.1], 0.3, 0.4));
```

```text
{
  value: 0.30878775382679624,
  dx: -0.3040408205773457,
  dy: 1.1469693845669906
}
```

- **Method:** The sum of the term gradients.

### `zernikeFit`

- **In plain words:** Finds the Zernike coefficients that fit measured wavefront values at points on the disc, by least squares. Use it to turn a measured map into coefficients.

- **Call:** `o.f64.zernikeFit(xs, ys, values, ncoeffs[, options])`. The TypeScript signature is `zernikeFit(xs: ArrayLike<number>, ys: ArrayLike<number>, values: ArrayLike<number>, ncoeffs: number, options?: WavefrontOptions): A`.
  For single precision, call `o.f32.zernikeFit(xs, ys, values, ncoeffs, options)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xs` | `ArrayLike<number>` | disc radius | the horizontal positions of the points | At least `ncoeffs` points, all inside the unit disc. |
  | `ys` | `ArrayLike<number>` | disc radius | the vertical positions | Same length as `xs`. |
  | `values` | `ArrayLike<number>` | your wavefront unit | the measured values | Same length as `xs`. |
  | `ncoeffs` | `number` | none | how many coefficients to find | Whole number, at least 1. |
  | `options` | `object` | none | `{ order, norm }`. `order: "osa" \| "noll"` says how the coefficients are numbered (default `osa`: coefficient `i` is OSA index `i`; `noll`: coefficient `i` is Noll index `i + 1`). `norm: "unit" \| "orthonormal"`. The default `orthonormal` gives each term mean square 1 on the disc; `unit` gives the radial part the value 1 at the rim. | Optional. Leave it out for the default. |

- **Result:** `A`: `ncoeffs` coefficients, in the unit of `values`.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `xs`, `ys` and `values` differ in length (status 3, `LENGTH_MISMATCH`).
  - There are fewer points than coefficients, the points do not fix the coefficients, or a point is outside the disc (status 1, `INVALID_INPUT`).
  - `ncoeffs` is 0 or there are no points (status 4, `EMPTY_SLICE`).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
const xs = [-0.5, 0, 0.5, 0, 0.3, -0.3, 0.6, 0.1];
const ys = [0, 0.5, 0, -0.5, 0.3, -0.3, -0.2, 0.7];
const wave = [0, 0.5, -0.25];
const values = xs.map((x, i) => o.f64.zernikeWavefront(wave, Math.hypot(x, ys[i]), Math.atan2(ys[i], x)));
console.log(o.f64.zernikeFit(xs, ys, values, 3));
```

```text
Float64Array(3) [ 0, 0.5, -0.25 ]
```

- **Method:** A QR factorisation built by one Givens rotation for each point.

### `zernikeFitWorkLen`

- **In plain words:** Tells you how much working memory the fit needs for a number of coefficients. The JavaScript call allocates it for you; this is for people who check sizes.

- **Call:** `o.f64.zernikeFitWorkLen(ncoeffs)`. The TypeScript signature is `zernikeFitWorkLen(ncoeffs: number): number`.
  For single precision, call `o.f32.zernikeFitWorkLen(ncoeffs)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ncoeffs` | `number` | none | how many coefficients | Whole number from 0 to 4,294,967,295. |

- **Result:** `number`: `(ncoeffs + 1)^2`.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `ncoeffs` is not a whole number of the allowed size (status 1, `INVALID_INPUT`).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.zernikeFitWorkLen(3));
```

```text
16
```

- **Method:** A formula.

### `zernikeRms`

- **In plain words:** Tells you the root-mean-square size of a wavefront from its coefficients, with the piston term (the flat offset) left out. Use it as one number for the quality of a wavefront.

- **Call:** `o.f64.zernikeRms(coeffs[, options])`. The TypeScript signature is `zernikeRms(coeffs: ArrayLike<number>, options?: WavefrontOptions): number`.
  For single precision, call `o.f32.zernikeRms(coeffs, options)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `ArrayLike<number>` | your wavefront unit | one coefficient per Zernike term, in the numbering of `options.order` | At least 1 and at most 1,048,577 entries. |
  | `options` | `object` | none | `{ order, norm }`. `order: "osa" \| "noll"` says how the coefficients are numbered (default `osa`: coefficient `i` is OSA index `i`; `noll`: coefficient `i` is Noll index `i + 1`). `norm: "unit" \| "orthonormal"`. The default `orthonormal` gives each term mean square 1 on the disc; `unit` gives the radial part the value 1 at the rim. | Optional. Leave it out for the default. |

- **Result:** `number`: the rms value, in the unit of the coefficients.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `coeffs` is empty (status 4, `EMPTY_SLICE`).
  - A coefficient is not finite (status 1, `INVALID_INPUT`).
  - An option has an unknown value (status 1).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.zernikeRms([0.3, 0.5, -0.25, 0.1]));
```

```text
0.5678908345800273
```

- **Method:** The square root of the sum of the squared coefficients, each weighted by the mean square of its term.

### `zernikeRmsTotal`

- **In plain words:** Tells you the root-mean-square size of a wavefront from its coefficients, with the piston term kept. Use it as one number for the quality of a wavefront.

- **Call:** `o.f64.zernikeRmsTotal(coeffs[, options])`. The TypeScript signature is `zernikeRmsTotal(coeffs: ArrayLike<number>, options?: WavefrontOptions): number`.
  For single precision, call `o.f32.zernikeRmsTotal(coeffs, options)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `ArrayLike<number>` | your wavefront unit | one coefficient per Zernike term, in the numbering of `options.order` | At least 1 and at most 1,048,577 entries. |
  | `options` | `object` | none | `{ order, norm }`. `order: "osa" \| "noll"` says how the coefficients are numbered (default `osa`: coefficient `i` is OSA index `i`; `noll`: coefficient `i` is Noll index `i + 1`). `norm: "unit" \| "orthonormal"`. The default `orthonormal` gives each term mean square 1 on the disc; `unit` gives the radial part the value 1 at the rim. | Optional. Leave it out for the default. |

- **Result:** `number`: the rms value, in the unit of the coefficients.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `coeffs` is empty (status 4, `EMPTY_SLICE`).
  - A coefficient is not finite (status 1, `INVALID_INPUT`).
  - An option has an unknown value (status 1).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.zernikeRmsTotal([0.3, 0.5, -0.25, 0.1]));
```

```text
0.6422616289332564
```

- **Method:** The square root of the sum of the squared coefficients, each weighted by the mean square of its term.

### `zernikeOsaToNm`

- **In plain words:** Turns an OSA/ANSI term index into its orders `n` and `m`. Use it to read a list of coefficients.

- **Call:** `o.f64.zernikeOsaToNm(j)`. The TypeScript signature is `zernikeOsaToNm(j: number): RadialOrders`.
  For single precision, call `o.f32.zernikeOsaToNm(j)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `j` | `number` | none | the index | Whole number, at least 0 (OSA) or at least 1 (Noll). |

- **Result:** `{ n, m }`: the radial and the azimuthal order.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `j` is not a whole number (status 1, `INVALID_INPUT`).
  - `j` is too large (status 2, `ORDER_TOO_LARGE`).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.zernikeOsaToNm(4));
```

```text
{ n: 2, m: 0 }
```

- **Method:** `j = (n (n + 2) + m) / 2`, solved for `n` and `m`.

### `zernikeNollToNm`

- **In plain words:** Turns a Noll term index (from 1) into its orders `n` and `m`. Use it to read a list of coefficients from optics software.

- **Call:** `o.f64.zernikeNollToNm(j)`. The TypeScript signature is `zernikeNollToNm(j: number): RadialOrders`.
  For single precision, call `o.f32.zernikeNollToNm(j)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `j` | `number` | none | the index | Whole number, at least 0 (OSA) or at least 1 (Noll). |

- **Result:** `{ n, m }`: the radial and the azimuthal order.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `j` is 0 or not a whole number (status 1, `INVALID_INPUT`).
  - `j` is too large (status 2, `ORDER_TOO_LARGE`).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.zernikeNollToNm(4));
```

```text
{ n: 2, m: 0 }
```

- **Method:** Blocks of `n + 1` indices; inside a block by `|m|`, with the cosine term at the even index.

### `zernikeNmToOsa`

- **In plain words:** Turns the orders `n` and `m` into the OSA/ANSI term index. Use it to place a term in a list of coefficients.

- **Call:** `o.f64.zernikeNmToOsa(n, m)`. The TypeScript signature is `zernikeNmToOsa(n: number, m: number): number`.
  For single precision, call `o.f32.zernikeNmToOsa(n, m)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the radial order | Whole number. |
  | `m` | `number` | none | the azimuthal order | Whole number with `\|m\|` at most `n` and `n - \|m\|` even. |

- **Result:** `number`: the OSA index, from 0.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `|m|` is above `n`, or `n - |m|` is odd (status 1, `INVALID_INPUT`).
  - `n` is too large (status 2, `ORDER_TOO_LARGE`).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.zernikeNmToOsa(2, 0));
```

```text
4
```

- **Method:** `j = (n (n + 2) + m) / 2`.

### `zernikeNmToNoll`

- **In plain words:** Turns the orders `n` and `m` into the Noll term index. Use it to place a term in a list from optics software.

- **Call:** `o.f64.zernikeNmToNoll(n, m)`. The TypeScript signature is `zernikeNmToNoll(n: number, m: number): number`.
  For single precision, call `o.f32.zernikeNmToNoll(n, m)`. It takes the same arguments and returns `Float32Array` where `f64` returns `Float64Array`. A `number` result is a JavaScript number that holds an `f32` value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | the radial order | Whole number. |
  | `m` | `number` | none | the azimuthal order | Whole number with `\|m\|` at most `n` and `n - \|m\|` even. |

- **Result:** `number`: the Noll index, from 1.
- **Errors:**

  The call throws `OrthopolyError` when:

  - `|m|` is above `n`, or `n - |m|` is odd (status 1, `INVALID_INPUT`).
  - `n` is too large (status 2, `ORDER_TOO_LARGE`).

  To correct the error, change the argument that the `input` field names to a value inside its limits, then call again.

- **Example:**

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(o.f64.zernikeNmToNoll(2, 0));
```

```text
4
```

- **Method:** The inverse of the Noll rule.

## Errors

A failed call throws `OrthopolyError`, a subclass of `Error`. Its fields are:

- `status`: the number of the status (see the table).
- `code`: the status name in lowercase, for example `invalid_input`.
- `input`: the name of the input that failed.
- `reason`: a short text with the cause.
- `value`: the value that failed, when it is a number.
- `limit`: the limit or the expected length, when there is one.

| Status | Value | Cause |
|---|---|---|
| `OK` | 0 | No error. |
| `INVALID_INPUT` | 1 | An input is NaN, infinite or outside its allowed range. |
| `ORDER_TOO_LARGE` | 2 | An order or a count is above the largest order. |
| `LENGTH_MISMATCH` | 3 | Two arrays must have the same length and do not. |
| `EMPTY_SLICE` | 4 | An array has no entry. |
| `NO_CONVERGENCE` | 5 | The method did not converge. |
| `NULL_POINTER` | 6 | The module got an empty address. |
| `PANIC` | 7 | The core stopped on an internal fault. |
| `UNKNOWN_ERROR` | 8 | An error with no other name. |
| `UNKNOWN_FAMILY` | 9 | The family is not known. |
| `UNKNOWN_ROUTINE` | 100 | The routine is not known. |

`STATUS` maps these names to the numbers. Two other errors can occur. A failed memory allocation throws `RangeError`. A Rust panic is a `WebAssembly.RuntimeError`.

## Number types

Plain calls take JavaScript numbers. Orders, indices and counts stay integers. The existing
`f64` and `f32` interfaces keep their results and array types.

Both interfaces also offer names ending in `F32` and `Ratio`, as listed in the shared
[number-form table](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/number-forms.tsv). `F32` rounds each real input with
`Math.fround`, evaluates in double precision, and rounds each real result to single
precision. Lists return `Float32Array`. A finite input or result above the single
precision range is an error.

`Ratio` takes each real input as a `bigint` or `{ num, den }` with bigint parts.
One call can mix these forms. Lists can contain them too. Each integer and ratio part
must fit a signed 64-bit integer, from −9223372036854775808 to 9223372036854775807.
A zero denominator is an error. Integers that cannot be represented exactly as a
JavaScript number are refused, including `9007199254740993n` (2^53 + 1). Ratios are
rounded once to double precision. All current ratio forms in the table are rounded,
so their results are numbers (or the plain result structure), including on `f32`.
An exact ratio result would have bigint `num` and `den` parts; the current table has none.

```js
import { load } from "@ricemath/orthopoly";
const o = await load();
console.log(o.f64.legendrePF32(1, 0.1));
console.log(o.f64.legendrePRatio(1, 1n));
console.log(o.f64.legendrePRatio(1, { num: 1n, den: 2n }));
```

```text
0.10000000149011612
1
0.5
```

Forms marked `-` in the table are absent. This includes ratio forms for the `All`
functions, quadrature rules, recurrence coefficients and tables, `stieltjes`,
`lanczos`, and `zernikeFit`: the table provides no ratio form for their output buffers
or family structures. Index conversions and `zernikeFitWorkLen` have no real-number
forms. The Rust functions `eval_batch`, `chebyshev_series_batch` and
`legendre_series_batch` have no JavaScript binding: the current wasm ABI has no
batch entry point or caller-provided batch output buffer. Call the scalar or series
binding for each item. JavaScript converts supported lists before calling the
existing binding; these forms add no allocation to the Rust numerical library.
Use one module instance for one thread.

## Measured inputs (uncertainty)

This section is separate from the plain calls above. You do not need it to use the package.

The nine value functions and the nine `WithDerivative` functions also accept a measured input. A measured input is a record `{ value, stdDev }`. You can mix records and plain numbers in the original argument order. The order `n` stays a plain number. The call returns `value`, `stdDev` and `gradient` (one partial derivative for each input, in argument order).

Side by side, with the same name:

```js
const plain = o.f64.legendreP(3, 0.3);                             // number
const measured = o.f64.legendreP(3, { value: 0.3, stdDev: 0.01 }); // { value, stdDev, gradient, warnings }
// measured.value is bit for bit equal to plain.
```

- A plain call is unchanged: the signatures, the types, the errors and the result bits are the same. The wrapper looks for records only when an argument is not a number.
- The inputs are independent. The call assumes that the errors of the inputs have no correlation.
- A `stdDev` of zero is exact. A call with only exact inputs returns `stdDev` 0.
- For correlated inputs, use the gradient with your own covariance matrix C: the variance of the result is gᵀ C g, where g is `gradient`.
- A `WithDerivative` call returns an array of two results (the value and the derivative). Its `unavailable` field lists each output that is `null`, with the reason. The other output is kept. A call with no output left throws.
- If the interval of two standard deviations leaves the valid range of an input, or is near a corner of the function, the result is complete and `warnings` has an entry with the kind `near_limit` and the name of the input. The wrapper also calls `console.warn`.
- A negative, infinite or NaN `stdDev` throws `OrthopolyError` with `input` equal to `std_dev`. An object that has a `gradient` field (a result of another uncertainty library) throws, because its correlations would be lost. An invalid nominal value throws the plain error.

## Accuracy

The repository has a report of measured errors for each function. It compares each result with a value from a high-precision calculation. The error is in units of `eps` times the size of the value: `eps` is the spacing of numbers of the type, and the size is the magnitude of the terms that make the value.
- Largest error for the value, type `f64`: NaN. For the slope: NaN.
- Largest error for the value, type `f32`: NaN. For the slope: NaN.

The report covers all 45 functions for both types. The measured cases are not a promise for each accepted input. The JavaScript results are bit for bit equal to the results of the Rust core on the inputs that were replayed.

Measured inputs use the same function names, as described above, so the separate C names have no JavaScript function.

Not in this language: chebyshev_t_u, chebyshev_t_propagate, chebyshev_t_with_derivative_u, chebyshev_t_with_derivative_propagate, chebyshev_u_with_derivative_u, chebyshev_u_with_derivative_propagate, gegenbauer_c_u, gegenbauer_c_propagate, gegenbauer_c_with_derivative_u, gegenbauer_c_with_derivative_propagate, hermite_h_u, hermite_h_propagate, hermite_h_with_derivative_u, hermite_h_with_derivative_propagate, hermite_he_u, hermite_he_propagate, hermite_he_with_derivative_u, hermite_he_with_derivative_propagate, jacobi_p_u, jacobi_p_propagate, jacobi_p_with_derivative_u, jacobi_p_with_derivative_propagate, laguerre_l_u, laguerre_l_propagate, laguerre_l_with_derivative_u, laguerre_l_with_derivative_propagate, gen_laguerre_l_u, gen_laguerre_l_propagate, gen_laguerre_l_with_derivative_u, gen_laguerre_l_with_derivative_propagate, legendre_p_u, legendre_p_propagate, legendre_p_with_derivative_u, legendre_p_with_derivative_propagate

## Release notes

**0.1.1 (2026-12-11)**

- First JavaScript and TypeScript release: the package `@ricemath/orthopoly` on npm. It runs the Rust core as WebAssembly, so it gives the same results as the Rust crate.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-orthopoly/blob/main/CHANGELOG.md).

## Help

If a call fails or a result looks wrong, [open an issue](https://github.com/ricemath/ricemath-orthopoly/issues).

## Technical notes

This part is for people who build or change the package.

- The package has three files: `orthopoly.js` (the wrapper), `orthopoly.wasm` (the module) and `orthopoly.d.ts` (the types). The wrapper copies arrays into the memory of the module and copies the results out. The numerical routines run in WebAssembly; number-form inputs are converted in JavaScript.
- The full description of the module interface, the build and the tests is in https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/wasm.md
- This page is built by `wasm/tests/build_readme.mjs`. The tool takes the plain words, the limits and the method of each function from `docs/pages/functions.md`, the types from `orthopoly.d.ts`, and the output of each example from a real run.
- The test `wasm/tests/readme.mjs` runs each example of this page and compares its output with the block after it. It also checks that each function of the type declarations has a section.
- The replay test `wasm/tests/replay.mjs` compares the results bit for bit with the Rust core on the fixture inputs.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
