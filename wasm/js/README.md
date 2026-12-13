# @ricemath/orthopoly, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#vb)

This library does two jobs with special families of curves called orthogonal polynomials. First, it gives you the values of those curves at any point. Second, it gives you short lists of points and factors, called Gauss rules, to find the area under a curve. Engineers, scientists and data analysts use it when they must integrate or fit a smooth curve and do not want to compute it at thousands of points. For example, suppose each computation of your curve takes a long time. A Gauss rule with 5 points lets you compute the curve only 5 times, multiply each result by its factor and add them. For a smooth curve, the sum is very close to the true area. The library works on small devices, makes no memory requests and gives the same result on every platform.

In this package, every number comes from one WebAssembly file, `orthopoly.wasm`. WebAssembly is a compact program format that Node and browsers can run. The JavaScript code only passes values to the module and back. The package has type declarations for TypeScript.

## Install

```sh
npm install @ricemath/orthopoly
```

- Version 0.1.1 is on npm today.
- Use Node 22 or later, or a browser that runs WebAssembly.
- The package is an ES module only. Use `import`, not `require`.
- The import line is `import { load } from "@ricemath/orthopoly";`.
- `load()` gives you an object `o`. Use `o.f64` for double precision and `o.f32` for single precision.

## Quick start

Run this program in Node. It gets two results from the same module:

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
console.log(`P_3(0.5) = ${o.f64.legendreP(3, 0.5).toPrecision(15)}`);
const rule = o.f64.gaussLegendre(3);
console.log(rule.nodes[2].toPrecision(15), rule.weights[0].toPrecision(15));
```

Output:

```text
P_3(0.5) = -0.437500000000000
0.774596669241483 0.555555555555555
```

This program shows an error. The call has a wrong input, so it throws `OrthopolyError`:

```js
import { load } from "@ricemath/orthopoly";

const o = await load();
try {
  o.f64.gegenbauerC(3, 0, 0.5);
} catch (error) {
  console.log(`status = ${error.status}, code = ${error.code}, input = ${error.input}`);
}
```

Output:

```text
status = 1, code = invalid_input, input = lambda
```

### In the browser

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

`load()` returns `{ version, maxOrder, exports, f64, f32 }`. The objects `f64` and `f32` have the same members. `maxOrder` is 1,048,576. The file `orthopoly.d.ts` declares all of them. The package also exports `STATUS`, `OrthopolyError` and `WASM_FILE`.

Each example below uses the object `o` from `await load()`. Each output block is the real output of the example.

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

### `legendreP`

- **In plain words:** Tells you the value of the Legendre polynomial of order `n` at the point `x`. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.

- **Call:** `o.f64.legendreP(n, x)`. `o.f32.legendreP(n, x)` takes the same inputs, rounds them to `f32` and gives a number that is an `f32` value.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The order of the polynomial. | Whole number, 0 to 1,048,576 (`maxOrder`). |
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |

- **Result:** `number`. The value of the polynomial. It has no unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - `n` is negative or not a whole number. The code is `invalid_input`. Give a whole number from 0 up.
  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.

- **Example:**

```js
console.log(o.f64.legendreP(3, 0.5).toPrecision(15));
console.log(o.f32.legendreP(3, 0.5).toPrecision(9));
```

Output:

```text
-0.437500000000000
-0.437500000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `legendrePWithDerivative`

- **In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `o.f64.legendrePWithDerivative(n, x)`. `o.f32.legendrePWithDerivative(n, x)` takes the same inputs and gives a pair of `f32` values.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The order of the polynomial. | Whole number, 0 to 1,048,576 (`maxOrder`). |
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |

- **Result:** `[number, number]`. The value of the polynomial, then its derivative (its slope). Neither has a unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - `n` is negative or not a whole number. The code is `invalid_input`. Give a whole number from 0 up.
  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.

- **Example:**

```js
console.log(o.f64.legendrePWithDerivative(3, 0.5).map((v) => v.toPrecision(15)));
console.log(o.f32.legendrePWithDerivative(3, 0.5).map((v) => v.toPrecision(9)));
```

Output:

```text
[ '-0.437500000000000', '0.375000000000000' ]
[ '-0.437500000', '0.374999940' ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `legendrePAll`

- **In plain words:** Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `o.f64.legendrePAll(x, count)`. `o.f32.legendrePAll(x, count)` takes the same inputs and gives a `Float32Array`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |
| `count` | `number` | none | The number of orders. The result holds orders 0 to `count - 1`. | Whole number, 1 to 1,048,577. |

- **Result:** `Float64Array` of length `count`. Entry `k` is the value for order `k`. It has no unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.
  - `count` is 0. The code is `empty_slice`. Give a `count` of 1 or more.
  - `count` is above 1,048,577. The code is `order_too_large`. Use a smaller `count`.

- **Example:**

```js
console.log(Array.from(o.f64.legendrePAll(0.5, 4), (v) => v.toPrecision(10)));
console.log(Array.from(o.f32.legendrePAll(0.5, 4), (v) => v.toPrecision(7)));
```

Output:

```text
[ '1.000000000', '0.5000000000', '-0.1250000000', '-0.4375000000' ]
[ '1.000000', '0.5000000', '-0.1250000', '-0.4375000' ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshevT`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

- **Call:** `o.f64.chebyshevT(n, x)`. `o.f32.chebyshevT(n, x)` takes the same inputs, rounds them to `f32` and gives a number that is an `f32` value.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The order of the polynomial. | Whole number, 0 to 1,048,576 (`maxOrder`). |
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |

- **Result:** `number`. The value of the polynomial. It has no unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - `n` is negative or not a whole number. The code is `invalid_input`. Give a whole number from 0 up.
  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.

- **Example:**

```js
console.log(o.f64.chebyshevT(3, 0.5).toPrecision(15));
console.log(o.f32.chebyshevT(3, 0.5).toPrecision(9));
```

Output:

```text
-1.00000000000000
-1.00000000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshevTWithDerivative`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `o.f64.chebyshevTWithDerivative(n, x)`. `o.f32.chebyshevTWithDerivative(n, x)` takes the same inputs and gives a pair of `f32` values.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The order of the polynomial. | Whole number, 0 to 1,048,576 (`maxOrder`). |
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |

- **Result:** `[number, number]`. The value of the polynomial, then its derivative (its slope). Neither has a unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - `n` is negative or not a whole number. The code is `invalid_input`. Give a whole number from 0 up.
  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.

- **Example:**

```js
console.log(o.f64.chebyshevTWithDerivative(3, 0.5).map((v) => v.toPrecision(15)));
console.log(o.f32.chebyshevTWithDerivative(3, 0.5).map((v) => v.toPrecision(9)));
```

Output:

```text
[ '-1.00000000000000', '0.00000000000000' ]
[ '-1.00000000', '0.00000000' ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshevTAll`

- **In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `o.f64.chebyshevTAll(x, count)`. `o.f32.chebyshevTAll(x, count)` takes the same inputs and gives a `Float32Array`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |
| `count` | `number` | none | The number of orders. The result holds orders 0 to `count - 1`. | Whole number, 1 to 1,048,577. |

- **Result:** `Float64Array` of length `count`. Entry `k` is the value for order `k`. It has no unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.
  - `count` is 0. The code is `empty_slice`. Give a `count` of 1 or more.
  - `count` is above 1,048,577. The code is `order_too_large`. Use a smaller `count`.

- **Example:**

```js
console.log(Array.from(o.f64.chebyshevTAll(0.5, 4), (v) => v.toPrecision(10)));
console.log(Array.from(o.f32.chebyshevTAll(0.5, 4), (v) => v.toPrecision(7)));
```

Output:

```text
[ '1.000000000', '0.5000000000', '-0.5000000000', '-1.000000000' ]
[ '1.000000', '0.5000000', '-0.5000000', '-1.000000' ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshevU`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

- **Call:** `o.f64.chebyshevU(n, x)`. `o.f32.chebyshevU(n, x)` takes the same inputs, rounds them to `f32` and gives a number that is an `f32` value.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The order of the polynomial. | Whole number, 0 to 1,048,576 (`maxOrder`). |
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |

- **Result:** `number`. The value of the polynomial. It has no unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - `n` is negative or not a whole number. The code is `invalid_input`. Give a whole number from 0 up.
  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.

- **Example:**

```js
console.log(o.f64.chebyshevU(3, 0.5).toPrecision(15));
console.log(o.f32.chebyshevU(3, 0.5).toPrecision(9));
```

Output:

```text
-1.00000000000000
-1.00000000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshevUWithDerivative`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `o.f64.chebyshevUWithDerivative(n, x)`. `o.f32.chebyshevUWithDerivative(n, x)` takes the same inputs and gives a pair of `f32` values.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The order of the polynomial. | Whole number, 0 to 1,048,576 (`maxOrder`). |
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |

- **Result:** `[number, number]`. The value of the polynomial, then its derivative (its slope). Neither has a unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - `n` is negative or not a whole number. The code is `invalid_input`. Give a whole number from 0 up.
  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.

- **Example:**

```js
console.log(o.f64.chebyshevUWithDerivative(3, 0.5).map((v) => v.toPrecision(15)));
console.log(o.f32.chebyshevUWithDerivative(3, 0.5).map((v) => v.toPrecision(9)));
```

Output:

```text
[ '-1.00000000000000', '2.00000000000000' ]
[ '-1.00000000', '2.00000000' ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshevUAll`

- **In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `o.f64.chebyshevUAll(x, count)`. `o.f32.chebyshevUAll(x, count)` takes the same inputs and gives a `Float32Array`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |
| `count` | `number` | none | The number of orders. The result holds orders 0 to `count - 1`. | Whole number, 1 to 1,048,577. |

- **Result:** `Float64Array` of length `count`. Entry `k` is the value for order `k`. It has no unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.
  - `count` is 0. The code is `empty_slice`. Give a `count` of 1 or more.
  - `count` is above 1,048,577. The code is `order_too_large`. Use a smaller `count`.

- **Example:**

```js
console.log(Array.from(o.f64.chebyshevUAll(0.5, 4), (v) => v.toPrecision(10)));
console.log(Array.from(o.f32.chebyshevUAll(0.5, 4), (v) => v.toPrecision(7)));
```

Output:

```text
[ '1.000000000', '1.000000000', '0.000000000', '-1.000000000' ]
[ '1.000000', '1.000000', '0.000000', '-1.000000' ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermiteH`

- **In plain words:** Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

- **Call:** `o.f64.hermiteH(n, x)`. `o.f32.hermiteH(n, x)` takes the same inputs, rounds them to `f32` and gives a number that is an `f32` value.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The order of the polynomial. | Whole number, 0 to 1,048,576 (`maxOrder`). |
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |

- **Result:** `number`. The value of the polynomial. It has no unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - `n` is negative or not a whole number. The code is `invalid_input`. Give a whole number from 0 up.
  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.

- **Example:**

```js
console.log(o.f64.hermiteH(3, 0.5).toPrecision(15));
console.log(o.f32.hermiteH(3, 0.5).toPrecision(9));
```

Output:

```text
-5.00000000000000
-5.00000000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermiteHWithDerivative`

- **In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `o.f64.hermiteHWithDerivative(n, x)`. `o.f32.hermiteHWithDerivative(n, x)` takes the same inputs and gives a pair of `f32` values.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The order of the polynomial. | Whole number, 0 to 1,048,576 (`maxOrder`). |
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |

- **Result:** `[number, number]`. The value of the polynomial, then its derivative (its slope). Neither has a unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - `n` is negative or not a whole number. The code is `invalid_input`. Give a whole number from 0 up.
  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.

- **Example:**

```js
console.log(o.f64.hermiteHWithDerivative(3, 0.5).map((v) => v.toPrecision(15)));
console.log(o.f32.hermiteHWithDerivative(3, 0.5).map((v) => v.toPrecision(9)));
```

Output:

```text
[ '-5.00000000000000', '-6.00000000000000' ]
[ '-5.00000000', '-6.00000000' ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermiteHAll`

- **In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `o.f64.hermiteHAll(x, count)`. `o.f32.hermiteHAll(x, count)` takes the same inputs and gives a `Float32Array`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |
| `count` | `number` | none | The number of orders. The result holds orders 0 to `count - 1`. | Whole number, 1 to 1,048,577. |

- **Result:** `Float64Array` of length `count`. Entry `k` is the value for order `k`. It has no unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.
  - `count` is 0. The code is `empty_slice`. Give a `count` of 1 or more.
  - `count` is above 1,048,577. The code is `order_too_large`. Use a smaller `count`.

- **Example:**

```js
console.log(Array.from(o.f64.hermiteHAll(0.5, 4), (v) => v.toPrecision(10)));
console.log(Array.from(o.f32.hermiteHAll(0.5, 4), (v) => v.toPrecision(7)));
```

Output:

```text
[ '1.000000000', '1.000000000', '-1.000000000', '-5.000000000' ]
[ '1.000000', '1.000000', '-1.000000', '-5.000000' ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermiteHe`

- **In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems with the bell curve of statistics.

- **Call:** `o.f64.hermiteHe(n, x)`. `o.f32.hermiteHe(n, x)` takes the same inputs, rounds them to `f32` and gives a number that is an `f32` value.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The order of the polynomial. | Whole number, 0 to 1,048,576 (`maxOrder`). |
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |

- **Result:** `number`. The value of the polynomial. It has no unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - `n` is negative or not a whole number. The code is `invalid_input`. Give a whole number from 0 up.
  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.

- **Example:**

```js
console.log(o.f64.hermiteHe(3, 0.5).toPrecision(15));
console.log(o.f32.hermiteHe(3, 0.5).toPrecision(9));
```

Output:

```text
-1.37500000000000
-1.37500000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermiteHeWithDerivative`

- **In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `o.f64.hermiteHeWithDerivative(n, x)`. `o.f32.hermiteHeWithDerivative(n, x)` takes the same inputs and gives a pair of `f32` values.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The order of the polynomial. | Whole number, 0 to 1,048,576 (`maxOrder`). |
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |

- **Result:** `[number, number]`. The value of the polynomial, then its derivative (its slope). Neither has a unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - `n` is negative or not a whole number. The code is `invalid_input`. Give a whole number from 0 up.
  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.

- **Example:**

```js
console.log(o.f64.hermiteHeWithDerivative(3, 0.5).map((v) => v.toPrecision(15)));
console.log(o.f32.hermiteHeWithDerivative(3, 0.5).map((v) => v.toPrecision(9)));
```

Output:

```text
[ '-1.37500000000000', '-2.25000000000000' ]
[ '-1.37500000', '-2.25000000' ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermiteHeAll`

- **In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `o.f64.hermiteHeAll(x, count)`. `o.f32.hermiteHeAll(x, count)` takes the same inputs and gives a `Float32Array`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |
| `count` | `number` | none | The number of orders. The result holds orders 0 to `count - 1`. | Whole number, 1 to 1,048,577. |

- **Result:** `Float64Array` of length `count`. Entry `k` is the value for order `k`. It has no unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.
  - `count` is 0. The code is `empty_slice`. Give a `count` of 1 or more.
  - `count` is above 1,048,577. The code is `order_too_large`. Use a smaller `count`.

- **Example:**

```js
console.log(Array.from(o.f64.hermiteHeAll(0.5, 4), (v) => v.toPrecision(10)));
console.log(Array.from(o.f32.hermiteHeAll(0.5, 4), (v) => v.toPrecision(7)));
```

Output:

```text
[ '1.000000000', '0.5000000000', '-0.7500000000', '-1.375000000' ]
[ '1.000000', '0.5000000', '-0.7500000', '-1.375000' ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `laguerreL`

- **In plain words:** Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

- **Call:** `o.f64.laguerreL(n, x)`. `o.f32.laguerreL(n, x)` takes the same inputs, rounds them to `f32` and gives a number that is an `f32` value.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The order of the polynomial. | Whole number, 0 to 1,048,576 (`maxOrder`). |
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |

- **Result:** `number`. The value of the polynomial. It has no unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - `n` is negative or not a whole number. The code is `invalid_input`. Give a whole number from 0 up.
  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.

- **Example:**

```js
console.log(o.f64.laguerreL(3, 0.5).toPrecision(15));
console.log(o.f32.laguerreL(3, 0.5).toPrecision(9));
```

Output:

```text
-0.145833333333333
-0.145833343
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `laguerreLWithDerivative`

- **In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `o.f64.laguerreLWithDerivative(n, x)`. `o.f32.laguerreLWithDerivative(n, x)` takes the same inputs and gives a pair of `f32` values.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The order of the polynomial. | Whole number, 0 to 1,048,576 (`maxOrder`). |
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |

- **Result:** `[number, number]`. The value of the polynomial, then its derivative (its slope). Neither has a unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - `n` is negative or not a whole number. The code is `invalid_input`. Give a whole number from 0 up.
  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.

- **Example:**

```js
console.log(o.f64.laguerreLWithDerivative(3, 0.5).map((v) => v.toPrecision(15)));
console.log(o.f32.laguerreLWithDerivative(3, 0.5).map((v) => v.toPrecision(9)));
```

Output:

```text
[ '-0.145833333333333', '-1.62500000000000' ]
[ '-0.145833343', '-1.62500000' ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `laguerreLAll`

- **In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `o.f64.laguerreLAll(x, count)`. `o.f32.laguerreLAll(x, count)` takes the same inputs and gives a `Float32Array`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |
| `count` | `number` | none | The number of orders. The result holds orders 0 to `count - 1`. | Whole number, 1 to 1,048,577. |

- **Result:** `Float64Array` of length `count`. Entry `k` is the value for order `k`. It has no unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.
  - `count` is 0. The code is `empty_slice`. Give a `count` of 1 or more.
  - `count` is above 1,048,577. The code is `order_too_large`. Use a smaller `count`.

- **Example:**

```js
console.log(Array.from(o.f64.laguerreLAll(0.5, 4), (v) => v.toPrecision(10)));
console.log(Array.from(o.f32.laguerreLAll(0.5, 4), (v) => v.toPrecision(7)));
```

Output:

```text
[ '1.000000000', '0.5000000000', '0.1250000000', '-0.1458333333' ]
[ '1.000000', '0.5000000', '0.1250000', '-0.1458333' ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `genLaguerreL`

- **In plain words:** Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.

- **Call:** `o.f64.genLaguerreL(n, alpha, x)`. `o.f32.genLaguerreL(n, alpha, x)` takes the same inputs, rounds them to `f32` and gives a number that is an `f32` value.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The order of the polynomial. | Whole number, 0 to 1,048,576 (`maxOrder`). |
| `alpha` | `number` | none | The shape parameter. | Finite and greater than -1. |
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |

- **Result:** `number`. The value of the polynomial. It has no unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - `n` is negative or not a whole number. The code is `invalid_input`. Give a whole number from 0 up.
  - `alpha` is `NaN`, infinite or not above -1. The code is `invalid_input`. Give a finite `alpha` above -1.
  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.

- **Example:**

```js
console.log(o.f64.genLaguerreL(3, 0.5, 1.5).toPrecision(15));
console.log(o.f32.genLaguerreL(3, 0.5, 1.5).toPrecision(9));
```

Output:

```text
-1.00000000000000
-1.00000000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `genLaguerreLWithDerivative`

- **In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `o.f64.genLaguerreLWithDerivative(n, alpha, x)`. `o.f32.genLaguerreLWithDerivative(n, alpha, x)` takes the same inputs and gives a pair of `f32` values.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The order of the polynomial. | Whole number, 0 to 1,048,576 (`maxOrder`). |
| `alpha` | `number` | none | The shape parameter. | Finite and greater than -1. |
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |

- **Result:** `[number, number]`. The value of the polynomial, then its derivative (its slope). Neither has a unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - `n` is negative or not a whole number. The code is `invalid_input`. Give a whole number from 0 up.
  - `alpha` is `NaN`, infinite or not above -1. The code is `invalid_input`. Give a finite `alpha` above -1.
  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.

- **Example:**

```js
console.log(o.f64.genLaguerreLWithDerivative(3, 0.5, 1.5).map((v) => v.toPrecision(15)));
console.log(o.f32.genLaguerreLWithDerivative(3, 0.5, 1.5).map((v) => v.toPrecision(9)));
```

Output:

```text
[ '-1.00000000000000', '-0.250000000000000' ]
[ '-1.00000000', '-0.250000060' ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `genLaguerreLAll`

- **In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `o.f64.genLaguerreLAll(alpha, x, count)`. `o.f32.genLaguerreLAll(alpha, x, count)` takes the same inputs and gives a `Float32Array`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `number` | none | The shape parameter. | Finite and greater than -1. |
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |
| `count` | `number` | none | The number of orders. The result holds orders 0 to `count - 1`. | Whole number, 1 to 1,048,577. |

- **Result:** `Float64Array` of length `count`. Entry `k` is the value for order `k`. It has no unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `alpha` is `NaN`, infinite or not above -1. The code is `invalid_input`. Give a finite `alpha` above -1.
  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.
  - `count` is 0. The code is `empty_slice`. Give a `count` of 1 or more.
  - `count` is above 1,048,577. The code is `order_too_large`. Use a smaller `count`.

- **Example:**

```js
console.log(Array.from(o.f64.genLaguerreLAll(0.5, 1.5, 4), (v) => v.toPrecision(10)));
console.log(Array.from(o.f32.genLaguerreLAll(0.5, 1.5, 4), (v) => v.toPrecision(7)));
```

Output:

```text
[ '1.000000000', '0.000000000', '-0.7500000000', '-1.000000000' ]
[ '1.000000', '0.000000', '-0.7500000', '-1.000000' ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gegenbauerC`

- **In plain words:** Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.

- **Call:** `o.f64.gegenbauerC(n, lambda, x)`. `o.f32.gegenbauerC(n, lambda, x)` takes the same inputs, rounds them to `f32` and gives a number that is an `f32` value.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The order of the polynomial. | Whole number, 0 to 1,048,576 (`maxOrder`). |
| `lambda` | `number` | none | The shape parameter. | Finite, greater than -1/2 and not 0. |
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |

- **Result:** `number`. The value of the polynomial. It has no unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - `n` is negative or not a whole number. The code is `invalid_input`. Give a whole number from 0 up.
  - `lambda` is `NaN`, infinite, not above -1/2 or equal to 0. The code is `invalid_input`. Give a finite `lambda` above -1/2 and not 0.
  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.

- **Example:**

```js
console.log(o.f64.gegenbauerC(3, 1.5, 0.5).toPrecision(15));
console.log(o.f32.gegenbauerC(3, 1.5, 0.5).toPrecision(9));
```

Output:

```text
-1.56250000000000
-1.56250000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gegenbauerCWithDerivative`

- **In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `o.f64.gegenbauerCWithDerivative(n, lambda, x)`. `o.f32.gegenbauerCWithDerivative(n, lambda, x)` takes the same inputs and gives a pair of `f32` values.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The order of the polynomial. | Whole number, 0 to 1,048,576 (`maxOrder`). |
| `lambda` | `number` | none | The shape parameter. | Finite, greater than -1/2 and not 0. |
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |

- **Result:** `[number, number]`. The value of the polynomial, then its derivative (its slope). Neither has a unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - `n` is negative or not a whole number. The code is `invalid_input`. Give a whole number from 0 up.
  - `lambda` is `NaN`, infinite, not above -1/2 or equal to 0. The code is `invalid_input`. Give a finite `lambda` above -1/2 and not 0.
  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.

- **Example:**

```js
console.log(o.f64.gegenbauerCWithDerivative(3, 1.5, 0.5).map((v) => v.toPrecision(15)));
console.log(o.f32.gegenbauerCWithDerivative(3, 1.5, 0.5).map((v) => v.toPrecision(9)));
```

Output:

```text
[ '-1.56250000000000', '5.62500000000000' ]
[ '-1.56250000', '5.62500000' ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gegenbauerCAll`

- **In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `o.f64.gegenbauerCAll(lambda, x, count)`. `o.f32.gegenbauerCAll(lambda, x, count)` takes the same inputs and gives a `Float32Array`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | `number` | none | The shape parameter. | Finite, greater than -1/2 and not 0. |
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |
| `count` | `number` | none | The number of orders. The result holds orders 0 to `count - 1`. | Whole number, 1 to 1,048,577. |

- **Result:** `Float64Array` of length `count`. Entry `k` is the value for order `k`. It has no unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `lambda` is `NaN`, infinite, not above -1/2 or equal to 0. The code is `invalid_input`. Give a finite `lambda` above -1/2 and not 0.
  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.
  - `count` is 0. The code is `empty_slice`. Give a `count` of 1 or more.
  - `count` is above 1,048,577. The code is `order_too_large`. Use a smaller `count`.

- **Example:**

```js
console.log(Array.from(o.f64.gegenbauerCAll(1.5, 0.5, 4), (v) => v.toPrecision(10)));
console.log(Array.from(o.f32.gegenbauerCAll(1.5, 0.5, 4), (v) => v.toPrecision(7)));
```

Output:

```text
[ '1.000000000', '1.500000000', '0.3750000000', '-1.562500000' ]
[ '1.000000', '1.500000', '0.3750000', '-1.562500' ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `jacobiP`

- **In plain words:** Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

- **Call:** `o.f64.jacobiP(n, alpha, beta, x)`. `o.f32.jacobiP(n, alpha, beta, x)` takes the same inputs, rounds them to `f32` and gives a number that is an `f32` value.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The order of the polynomial. | Whole number, 0 to 1,048,576 (`maxOrder`). |
| `alpha` | `number` | none | The shape parameter. | Finite and greater than -1. |
| `beta` | `number` | none | The second shape parameter. | Finite and greater than -1. |
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |

- **Result:** `number`. The value of the polynomial. It has no unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - `n` is negative or not a whole number. The code is `invalid_input`. Give a whole number from 0 up.
  - `alpha` is `NaN`, infinite or not above -1. The code is `invalid_input`. Give a finite `alpha` above -1.
  - `beta` is `NaN`, infinite or not above -1. The code is `invalid_input`. Give a finite `beta` above -1.
  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.

- **Example:**

```js
console.log(o.f64.jacobiP(3, 0.5, 1.5, 0.5).toPrecision(15));
console.log(o.f32.jacobiP(3, 0.5, 1.5, 0.5).toPrecision(9));
```

Output:

```text
-0.656250000000000
-0.656250000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `jacobiPWithDerivative`

- **In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `o.f64.jacobiPWithDerivative(n, alpha, beta, x)`. `o.f32.jacobiPWithDerivative(n, alpha, beta, x)` takes the same inputs and gives a pair of `f32` values.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The order of the polynomial. | Whole number, 0 to 1,048,576 (`maxOrder`). |
| `alpha` | `number` | none | The shape parameter. | Finite and greater than -1. |
| `beta` | `number` | none | The second shape parameter. | Finite and greater than -1. |
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |

- **Result:** `[number, number]`. The value of the polynomial, then its derivative (its slope). Neither has a unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - `n` is negative or not a whole number. The code is `invalid_input`. Give a whole number from 0 up.
  - `alpha` is `NaN`, infinite or not above -1. The code is `invalid_input`. Give a finite `alpha` above -1.
  - `beta` is `NaN`, infinite or not above -1. The code is `invalid_input`. Give a finite `beta` above -1.
  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.

- **Example:**

```js
console.log(o.f64.jacobiPWithDerivative(3, 0.5, 1.5, 0.5).map((v) => v.toPrecision(15)));
console.log(o.f32.jacobiPWithDerivative(3, 0.5, 1.5, 0.5).map((v) => v.toPrecision(9)));
```

Output:

```text
[ '-0.656250000000000', '2.22044604925031e-16' ]
[ '-0.656250000', '0.00000000' ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `jacobiPAll`

- **In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `o.f64.jacobiPAll(alpha, beta, x, count)`. `o.f32.jacobiPAll(alpha, beta, x, count)` takes the same inputs and gives a `Float32Array`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `number` | none | The shape parameter. | Finite and greater than -1. |
| `beta` | `number` | none | The second shape parameter. | Finite and greater than -1. |
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |
| `count` | `number` | none | The number of orders. The result holds orders 0 to `count - 1`. | Whole number, 1 to 1,048,577. |

- **Result:** `Float64Array` of length `count`. Entry `k` is the value for order `k`. It has no unit.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `alpha` is `NaN`, infinite or not above -1. The code is `invalid_input`. Give a finite `alpha` above -1.
  - `beta` is `NaN`, infinite or not above -1. The code is `invalid_input`. Give a finite `beta` above -1.
  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.
  - `count` is 0. The code is `empty_slice`. Give a `count` of 1 or more.
  - `count` is above 1,048,577. The code is `order_too_large`. Use a smaller `count`.

- **Example:**

```js
console.log(Array.from(o.f64.jacobiPAll(0.5, 1.5, 0.5, 4), (v) => v.toPrecision(10)));
console.log(Array.from(o.f32.jacobiPAll(0.5, 1.5, 0.5, 4), (v) => v.toPrecision(7)));
```

Output:

```text
[ '1.000000000', '0.5000000000', '-0.3125000000', '-0.6562500000' ]
[ '1.000000', '0.5000000', '-0.3125000', '-0.6562500' ]
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `recurrenceCoefficients`

- **In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

- **Call:** `o.f64.recurrenceCoefficients(family, k)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | `Family` | none | The family, as an object: `{ name: "legendre" }`, `{ name: "laguerre", alpha }`, `{ name: "gegenbauer", lambda }` or `{ name: "jacobi", alpha, beta }`. The names without parameters are `legendre`, `chebyshevT`, `chebyshevU`, `hermiteH` and `hermiteHe`. | Shape parameters follow the limits of the family. An unknown `name` is an error. |
| `k` | `number` | none | The step. | Whole number, 0 to 1,048,576. |

- **Result:** `{ alpha, beta }`. Two numbers: the pair for step `k`, in the monic form.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - A shape parameter of `family` is `NaN`, infinite or outside its range. The code is `invalid_input`. Correct the parameter.
  - `family.name` is not a known name. The code is `unknown_family`. Use one of the names in the table above.
  - `k` is above 1,048,576. The code is `order_too_large`. Use a smaller `k`.

- **Example:**

```js
console.log(o.f64.recurrenceCoefficients({ name: "legendre" }, 2));
```

Output:

```text
{ alpha: 0, beta: 0.26666666666666666 }
```

- **Method:** It uses closed formulas for each family.

### `recurrenceTable`

- **In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

- **Call:** `o.f64.recurrenceTable(family, count)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | `Family` | none | The family, as an object: `{ name: "legendre" }`, `{ name: "laguerre", alpha }`, `{ name: "gegenbauer", lambda }` or `{ name: "jacobi", alpha, beta }`. The names without parameters are `legendre`, `chebyshevT`, `chebyshevU`, `hermiteH` and `hermiteHe`. | Shape parameters follow the limits of the family. An unknown `name` is an error. |
| `count` | `number` | none | The number of steps. | Whole number, 1 to 1,048,577. |

- **Result:** `{ alpha, beta }`. Two `Float64Array` values of length `count`. Entry `k` of each holds the pair for step `k`.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - A shape parameter of `family` is `NaN`, infinite or outside its range. The code is `invalid_input`. Correct the parameter.
  - `family.name` is not a known name. The code is `unknown_family`. Use one of the names in the table above.
  - `count` is 0. The code is `empty_slice`. Give a `count` of 1 or more.
  - `count` is above 1,048,577. The code is `order_too_large`. Use a smaller `count`.

- **Example:**

```js
const table = o.f64.recurrenceTable({ name: "legendre" }, 4);
console.log(Array.from(table.alpha, (v) => v.toFixed(6)).join(" "));
console.log(Array.from(table.beta, (v) => v.toFixed(6)).join(" "));
```

Output:

```text
0.000000 0.000000 0.000000 0.000000
2.000000 0.333333 0.266667 0.257143
```

- **Method:** It uses closed formulas for each family.

### `gaussLegendre`

- **In plain words:** Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.

- **Call:** `o.f64.gaussLegendre(n)`. `o.f32.gaussLegendre(n)` takes the same inputs and gives `Float32Array` values.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The number of nodes. | Whole number, 1 to 1,048,576. |

- **Result:** `{ nodes, weights }`. Two `Float64Array` values of length `n`. `nodes` holds the points (in the unit of your variable). `weights` holds the factors (in the unit of the weight times the unit of the variable).
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is 0. The code is `empty_slice`. Give an `n` of 1 or more.
  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - The method does not converge. The code is `no_convergence`. This does not happen with the tested inputs.

- **Example:**

```js
const rule = o.f64.gaussLegendre(3);
console.log(Array.from(rule.nodes, (v) => v.toFixed(6)).join(" "));
console.log(Array.from(rule.weights, (v) => v.toFixed(6)).join(" "));
```

Output:

```text
-0.774597 0.000000 0.774597
0.555556 0.888889 0.555556
```

- **Method:** It refines each node with Newton steps on the Legendre polynomial.

### `gaussChebyshevT`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.

- **Call:** `o.f64.gaussChebyshevT(n)`. `o.f32.gaussChebyshevT(n)` takes the same inputs and gives `Float32Array` values.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The number of nodes. | Whole number, 1 to 1,048,576. |

- **Result:** `{ nodes, weights }`. Two `Float64Array` values of length `n`. `nodes` holds the points (in the unit of your variable). `weights` holds the factors (in the unit of the weight times the unit of the variable).
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is 0. The code is `empty_slice`. Give an `n` of 1 or more.
  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - The method does not converge. The code is `no_convergence`. This does not happen with the tested inputs.

- **Example:**

```js
const rule = o.f64.gaussChebyshevT(3);
console.log(Array.from(rule.nodes, (v) => v.toFixed(6)).join(" "));
console.log(Array.from(rule.weights, (v) => v.toFixed(6)).join(" "));
```

Output:

```text
-0.866025 0.000000 0.866025
1.047198 1.047198 1.047198
```

- **Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

### `gaussChebyshevU`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.

- **Call:** `o.f64.gaussChebyshevU(n)`. `o.f32.gaussChebyshevU(n)` takes the same inputs and gives `Float32Array` values.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The number of nodes. | Whole number, 1 to 1,048,576. |

- **Result:** `{ nodes, weights }`. Two `Float64Array` values of length `n`. `nodes` holds the points (in the unit of your variable). `weights` holds the factors (in the unit of the weight times the unit of the variable).
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is 0. The code is `empty_slice`. Give an `n` of 1 or more.
  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - The method does not converge. The code is `no_convergence`. This does not happen with the tested inputs.

- **Example:**

```js
const rule = o.f64.gaussChebyshevU(3);
console.log(Array.from(rule.nodes, (v) => v.toFixed(6)).join(" "));
console.log(Array.from(rule.weights, (v) => v.toFixed(6)).join(" "));
```

Output:

```text
-0.707107 0.000000 0.707107
0.392699 0.785398 0.392699
```

- **Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

### `gaussLobattoLegendre`

- **In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.

- **Call:** `o.f64.gaussLobattoLegendre(n)`. `o.f32.gaussLobattoLegendre(n)` takes the same inputs and gives `Float32Array` values.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The number of nodes. | Whole number, 1 to 1,048,576. |

- **Result:** `{ nodes, weights }`. Two `Float64Array` values of length `n`. `nodes` holds the points (in the unit of your variable). `weights` holds the factors (in the unit of the weight times the unit of the variable).
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is 0. The code is `empty_slice`. Give an `n` of 1 or more.
  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - The method does not converge. The code is `no_convergence`. This does not happen with the tested inputs.

- **Example:**

```js
const rule = o.f64.gaussLobattoLegendre(3);
console.log(Array.from(rule.nodes, (v) => v.toFixed(6)).join(" "));
console.log(Array.from(rule.weights, (v) => v.toFixed(6)).join(" "));
```

Output:

```text
-1.000000 0.000000 1.000000
0.333333 1.333333 0.333333
```

- **Method:** It finds the inner nodes with Newton steps on the slope of a Legendre polynomial.

### `gaussRadauLegendre`

- **In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.

- **Call:** `o.f64.gaussRadauLegendre(n)`. `o.f32.gaussRadauLegendre(n)` takes the same inputs and gives `Float32Array` values.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The number of nodes. | Whole number, 1 to 1,048,576. |

- **Result:** `{ nodes, weights }`. Two `Float64Array` values of length `n`. `nodes` holds the points (in the unit of your variable). `weights` holds the factors (in the unit of the weight times the unit of the variable).
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is 0. The code is `empty_slice`. Give an `n` of 1 or more.
  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - The method does not converge. The code is `no_convergence`. This does not happen with the tested inputs.

- **Example:**

```js
const rule = o.f64.gaussRadauLegendre(3);
console.log(Array.from(rule.nodes, (v) => v.toFixed(6)).join(" "));
console.log(Array.from(rule.weights, (v) => v.toFixed(6)).join(" "));
```

Output:

```text
-1.000000 -0.289898 0.689898
0.222222 1.024972 0.752806
```

- **Method:** It finds the other nodes with Newton steps on a mix of two Legendre polynomials.

### `gaussHermite`

- **In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.

- **Call:** `o.f64.gaussHermite(n)`. `o.f32.gaussHermite(n)` takes the same inputs and gives `Float32Array` values.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The number of nodes. | Whole number, 1 to 1,048,576. |

- **Result:** `{ nodes, weights }`. Two `Float64Array` values of length `n`. `nodes` holds the points (in the unit of your variable). `weights` holds the factors (in the unit of the weight times the unit of the variable).
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is 0. The code is `empty_slice`. Give an `n` of 1 or more.
  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - The method does not converge. The code is `no_convergence`. This does not happen with the tested inputs.

- **Example:**

```js
const rule = o.f64.gaussHermite(3);
console.log(Array.from(rule.nodes, (v) => v.toFixed(6)).join(" "));
console.log(Array.from(rule.weights, (v) => v.toFixed(6)).join(" "));
```

Output:

```text
-1.224745 0.000000 1.224745
0.295409 1.181636 0.295409
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gaussHermiteE`

- **In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.

- **Call:** `o.f64.gaussHermiteE(n)`. `o.f32.gaussHermiteE(n)` takes the same inputs and gives `Float32Array` values.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The number of nodes. | Whole number, 1 to 1,048,576. |

- **Result:** `{ nodes, weights }`. Two `Float64Array` values of length `n`. `nodes` holds the points (in the unit of your variable). `weights` holds the factors (in the unit of the weight times the unit of the variable).
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is 0. The code is `empty_slice`. Give an `n` of 1 or more.
  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - The method does not converge. The code is `no_convergence`. This does not happen with the tested inputs.

- **Example:**

```js
const rule = o.f64.gaussHermiteE(3);
console.log(Array.from(rule.nodes, (v) => v.toFixed(6)).join(" "));
console.log(Array.from(rule.weights, (v) => v.toFixed(6)).join(" "));
```

Output:

```text
-1.732051 0.000000 1.732051
0.417771 1.671086 0.417771
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gaussLaguerre`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.

- **Call:** `o.f64.gaussLaguerre(n)`. `o.f32.gaussLaguerre(n)` takes the same inputs and gives `Float32Array` values.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The number of nodes. | Whole number, 1 to 1,048,576. |

- **Result:** `{ nodes, weights }`. Two `Float64Array` values of length `n`. `nodes` holds the points (in the unit of your variable). `weights` holds the factors (in the unit of the weight times the unit of the variable).
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `n` is 0. The code is `empty_slice`. Give an `n` of 1 or more.
  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - The method does not converge. The code is `no_convergence`. This does not happen with the tested inputs.

- **Example:**

```js
const rule = o.f64.gaussLaguerre(3);
console.log(Array.from(rule.nodes, (v) => v.toFixed(6)).join(" "));
console.log(Array.from(rule.weights, (v) => v.toFixed(6)).join(" "));
```

Output:

```text
0.415775 2.294280 6.289945
0.711093 0.278518 0.010389
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gaussGenLaguerre`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. Use it when your integral has this kind of weight in it.

- **Call:** `o.f64.gaussGenLaguerre(alpha, n)`. `o.f32.gaussGenLaguerre(alpha, n)` takes the same inputs and gives `Float32Array` values.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `number` | none | The shape parameter. | Finite and greater than -1. |
| `n` | `number` | none | The number of nodes. | Whole number, 1 to 1,048,576. |

- **Result:** `{ nodes, weights }`. Two `Float64Array` values of length `n`. `nodes` holds the points (in the unit of your variable). `weights` holds the factors (in the unit of the weight times the unit of the variable).
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `alpha` is `NaN`, infinite or not above -1. The code is `invalid_input`. Give a finite `alpha` above -1.
  - `n` is 0. The code is `empty_slice`. Give an `n` of 1 or more.
  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - The method does not converge. The code is `no_convergence`. This does not happen with the tested inputs.

- **Example:**

```js
const rule = o.f64.gaussGenLaguerre(0.5, 3);
console.log(Array.from(rule.nodes, (v) => v.toFixed(6)).join(" "));
console.log(Array.from(rule.weights, (v) => v.toFixed(6)).join(" "));
```

Output:

```text
0.666326 2.800775 7.032899
0.567186 0.305372 0.013669
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gaussGegenbauer`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.

- **Call:** `o.f64.gaussGegenbauer(lambda, n)`. `o.f32.gaussGegenbauer(lambda, n)` takes the same inputs and gives `Float32Array` values.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | `number` | none | The shape parameter. | Finite, greater than -1/2 and not 0. |
| `n` | `number` | none | The number of nodes. | Whole number, 1 to 1,048,576. |

- **Result:** `{ nodes, weights }`. Two `Float64Array` values of length `n`. `nodes` holds the points (in the unit of your variable). `weights` holds the factors (in the unit of the weight times the unit of the variable).
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `lambda` is `NaN`, infinite, not above -1/2 or equal to 0. The code is `invalid_input`. Give a finite `lambda` above -1/2 and not 0.
  - `n` is 0. The code is `empty_slice`. Give an `n` of 1 or more.
  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - The method does not converge. The code is `no_convergence`. This does not happen with the tested inputs.

- **Example:**

```js
const rule = o.f64.gaussGegenbauer(1.5, 3);
console.log(Array.from(rule.nodes, (v) => v.toFixed(6)).join(" "));
console.log(Array.from(rule.weights, (v) => v.toFixed(6)).join(" "));
```

Output:

```text
-0.654654 0.000000 0.654654
0.311111 0.711111 0.311111
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gaussJacobi`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.

- **Call:** `o.f64.gaussJacobi(alpha, beta, n)`. `o.f32.gaussJacobi(alpha, beta, n)` takes the same inputs and gives `Float32Array` values.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `number` | none | The shape parameter. | Finite and greater than -1. |
| `beta` | `number` | none | The second shape parameter. | Finite and greater than -1. |
| `n` | `number` | none | The number of nodes. | Whole number, 1 to 1,048,576. |

- **Result:** `{ nodes, weights }`. Two `Float64Array` values of length `n`. `nodes` holds the points (in the unit of your variable). `weights` holds the factors (in the unit of the weight times the unit of the variable).
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `alpha` is `NaN`, infinite or not above -1. The code is `invalid_input`. Give a finite `alpha` above -1.
  - `beta` is `NaN`, infinite or not above -1. The code is `invalid_input`. Give a finite `beta` above -1.
  - `n` is 0. The code is `empty_slice`. Give an `n` of 1 or more.
  - `n` is above 1,048,576. The code is `order_too_large`. Use a smaller `n`.
  - The method does not converge. The code is `no_convergence`. This does not happen with the tested inputs.

- **Example:**

```js
const rule = o.f64.gaussJacobi(0.5, 1.5, 3);
console.log(Array.from(rule.nodes, (v) => v.toFixed(6)).join(" "));
console.log(Array.from(rule.weights, (v) => v.toFixed(6)).join(" "));
```

Output:

```text
-0.537986 0.152829 0.760157
0.241594 0.803074 0.526128
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gaussFromRecurrence`

- **In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

- **Call:** `o.f64.gaussFromRecurrence(alpha, beta)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `ArrayLike<number>` | the unit of your variable | The first number of each recurrence pair. | 1 to 1,048,576 entries. Each entry is finite. |
| `beta` | `ArrayLike<number>` | entry 0 sets the unit of the weights | The second number of each recurrence pair. Entry 0 is the total mass. | Same length as `alpha`. Each entry is finite and above 0. Give the monic form. |

- **Result:** `{ nodes, weights }`. Two `Float64Array` values of the length of `alpha`. The nodes are sorted.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `alpha` is empty (code `empty_slice`), or `alpha` and `beta` have different lengths (code `length_mismatch`). Give two lists of the same length, 1 or more.
  - An entry of `alpha` is `NaN` or infinite, or an entry of `beta` is `NaN`, infinite or not above 0. The code is `invalid_input`. Correct the entry.
  - The method does not converge. The code is `no_convergence`. This does not happen with the tested inputs.

- **Example:**

```js
const table = o.f64.recurrenceTable({ name: "legendre" }, 3);
const rule = o.f64.gaussFromRecurrence(table.alpha, table.beta);
console.log(Array.from(rule.nodes, (v) => v.toFixed(6)).join(" "));
console.log(Array.from(rule.weights, (v) => v.toFixed(6)).join(" "));
```

Output:

```text
-0.774597 0.000000 0.774597
0.555556 0.888889 0.555556
```

- **Method:** It finds the nodes as the eigenvalues of a small matrix that the coefficients make (Golub–Welsch method).

### `chebyshevSeries`

- **In plain words:** Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

- **Call:** `o.f64.chebyshevSeries(coeffs, x)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `ArrayLike<number>` | the unit of the curve | The factor of each polynomial. Entry `k` goes with order `k`. | 1 to 1,048,577 entries. Each entry is finite. |
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |

- **Result:** `number`. The value of the sum. It has the unit of the curve.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `coeffs` is empty. The code is `empty_slice`. Give at least one factor.
  - An entry of `coeffs` is `NaN` or infinite. The code is `invalid_input`. Give finite factors.
  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.

- **Example:**

```js
console.log(o.f64.chebyshevSeries([1, 0.5, 0.25], 0.5).toPrecision(15));
```

Output:

```text
1.12500000000000
```

- **Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

### `legendreSeries`

- **In plain words:** Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

- **Call:** `o.f64.legendreSeries(coeffs, x)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `ArrayLike<number>` | the unit of the curve | The factor of each polynomial. Entry `k` goes with order `k`. | 1 to 1,048,577 entries. Each entry is finite. |
| `x` | `number` | none | The point where you want the value. | Finite (not `NaN`, not infinite). |

- **Result:** `number`. The value of the sum. It has the unit of the curve.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `coeffs` is empty. The code is `empty_slice`. Give at least one factor.
  - An entry of `coeffs` is `NaN` or infinite. The code is `invalid_input`. Give finite factors.
  - `x` is `NaN` or infinite. The code is `invalid_input`. Give a finite `x`.

- **Example:**

```js
console.log(o.f64.legendreSeries([1, 0.5, 0.25], 0.5).toPrecision(15));
```

Output:

```text
1.21875000000000
```

- **Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

### `stieltjes`

- **In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

- **Call:** `o.f64.stieltjes(nodes, weights, count)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `ArrayLike<number>` | the unit of your variable | The points. | 1 to 1,048,576 entries. Each entry is finite. |
| `weights` | `ArrayLike<number>` | the unit of the mass | The mass of each point. | Same length as `nodes`. Each entry is finite and above 0. |
| `count` | `number` | none | The number of coefficient pairs. | Whole number, 1 up to the number of nodes. |

- **Result:** `{ alpha, beta }`. Two `Float64Array` values of length `count`. `beta[0]` is the total mass.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `nodes` is empty (code `empty_slice`), or `weights` has another length than `nodes`, or `count` is above the number of nodes (code `length_mismatch`). Correct the lengths.
  - A node is `NaN` or infinite, or a weight is `NaN`, infinite or not above 0. The code is `invalid_input`. Correct the value.
  - A residual norm is not above 0. This happens when there are too few different points. Give more different nodes.

- **Example:**

```js
const table = o.f64.stieltjes([1, 2, 3, 4], [1, 1, 1, 1], 3);
console.log(Array.from(table.alpha, (v) => v.toFixed(6)).join(" "));
console.log(Array.from(table.beta, (v) => v.toFixed(6)).join(" "));
```

Output:

```text
2.500000 2.500000 2.500000
4.000000 1.250000 0.800000
```

- **Method:** It builds each polynomial from the two before it and measures its size with the weights (the discrete Stieltjes procedure).

### `lanczos`

- **In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

- **Call:** `o.f64.lanczos(nodes, weights, count)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `ArrayLike<number>` | the unit of your variable | The points. | 1 to 1,048,576 entries. Each entry is finite. |
| `weights` | `ArrayLike<number>` | the unit of the mass | The mass of each point. | Same length as `nodes`. Each entry is finite and above 0. |
| `count` | `number` | none | The number of coefficient pairs. | Whole number, 1 up to the number of nodes. |

- **Result:** `{ alpha, beta }`. Two `Float64Array` values of length `count`. `beta[0]` is the total mass.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `nodes` is empty (code `empty_slice`), or `weights` has another length than `nodes`, or `count` is above the number of nodes (code `length_mismatch`). Correct the lengths.
  - A node is `NaN` or infinite, or a weight is `NaN`, infinite or not above 0. The code is `invalid_input`. Correct the value.

- **Example:**

```js
const table = o.f64.lanczos([1, 2, 3, 4], [1, 1, 1, 1], 3);
console.log(Array.from(table.alpha, (v) => v.toFixed(6)).join(" "));
console.log(Array.from(table.beta, (v) => v.toFixed(6)).join(" "));
```

Output:

```text
2.500000 2.500000 2.500000
4.000000 1.250000 0.800000
```

- **Method:** It turns the problem into a matrix and reduces it with plane rotations (the Lanczos method).

### `familyCheck`

- **In plain words:** Tells you if the shape parameters of a family are allowed. Use it before you build a rule.

- **Call:** `o.f64.familyCheck(family)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | `Family` | none | The family, as an object: `{ name: "legendre" }`, `{ name: "laguerre", alpha }`, `{ name: "gegenbauer", lambda }` or `{ name: "jacobi", alpha, beta }`. The names without parameters are `legendre`, `chebyshevT`, `chebyshevU`, `hermiteH` and `hermiteHe`. | Shape parameters follow the limits of the family. An unknown `name` is an error. |

- **Result:** `void`. The call returns with no value when the parameters are allowed.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - A shape parameter of `family` is `NaN`, infinite or outside its range. The code is `invalid_input`. Correct the parameter.
  - `family.name` is not a known name. The code is `unknown_family`. Use one of the names in the table above.

- **Example:**

```js
o.f64.familyCheck({ name: "jacobi", alpha: 0.5, beta: 1.5 });
console.log("allowed");
```

Output:

```text
allowed
```

- **Method:** It compares each parameter with its bound.

### `familySupport`

- **In plain words:** Tells you the range where the weight of the family lives. Use it to know where the nodes of a rule will fall.

- **Call:** `o.f64.familySupport(family)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | `Family` | none | The family, as an object: `{ name: "legendre" }`, `{ name: "laguerre", alpha }`, `{ name: "gegenbauer", lambda }` or `{ name: "jacobi", alpha, beta }`. The names without parameters are `legendre`, `chebyshevT`, `chebyshevU`, `hermiteH` and `hermiteHe`. | Shape parameters follow the limits of the family. An unknown `name` is an error. |

- **Result:** `[number, number]`. The low end and the high end of the range. An end can be `Infinity`. The unit is the unit of your variable.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `family.name` is not a known name. The code is `unknown_family`. Use one of the names in the table above.

- **Example:**

```js
console.log(o.f64.familySupport({ name: "laguerre", alpha: 0 }));
```

Output:

```text
[ 0, Infinity ]
```

- **Method:** It reads the range from a table of families.

### `familyIsSymmetric`

- **In plain words:** Tells you if the polynomials of the family are mirror images about zero. Use it to know if the nodes of a rule come in pairs of equal size and opposite sign.

- **Call:** `o.f64.familyIsSymmetric(family)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | `Family` | none | The family, as an object: `{ name: "legendre" }`, `{ name: "laguerre", alpha }`, `{ name: "gegenbauer", lambda }` or `{ name: "jacobi", alpha, beta }`. The names without parameters are `legendre`, `chebyshevT`, `chebyshevU`, `hermiteH` and `hermiteHe`. | Shape parameters follow the limits of the family. An unknown `name` is an error. |

- **Result:** `boolean`. `true` when the family is symmetric about zero.
- **Errors:** each error is an `OrthopolyError`. Its `code` and what to correct:

  - `family.name` is not a known name. The code is `unknown_family`. Use one of the names in the table above.

- **Example:**

```js
console.log(o.f64.familyIsSymmetric({ name: "legendre" }));
```

Output:

```text
true
```

- **Method:** It reads the answer from a table of families.

## Errors

A failed call throws `OrthopolyError`. The error has these fields:

- `status`: a number, the value in the table below.
- `code`: the lowercase name of the status.
- `input`: the name of the input that caused the error.
- `reason`: a short text about the cause.
- `value` and `limit`: the value that you gave and the limit that it broke, when a limit applies.

| Status | Value | When it happens |
|---|---|---|
| OK | 0 | The call worked. No error is thrown. |
| INVALID_INPUT | 1 | An input has a wrong value, for example `NaN`, or a negative or fractional order. |
| ORDER_TOO_LARGE | 2 | An order, a count or a length is above its limit. |
| LENGTH_MISMATCH | 3 | Two lists must have the same length and do not. |
| EMPTY_SLICE | 4 | A list or a count is empty or 0, and it must have 1 or more entries. |
| NO_CONVERGENCE | 5 | The method did not find the result. |
| NULL_POINTER | 6 | An internal pointer was null. This is a fault of the package. |
| PANIC | 7 | The core stopped on an internal fault. |
| UNKNOWN_ERROR | 8 | An error that has no other status. |
| UNKNOWN_FAMILY | 9 | The `name` of a `Family` object is not known. |
| UNKNOWN_ROUTINE | 100 | The wrapper asked for a routine that the module does not have. |

`STATUS` maps these names to the numbers. A failed memory allocation throws `RangeError`. A Rust panic is a `WebAssembly.RuntimeError`.

## Number types

- All scalar arguments and results are JavaScript numbers.
- Orders, indices and counts must be nonnegative whole numbers.
- The `f64` interface does the work in double precision (about 16 digits) and returns `Float64Array` values for lists.
- The `f32` interface rounds your inputs to single precision (about 7 digits) and returns `Float32Array` values for lists. A scalar result is a JavaScript number that holds an `f32` value.
- A rule from `gaussLegendre` and its relatives has `nodes` and `weights` of the same array type.
- Use one module instance for one thread.

TypeScript types: `Family` (the family object), `Rule<A>` (`{ nodes, weights }`), `Coefficients` (`{ alpha, beta }`), `CoefficientTable<A>` (`{ alpha, beta }` as arrays) and `Routines<A>` (all functions for the array type `A`).

## Accuracy

The core was compared with reference values that come from mpmath (60 digits) and from scipy or a second formula. The [validation report](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/validation-report.json) lists 45 routines for each of `f64` and `f32`.

The report gives scaled errors. A scaled error is not an absolute error, so do not use it as one. The largest scaled error of a value is 3.580e+00 for `f64` and 2.878e+00 for `f32`. The largest scaled error of a derivative is 5.317e+00 for `f64` and 2.218e+00 for `f32`. The largest scaled error of a Gauss node is 1.000e+00 for `f64` and 1.066e+00 for `f32`. The largest scaled error of a Gauss weight is 9.831e+03 for `f64` and 8.830e+02 for `f32`.

Measured coverage is not a promise for each accepted input. Results are bit for bit equal to the Rust core on the replayed test inputs.

## Release notes

Newest first. The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-orthopoly/blob/main/CHANGELOG.md).

- **JavaScript 0.1.1 (2026-12-11):** First JavaScript and TypeScript release: the package `@ricemath/orthopoly` on npm. It runs the Rust core as WebAssembly, so it gives the same results as the Rust crate.
- **Rust core 0.1.0 (2026-12-08):** First release of the core. It holds the polynomial values, the recurrence coefficients, the Gauss rules, the series sums and the discrete measure routines that this package calls. All 45 functions work for `f32` and `f64`.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-orthopoly/issues).

## Technical notes

- The module `orthopoly.wasm` is the Rust core, built for the WebAssembly target. The package ships it next to `orthopoly.js`.
- The JavaScript code copies values into the memory of the module, calls an exported routine and copies the result back. It does no math.
- The checks in the repository run the types, a smoke test, the examples of this page and a replay of test inputs against the Rust core.
- The full interface, the module layout and the build steps are in [docs/wasm.md](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/wasm.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
