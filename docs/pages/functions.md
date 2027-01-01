# ricemath-orthopoly

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orthopoly/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orthopoly/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-orthopoly/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orthopoly/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orthopoly/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orthopoly/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orthopoly/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orthopoly/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orthopoly/blob/main/cobol/README.md)

## In plain words

This library gives you the values of special families of curves, and short lists of points and factors that find the area under a curve. The library works on small devices, makes no memory requests and gives the same result on every platform.

The curves are called <abbr title="A family of polynomials that do not overlap in a special sense, one for each order.">orthogonal polynomials</abbr> ([Wikipedia](https://en.wikipedia.org/wiki/Orthogonal_polynomials)). The lists are called <abbr title="A list of nodes and weights that gives a very good area for few points.">Gauss rules</abbr> ([Wikipedia](https://en.wikipedia.org/wiki/Gaussian_quadrature)).

**A worked example.** Take the curve y = x squared from -1 to 1. Its true area is 2/3. Use the 2-point rule from [`gauss_legendre`](#gauss_legendre). Its two <abbr title="A point where you compute your function in a Gauss rule.">nodes</abbr> are about -0.577 and 0.577 (each is 1 divided by the [square root](https://en.wikipedia.org/wiki/Square_root) of 3). Each <abbr title="A function that says how much each point counts in an integral; also the factor in a Gauss rule.">weight</abbr> is 1. Compute the curve at each node: 1/3 and 1/3. Multiply each by its weight and add. The sum is 2/3. Two computations of the curve gave the exact area.

![The curve y = x squared from -1 to 1 with two red marks at the nodes -0.577 and 0.577, each with weight 1; the two values 1/3 and 1/3 add to the exact area 2/3.](../images/gauss-two-point-rule.svg)

*Illustration, not to scale. The node and weight values are the standard 2-point Gauss–Legendre values.*

**What you can do with it:**

- Get the value of a [polynomial](https://en.wikipedia.org/wiki/Polynomial) of one <abbr title="A set of polynomials with one rule, for example the Legendre family.">family</abbr> at one point: [`legendre_p`](#legendre_p).
- Get a value and its slope together: [`legendre_p_with_derivative`](#legendre_p_with_derivative).
- Get the values of all <abbr title="The degree, or highest power, of a polynomial.">orders</abbr> up to `n` in one call: [`legendre_p_all`](#legendre_p_all).
- Find the area under a smooth curve with few computations: [`gauss_legendre`](#gauss_legendre).
- Make a rule for your own weight: [`gauss_from_recurrence`](#gauss_from_recurrence).
- Find the value of a fitted sum of polynomials at a point: [`chebyshev_series`](#chebyshev_series).
- Find the polynomials that fit measured points with masses: [`stieltjes`](#stieltjes).

**Who uses it:**

- Engineers who run a costly <abbr title="A numerical model of a physical or mathematical process.">simulation</abbr> and can afford only a few runs for each [integral](https://en.wikipedia.org/wiki/Integral).
- Physicists who need the energy levels or the wave shapes of the [quantum oscillator](https://en.wikipedia.org/wiki/Quantum_harmonic_oscillator), which use [Hermite polynomials](https://en.wikipedia.org/wiki/Hermite_polynomials).
- Data analysts who fit a smooth curve to data and then need its value at new points.
- Embedded programmers who need exact, repeatable numbers on a small device with no memory requests.

**Main topics:**

- **Polynomial values.** The value of each family at a point, with its slope if you ask. See [Polynomial values](#polynomial-values) and [Polynomial](https://en.wikipedia.org/wiki/Polynomial).
- **Recurrence <abbr title="Numbers multiplying terms in a formula.">coefficients</abbr>.** Two numbers from the <abbr title="A rule that gives each polynomial from the two before it.">recurrence</abbr> that link each polynomial to the next. See [Recurrence coefficients](#recurrence-coefficients) and [Orthogonal polynomials](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation).
- **Gauss rules.** Points and factors that give a good area for few points. See [Gauss rules](#gauss-rules) and [Gaussian quadrature](https://en.wikipedia.org/wiki/Gaussian_quadrature).
- **Series sums.** The value of a sum of polynomials, added in a stable way. See [Series sums](#series-sums) and [Clenshaw algorithm](https://en.wikipedia.org/wiki/Clenshaw_algorithm).
- **Discrete measures.** Polynomials for a finite list of weighted points. See [Discrete measures](#discrete-measures) and [Measure](https://en.wikipedia.org/wiki/Measure_(mathematics)).

## Words to know

Each term below has a hover definition where it first appears above, or a link to an English Wikipedia article. Wikipedia is a reading aid only. It is not a source for this library.

- **[polynomial](https://en.wikipedia.org/wiki/Polynomial)**: A sum of powers of a number, such as 1 + 2x + 3x squared.
- **[order](https://en.wikipedia.org/wiki/Degree_of_a_polynomial)**: The highest power in a polynomial; also the position of a polynomial in its family.
- **[orthogonal polynomials](https://en.wikipedia.org/wiki/Orthogonal_polynomials)**: A family of polynomials that do not overlap in a special sense, one for each order.
- **<abbr title="A set of polynomials with a shared defining rule.">family</abbr>**: A set of polynomials with one rule, for example the [Legendre](https://en.wikipedia.org/wiki/Legendre_polynomials) family.
- **[weight](https://en.wikipedia.org/wiki/Weight_function)**: A function that says how much each point counts in an integral; also the factor in a Gauss rule.
- **[derivative](https://en.wikipedia.org/wiki/Derivative)**: The slope of a curve at a point.
- **[recurrence](https://en.wikipedia.org/wiki/Recurrence_relation)**: A rule that gives each polynomial from the two before it.
- **[monic](https://en.wikipedia.org/wiki/Monic_polynomial)**: A form of a polynomial where the highest power has the factor 1.
- **[quadrature](https://en.wikipedia.org/wiki/Numerical_integration)**: The calculation of an area under a curve by a sum of a few values.
- **[Gauss rule](https://en.wikipedia.org/wiki/Gaussian_quadrature)**: A list of nodes and weights that gives a very good area for few points.
- **<abbr title="A point where the integrand is evaluated.">node</abbr>**: A point where you compute your function in a Gauss rule.
- **[Clenshaw summation](https://en.wikipedia.org/wiki/Clenshaw_algorithm)**: A fast, stable way to add a series of polynomials.
- **[Golub–Welsch method](https://en.wikipedia.org/wiki/Gaussian_quadrature#The_Golub%E2%80%93Welsch_algorithm)**: A way to find a Gauss rule from the [eigenvalues](https://en.wikipedia.org/wiki/Eigenvalues_and_eigenvectors) of a small [matrix](https://en.wikipedia.org/wiki/Matrix_(mathematics)).
- **[Stieltjes procedure](https://en.wikipedia.org/wiki/Orthogonal_polynomials)**: A way to find recurrence coefficients for a list of weighted points.
- **[Lanczos method](https://en.wikipedia.org/wiki/Lanczos_algorithm)**: A second way to find these coefficients, which can keep more digits.
- **[discrete measure](https://en.wikipedia.org/wiki/Discrete_measure)**: A finite list of points, each with a mass.
- **[slice](https://en.wikipedia.org/wiki/Array_slicing)**: A list of numbers that the caller makes and gives to a function.
- **`f32` and `f64`**: Number types with about 7 and 16 digits. See [single precision](https://en.wikipedia.org/wiki/Single-precision_floating-point_format) and [double precision](https://en.wikipedia.org/wiki/Double-precision_floating-point_format).
- **<abbr title="The upper bound on accepted polynomial orders.">`MAX_ORDER`</abbr>**: The largest order that the library accepts: 1,048,576.
- **[NaN](https://en.wikipedia.org/wiki/NaN)**: A value that means 'not a number'.
- **[Legendre polynomials](https://en.wikipedia.org/wiki/Legendre_polynomials)**: The family with constant weight on -1 to 1.
- **[Chebyshev polynomials](https://en.wikipedia.org/wiki/Chebyshev_polynomials)**: Two families on -1 to 1; the first kind uses T and the second kind uses U.
- **[Hermite polynomials](https://en.wikipedia.org/wiki/Hermite_polynomials)**: Families on the whole number line with bell-shaped weights; H and He use different scalings.
- **[Laguerre polynomials](https://en.wikipedia.org/wiki/Laguerre_polynomials)**: Families on 0 to infinity with a rapidly falling exponential weight.
- **[Gegenbauer polynomials](https://en.wikipedia.org/wiki/Gegenbauer_polynomials)**: A family on -1 to 1 whose weight has the same shape at both ends.
- **[Jacobi polynomials](https://en.wikipedia.org/wiki/Jacobi_polynomials)**: A family on -1 to 1 with separate shape parameters for the two ends.
- **[parameter](https://en.wikipedia.org/wiki/Parameter)**: A number that selects a member of a set of families or changes its shape.
- **[coefficient](https://en.wikipedia.org/wiki/Coefficient)**: A factor multiplying a term; recurrence coefficients link orders, and series coefficients multiply polynomials.
- **[integral](https://en.wikipedia.org/wiki/Integral)**: The accumulated area, with sign, over a range.
- **[integrand](https://en.wikipedia.org/wiki/Integrand)**: The function being integrated.
- **[support](https://en.wikipedia.org/wiki/Support_(mathematics))**: The range where the weight contributes to the integral.
- **[symmetry](https://en.wikipedia.org/wiki/Even_and_odd_functions)**: Here, a weight has the same value at x and -x.
- **[orthonormal](https://en.wikipedia.org/wiki/Orthonormality)**: Orthogonal polynomials scaled so each has weighted squared integral 1; this differs from monic scaling.
- **[normalization](https://en.wikipedia.org/wiki/Orthogonal_polynomials)**: The choice of scale for each polynomial.
- **[closed formula](https://en.wikipedia.org/wiki/Closed-form_expression)**: An expression that computes a result directly without an iterative search.
- **[Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method)**: Updates that use a value and slope to move a guess toward a zero.
- **[zero or root](https://en.wikipedia.org/wiki/Zero_of_a_function)**: A point where a function has value 0.
- **[convergence](https://en.wikipedia.org/wiki/Iterative_method)**: The approach to a result closely enough to meet the method's stopping rule.
- **[Jacobi matrix](https://en.wikipedia.org/wiki/Jacobi_operator)**: A symmetric matrix made from monic recurrence coefficients, with entries only on three central diagonals.
- **[implicit QL iteration](https://en.wikipedia.org/wiki/QR_algorithm)**: A repeated matrix calculation that finds eigenvalues using an [orthogonal factor](https://en.wikipedia.org/wiki/Orthogonal_matrix) and a lower [triangular factor](https://en.wikipedia.org/wiki/Triangular_matrix); implicit updates avoid storing the full factors.
- **[plane rotation](https://en.wikipedia.org/wiki/Givens_rotation)**: A rotation in two coordinates that removes a matrix entry while preserving lengths.
- **[Christoffel weights](https://en.wikipedia.org/wiki/Gaussian_quadrature)**: Weights obtained from a sum of squared orthonormal polynomial values at each node.
- **[residual](https://en.wikipedia.org/wiki/Residual_(numerical_analysis))**: The part left after the contributions already represented have been subtracted.
- **[norm](https://en.wikipedia.org/wiki/Norm_(mathematics))**: A measure of size; a weighted residual norm uses the supplied point masses.
- **[weighted mean](https://en.wikipedia.org/wiki/Weighted_arithmetic_mean)**: An average in which each entry contributes according to its weight.
- **[series](https://en.wikipedia.org/wiki/Series_(mathematics))**: Here, a finite sum of polynomial terms, each multiplied by its coefficient.
- **[cosine and sine](https://en.wikipedia.org/wiki/Trigonometric_functions)**: Functions of an angle; the rule formulas use angles in [radians](https://en.wikipedia.org/wiki/Radian).
- **[exponential](https://en.wikipedia.org/wiki/Exponential_function)**: The function exp(x), which raises the constant e to the power x.
- **[overflow](https://en.wikipedia.org/wiki/Arithmetic_overflow)**: A computed size that exceeds what the chosen number type can hold; polynomial evaluation can return infinity.
- **[rounding](https://en.wikipedia.org/wiki/Rounding)**: Replacing a number by a nearby value that the number type can store.
- **<abbr title="Neither infinite nor NaN.">finite</abbr>**: Neither infinite nor NaN.
- **[accuracy](https://en.wikipedia.org/wiki/Accuracy_and_precision)**: How close a computed value is to the intended value; an input limit alone does not promise accuracy.
- **[differential equation](https://en.wikipedia.org/wiki/Differential_equation)**: An equation involving a function and its derivatives.
- **<abbr title="Caller-provided entries that a routine may overwrite while computing.">scratch space</abbr>**: Caller-provided entries that a routine may overwrite while computing.
- **<abbr title="The amount assigned to a point, or the total integral of a weight.">mass</abbr>**: The amount assigned to a point, or the total integral of a weight.
- **[dimensionless](https://en.wikipedia.org/wiki/Dimensionless_quantity)**: Having no physical unit; the input descriptions say when this applies.
- **[endpoint](https://en.wikipedia.org/wiki/Interval_(mathematics))**: The left or right end of an interval.
- **<abbr title="One pass of QL updates through the active matrix entries.">QL sweep</abbr>**: One pass of QL updates through the active matrix entries.
- **<abbr title="In formulas, sqrt means square root, exp means exponential, pi is the circle constant, and ^ means a power.">sqrt, exp, pi and ^</abbr>**: In formulas, sqrt means square root, exp means exponential, pi is the circle constant, and ^ means a power.

## How the parts fit together

![Boxes and arrows: discrete measures make recurrence coefficients, which feed gauss_from_recurrence in the Gauss rules group; ready-made Gauss rules are an alternative; polynomial values and series sums stand apart.](../images/function-map.svg)

*Illustration, not to scale. It shows the links between function groups, not a data format.*

- **Polynomial values** ([section](#polynomial-values)). Each family has three functions: one value, a value with its slope, and all orders. Call `Family::check` first if the family has shape parameters.
- **Usual call order for a Gauss rule.** Pick your family. Call `Family::check` ([section](#familycheck)) for the shape parameters. Call the ready-made function, such as [`gauss_legendre`](#gauss_legendre), with two output slices of the same nonzero length. Read the nodes and weights from the slices.
- **Rules for your own weight.** Make recurrence coefficients with [`recurrence_table`](#recurrence_table) (for a known family) or with [`stieltjes`](#stieltjes) or [`lanczos`](#lanczos) (for weighted points). Their results feed [`gauss_from_recurrence`](#gauss_from_recurrence).
- **Alternatives.** [`lanczos`](#lanczos) is an alternative to [`stieltjes`](#stieltjes) when `stieltjes` loses digits. A ready-made rule is an alternative to `gauss_from_recurrence` when your weight matches a family.
- **Series sums** ([section](#series-sums)). Use [`chebyshev_series`](#chebyshev_series) or [`legendre_series`](#legendre_series) after you have a factor for each polynomial. They do not need the other groups.
The plain name takes `f64`, or `f32` when `T` is `f32`: `legendre_p(2, 0.5)` gives `-0.125`, and `legendre_p(2, 0.5_f32)` gives `-0.125` as an `f32`. This release has no separate `_f32` function; the `f32` column of `docs/number-forms.tsv` names the forms of each function. `name_u` takes measured numbers with their uncertainty and gives an uncertain result; `legendre_p_u` is one example. `name_ratio` takes integers and exact ratios: `legendre_p_ratio(2, (1, 2))` gives `-0.125`. The ratio is rounded one time to `f64`, so the result is exact when the value is an `f64` number. A 64-bit integer that `f64` cannot hold, such as `9_007_199_254_740_993_i64`, is an error, not a rounded value. The file `docs/number-forms.tsv` has the list of the forms of all functions.

## Polynomial values

Each family has three functions: one for a single value, one for the value and the slope, and one for a whole list of orders.

### legendre_p

**In plain words:** Tells you the value of the Legendre polynomial of order `n` at the point `x`. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.

**More detail:** Legendre polynomials use the constant weight 1 on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. Only the two preceding values are kept as the order advances. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`legendre_p_with_derivative`](#legendre_p_with_derivative) for the value and slope together. Choose [`legendre_p_all`](#legendre_p_all) for many orders at the same point.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.1, Table 18.9.1; read 2026-11-29` (formula; read directly); NIST Digital Library of Mathematical Functions (DLMF), `Table 18.3.1; read 2026-11-29` (range; read directly). Method notes: [docs/methods/legendre.md](../methods/legendre.md#legendre_p). Status: complete.

**Uncertain form:** [`legendre_p_u`](#legendre_p_u) takes one `Measured` number for each real input, with `n` as a plain whole number. It has no input limit, so it gives no `near_limit` warning. It has no jump: an output is unavailable only on overflow, with the reason.

### legendre_p_with_derivative

**In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**More detail:** Legendre polynomials use the constant weight 1 on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. The slope comes from differentiating the same recurrence without dividing by an endpoint factor. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`legendre_p`](#legendre_p) when you only need the value. Use [`gauss_legendre`](#gauss_legendre) to get integration nodes and weights for this family.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.15 (with alpha = beta = 0 through 18.9.19); read 2026-11-29` (see-also; read directly). Method notes: [docs/methods/legendre.md](../methods/legendre.md#legendre_p_with_derivative). Status: complete.

**Uncertain form:** [`legendre_p_with_derivative_u`](#legendre_p_with_derivative_u) takes one `Measured` number for each real input, with `n` as a plain whole number. It has no input limit, so it gives no `near_limit` warning. It has no jump: an output is unavailable only on overflow, with the reason.

### legendre_p_all

**In plain words:** Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**More detail:** Legendre polynomials use the constant weight 1 on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. One forward pass writes each order into the matching output entry. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`legendre_p`](#legendre_p) for one order. Choose [`legendre_p_with_derivative`](#legendre_p_with_derivative) when you also need the slope.

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** the same method as [`legendre_p`](#legendre_p). Status: complete.

**Uncertain form:** `legendre_p_all` takes plain numbers only. It has no uncertain form.

### chebyshev_t

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

**More detail:** Chebyshev polynomials of the first kind use the weight `1 / sqrt(1 - x^2)` on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. Only the two preceding values are kept as the order advances. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`chebyshev_t_with_derivative`](#chebyshev_t_with_derivative) for the value and slope together. Choose [`chebyshev_t_all`](#chebyshev_t_all) for many orders at the same point.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.1, Table 18.9.1; read 2026-11-29` (formula; read directly); NIST Digital Library of Mathematical Functions (DLMF), `Table 18.3.1; read 2026-11-29` (range; read directly). Method notes: [docs/methods/chebyshev.md](../methods/chebyshev.md#chebyshev_t). Status: complete.

**Uncertain form:** [`chebyshev_t_u`](#chebyshev_t_u) takes one `Measured` number for each real input, with `n` as a plain whole number. It has no input limit, so it gives no `near_limit` warning. It has no jump: an output is unavailable only on overflow, with the reason.

### chebyshev_t_with_derivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**More detail:** Chebyshev polynomials of the first kind use the weight `1 / sqrt(1 - x^2)` on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. The slope comes from differentiating the same recurrence without dividing by an endpoint factor. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`chebyshev_t`](#chebyshev_t) when you only need the value. Use [`gauss_chebyshev_t`](#gauss_chebyshev_t) to get integration nodes and weights for this family.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.21; read 2026-11-29` (see-also; read directly). Method notes: [docs/methods/chebyshev.md](../methods/chebyshev.md#chebyshev_t_with_derivative). Status: complete.

**Uncertain form:** [`chebyshev_t_with_derivative_u`](#chebyshev_t_with_derivative_u) takes one `Measured` number for each real input, with `n` as a plain whole number. It has no input limit, so it gives no `near_limit` warning. It has no jump: an output is unavailable only on overflow, with the reason.

### chebyshev_t_all

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**More detail:** Chebyshev polynomials of the first kind use the weight `1 / sqrt(1 - x^2)` on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. One forward pass writes each order into the matching output entry. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`chebyshev_t`](#chebyshev_t) for one order. Choose [`chebyshev_t_with_derivative`](#chebyshev_t_with_derivative) when you also need the slope.

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** the same method as [`chebyshev_t`](#chebyshev_t). Status: complete.

**Uncertain form:** `chebyshev_t_all` takes plain numbers only. It has no uncertain form.

### chebyshev_u

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

**More detail:** Chebyshev polynomials of the second kind use the weight `sqrt(1 - x^2)` on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. Only the two preceding values are kept as the order advances. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`chebyshev_u_with_derivative`](#chebyshev_u_with_derivative) for the value and slope together. Choose [`chebyshev_u_all`](#chebyshev_u_all) for many orders at the same point.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.1, Table 18.9.1; read 2026-11-29` (formula; read directly); NIST Digital Library of Mathematical Functions (DLMF), `Table 18.3.1; read 2026-11-29` (range; read directly). Method notes: [docs/methods/chebyshev.md](../methods/chebyshev.md#chebyshev_u). Status: complete.

**Uncertain form:** There is no `chebyshev_u_u`. Use [`chebyshev_u_with_derivative_u`](#chebyshev_u_with_derivative_u); its value is the same as this call. See that entry for the limits and warnings.

### chebyshev_u_with_derivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**More detail:** Chebyshev polynomials of the second kind use the weight `sqrt(1 - x^2)` on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. The slope comes from differentiating the same recurrence without dividing by an endpoint factor. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`chebyshev_u`](#chebyshev_u) when you only need the value. Use [`gauss_chebyshev_u`](#gauss_chebyshev_u) to get integration nodes and weights for this family.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.19 with lambda = 1; read 2026-11-29` (see-also; read directly). Method notes: [docs/methods/chebyshev.md](../methods/chebyshev.md#chebyshev_u_with_derivative). Status: complete.

**Uncertain form:** [`chebyshev_u_with_derivative_u`](#chebyshev_u_with_derivative_u) takes one `Measured` number for each real input, with `n` as a plain whole number. It has no input limit, so it gives no `near_limit` warning. It has no jump: an output is unavailable only on overflow, with the reason.

### chebyshev_u_all

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**More detail:** Chebyshev polynomials of the second kind use the weight `sqrt(1 - x^2)` on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. One forward pass writes each order into the matching output entry. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`chebyshev_u`](#chebyshev_u) for one order. Choose [`chebyshev_u_with_derivative`](#chebyshev_u_with_derivative) when you also need the slope.

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** the same method as [`chebyshev_u`](#chebyshev_u). Status: complete.

**Uncertain form:** `chebyshev_u_all` takes plain numbers only. It has no uncertain form.

### hermite_h

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

**More detail:** The physicists' Hermite polynomials use the weight `exp(-x^2)` on the whole number line. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. Only the two preceding values are kept as the order advances. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`hermite_h_with_derivative`](#hermite_h_with_derivative) for the value and slope together. Choose [`hermite_h_all`](#hermite_h_all) for many orders at the same point.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Any finite number is allowed.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.1, Table 18.9.1; read 2026-11-29` (formula; read directly); NIST Digital Library of Mathematical Functions (DLMF), `Table 18.3.1; read 2026-11-29` (range; read directly). Method notes: [docs/methods/hermite.md](../methods/hermite.md#hermite_h). Status: complete.

**Uncertain form:** [`hermite_h_u`](#hermite_h_u) takes one `Measured` number for each real input, with `n` as a plain whole number. It has no input limit, so it gives no `near_limit` warning. It has no jump: an output is unavailable only on overflow, with the reason.

### hermite_h_with_derivative

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**More detail:** The physicists' Hermite polynomials use the weight `exp(-x^2)` on the whole number line. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. The slope comes from differentiating the same recurrence without dividing by an endpoint factor. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`hermite_h`](#hermite_h) when you only need the value. Use [`gauss_hermite`](#gauss_hermite) to get integration nodes and weights for this family.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Any finite number is allowed.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.25; read 2026-11-29` (see-also; read directly). Method notes: [docs/methods/hermite.md](../methods/hermite.md#hermite_h_with_derivative). Status: complete.

**Uncertain form:** [`hermite_h_with_derivative_u`](#hermite_h_with_derivative_u) takes one `Measured` number for each real input, with `n` as a plain whole number. It has no input limit, so it gives no `near_limit` warning. It has no jump: an output is unavailable only on overflow, with the reason.

### hermite_h_all

**In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**More detail:** The physicists' Hermite polynomials use the weight `exp(-x^2)` on the whole number line. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. One forward pass writes each order into the matching output entry. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`hermite_h`](#hermite_h) for one order. Choose [`hermite_h_with_derivative`](#hermite_h_with_derivative) when you also need the slope.

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** the same method as [`hermite_h`](#hermite_h). Status: complete.

**Uncertain form:** `hermite_h_all` takes plain numbers only. It has no uncertain form.

### hermite_he

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems with the bell curve of statistics.

**More detail:** The probabilists' Hermite polynomials use the weight `exp(-x^2 / 2)` on the whole number line. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. Only the two preceding values are kept as the order advances. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`hermite_he_with_derivative`](#hermite_he_with_derivative) for the value and slope together. Choose [`hermite_he_all`](#hermite_he_all) for many orders at the same point.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Any finite number is allowed.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.1, Table 18.9.1; read 2026-11-29` (formula; read directly); NIST Digital Library of Mathematical Functions (DLMF), `Table 18.3.1; read 2026-11-29` (range; read directly). Method notes: [docs/methods/hermite.md](../methods/hermite.md#hermite_he). Status: complete.

**Uncertain form:** [`hermite_he_u`](#hermite_he_u) takes one `Measured` number for each real input, with `n` as a plain whole number. It has no input limit, so it gives no `near_limit` warning. It has no jump: an output is unavailable only on overflow, with the reason.

### hermite_he_with_derivative

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**More detail:** The probabilists' Hermite polynomials use the weight `exp(-x^2 / 2)` on the whole number line. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. The slope comes from differentiating the same recurrence without dividing by an endpoint factor. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`hermite_he`](#hermite_he) when you only need the value. Use [`gauss_hermite_e`](#gauss_hermite_e) to get integration nodes and weights for this family.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Any finite number is allowed.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.27; read 2026-11-29` (see-also; read directly). Method notes: [docs/methods/hermite.md](../methods/hermite.md#hermite_he_with_derivative). Status: complete.

**Uncertain form:** [`hermite_he_with_derivative_u`](#hermite_he_with_derivative_u) takes one `Measured` number for each real input, with `n` as a plain whole number. It has no input limit, so it gives no `near_limit` warning. It has no jump: an output is unavailable only on overflow, with the reason.

### hermite_he_all

**In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**More detail:** The probabilists' Hermite polynomials use the weight `exp(-x^2 / 2)` on the whole number line. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. One forward pass writes each order into the matching output entry. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`hermite_he`](#hermite_he) for one order. Choose [`hermite_he_with_derivative`](#hermite_he_with_derivative) when you also need the slope.

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** the same method as [`hermite_he`](#hermite_he). Status: complete.

**Uncertain form:** `hermite_he_all` takes plain numbers only. It has no uncertain form.

### laguerre_l

**In plain words:** Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

**More detail:** Laguerre polynomials use the weight `exp(-x)` from 0 to infinity. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. Only the two preceding values are kept as the order advances. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`laguerre_l_with_derivative`](#laguerre_l_with_derivative) for the value and slope together. Choose [`laguerre_l_all`](#laguerre_l_all) for many orders at the same point.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.1, Table 18.9.1; read 2026-11-29` (formula; read directly); NIST Digital Library of Mathematical Functions (DLMF), `Table 18.3.1; read 2026-11-29` (range; read directly). Method notes: [docs/methods/laguerre.md](../methods/laguerre.md#laguerre_l). Status: complete.

**Uncertain form:** [`laguerre_l_u`](#laguerre_l_u) takes one `Measured` number for each real input, with `n` as a plain whole number. It has no input limit, so it gives no `near_limit` warning. It has no jump: an output is unavailable only on overflow, with the reason.

### laguerre_l_with_derivative

**In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**More detail:** Laguerre polynomials use the weight `exp(-x)` from 0 to infinity. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. The slope comes from differentiating the same recurrence without dividing by an endpoint factor. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`laguerre_l`](#laguerre_l) when you only need the value. Use [`gauss_laguerre`](#gauss_laguerre) to get integration nodes and weights for this family.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.23; read 2026-11-29` (see-also; read directly). Method notes: [docs/methods/laguerre.md](../methods/laguerre.md#laguerre_l_with_derivative). Status: complete.

**Uncertain form:** [`laguerre_l_with_derivative_u`](#laguerre_l_with_derivative_u) takes one `Measured` number for each real input, with `n` as a plain whole number. It has no input limit, so it gives no `near_limit` warning. It has no jump: an output is unavailable only on overflow, with the reason.

### laguerre_l_all

**In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**More detail:** Laguerre polynomials use the weight `exp(-x)` from 0 to infinity. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. One forward pass writes each order into the matching output entry. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`laguerre_l`](#laguerre_l) for one order. Choose [`laguerre_l_with_derivative`](#laguerre_l_with_derivative) when you also need the slope.

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** the same method as [`laguerre_l`](#laguerre_l). Status: complete.

**Uncertain form:** `laguerre_l_all` takes plain numbers only. It has no uncertain form.

### gen_laguerre_l

**In plain words:** Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.

**More detail:** Generalized Laguerre polynomials use the weight `x^alpha exp(-x)` from 0 to infinity. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. Only the two preceding values are kept as the order advances. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`gen_laguerre_l_with_derivative`](#gen_laguerre_l_with_derivative) for the value and slope together. Choose [`gen_laguerre_l_all`](#gen_laguerre_l_all) for many orders at the same point.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`alpha`**: the shape parameter. It is a number with no unit. It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial.
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `alpha` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.1, Table 18.9.1; read 2026-11-29` (formula; read directly); NIST Digital Library of Mathematical Functions (DLMF), `Table 18.3.1; read 2026-11-29` (range; read directly). Method notes: [docs/methods/laguerre.md](../methods/laguerre.md#gen_laguerre_l). Status: complete.

**Uncertain form:** [`gen_laguerre_l_u`](#gen_laguerre_l_u) takes one `Measured` number for each real input, with `n` as a plain whole number. `alpha` must stay above -1. It gives a `near_limit` warning that names the input when the value plus or minus 2 standard deviations of `lambda`, `alpha` or `beta` leaves that range. It has no jump: an output is unavailable only on overflow, with the reason.

### gen_laguerre_l_with_derivative

**In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**More detail:** Generalized Laguerre polynomials use the weight `x^alpha exp(-x)` from 0 to infinity. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. The slope comes from differentiating the same recurrence without dividing by an endpoint factor. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`gen_laguerre_l`](#gen_laguerre_l) when you only need the value. Use [`gauss_gen_laguerre`](#gauss_gen_laguerre) to get integration nodes and weights for this family.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`alpha`**: the shape parameter. It is a number with no unit. It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial.
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `alpha` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.23; read 2026-11-29` (see-also; read directly). Method notes: [docs/methods/laguerre.md](../methods/laguerre.md#gen_laguerre_l_with_derivative). Status: complete.

**Uncertain form:** [`gen_laguerre_l_with_derivative_u`](#gen_laguerre_l_with_derivative_u) takes one `Measured` number for each real input, with `n` as a plain whole number. `alpha` must stay above -1. It gives a `near_limit` warning that names the input when the value plus or minus 2 standard deviations of `lambda`, `alpha` or `beta` leaves that range. It has no jump: an output is unavailable only on overflow, with the reason.

### gen_laguerre_l_all

**In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**More detail:** Generalized Laguerre polynomials use the weight `x^alpha exp(-x)` from 0 to infinity. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. One forward pass writes each order into the matching output entry. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`gen_laguerre_l`](#gen_laguerre_l) for one order. Choose [`gen_laguerre_l_with_derivative`](#gen_laguerre_l_with_derivative) when you also need the slope.

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`alpha`**: the shape parameter. It is a number with no unit. It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial.
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `alpha` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** the same method as [`gen_laguerre_l`](#gen_laguerre_l). Status: complete.

**Uncertain form:** `gen_laguerre_l_all` takes plain numbers only. It has no uncertain form.

### gegenbauer_c

**In plain words:** Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.

**More detail:** Gegenbauer polynomials use the weight `(1 - x^2)^(lambda - 1/2)` on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. Only the two preceding values are kept as the order advances. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`gegenbauer_c_with_derivative`](#gegenbauer_c_with_derivative) for the value and slope together. Choose [`gegenbauer_c_all`](#gegenbauer_c_all) for many orders at the same point.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`lambda`**: the shape parameter. It is a number with no unit. It must be finite, greater than -1/2 and not 0.
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `lambda` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.1, Table 18.9.1; read 2026-11-29` (formula; read directly); NIST Digital Library of Mathematical Functions (DLMF), `Table 18.3.1; read 2026-11-29` (range; read directly). Method notes: [docs/methods/gegenbauer.md](../methods/gegenbauer.md#gegenbauer_c). Status: complete.

**Uncertain form:** [`gegenbauer_c_u`](#gegenbauer_c_u) takes one `Measured` number for each real input, with `n` as a plain whole number. `lambda` must stay above -0.5 and not be 0. It gives a `near_limit` warning that names the input when the value plus or minus 2 standard deviations of `lambda`, `alpha` or `beta` leaves that range. It has no jump: an output is unavailable only on overflow, with the reason.

### gegenbauer_c_with_derivative

**In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**More detail:** Gegenbauer polynomials use the weight `(1 - x^2)^(lambda - 1/2)` on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. The slope comes from differentiating the same recurrence without dividing by an endpoint factor. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`gegenbauer_c`](#gegenbauer_c) when you only need the value. Use [`gauss_gegenbauer`](#gauss_gegenbauer) to get integration nodes and weights for this family.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`lambda`**: the shape parameter. It is a number with no unit. It must be finite, greater than -1/2 and not 0.
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `lambda` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.19; read 2026-11-29` (see-also; read directly). Method notes: [docs/methods/gegenbauer.md](../methods/gegenbauer.md#gegenbauer_c_with_derivative). Status: complete.

**Uncertain form:** [`gegenbauer_c_with_derivative_u`](#gegenbauer_c_with_derivative_u) takes one `Measured` number for each real input, with `n` as a plain whole number. `lambda` must stay above -0.5 and not be 0. It gives a `near_limit` warning that names the input when the value plus or minus 2 standard deviations of `lambda`, `alpha` or `beta` leaves that range. It has no jump: an output is unavailable only on overflow, with the reason.

### gegenbauer_c_all

**In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**More detail:** Gegenbauer polynomials use the weight `(1 - x^2)^(lambda - 1/2)` on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. One forward pass writes each order into the matching output entry. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`gegenbauer_c`](#gegenbauer_c) for one order. Choose [`gegenbauer_c_with_derivative`](#gegenbauer_c_with_derivative) when you also need the slope.

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`lambda`**: the shape parameter. It is a number with no unit. It must be finite, greater than -1/2 and not 0.
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `lambda` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** the same method as [`gegenbauer_c`](#gegenbauer_c). Status: complete.

**Uncertain form:** `gegenbauer_c_all` takes plain numbers only. It has no uncertain form.

### jacobi_p

**In plain words:** Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

**More detail:** Jacobi polynomials use the weight `(1 - x)^alpha (1 + x)^beta` on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. Only the two preceding values are kept as the order advances. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`jacobi_p_with_derivative`](#jacobi_p_with_derivative) for the value and slope together. Choose [`jacobi_p_all`](#jacobi_p_all) for many orders at the same point.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`alpha`**: the first shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`beta`**: the second shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `alpha` is NaN, infinite or outside its allowed range.
- `beta` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.1, Table 18.9.1; read 2026-11-29` (formula; read directly); NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.2; read 2026-11-29` (formula; read directly); NIST Digital Library of Mathematical Functions (DLMF), `Table 18.3.1; read 2026-11-29` (range; read directly). Method notes: [docs/methods/jacobi.md](../methods/jacobi.md#jacobi_p). Status: complete.

**Uncertain form:** [`jacobi_p_u`](#jacobi_p_u) takes one `Measured` number for each real input, with `n` as a plain whole number. `alpha` and `beta` must stay above -1. It gives a `near_limit` warning that names the input when the value plus or minus 2 standard deviations of `lambda`, `alpha` or `beta` leaves that range. It has no jump: an output is unavailable only on overflow, with the reason.

### jacobi_p_with_derivative

**In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**More detail:** Jacobi polynomials use the weight `(1 - x)^alpha (1 + x)^beta` on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. The slope comes from differentiating the same recurrence without dividing by an endpoint factor. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`jacobi_p`](#jacobi_p) when you only need the value. Use [`gauss_jacobi`](#gauss_jacobi) to get integration nodes and weights for this family.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`alpha`**: the first shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`beta`**: the second shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `alpha` is NaN, infinite or outside its allowed range.
- `beta` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.15; read 2026-11-29` (see-also; read directly). Method notes: [docs/methods/jacobi.md](../methods/jacobi.md#jacobi_p_with_derivative). Status: complete.

**Uncertain form:** [`jacobi_p_with_derivative_u`](#jacobi_p_with_derivative_u) takes one `Measured` number for each real input, with `n` as a plain whole number. `alpha` and `beta` must stay above -1. It gives a `near_limit` warning that names the input when the value plus or minus 2 standard deviations of `lambda`, `alpha` or `beta` leaves that range. It has no jump: an output is unavailable only on overflow, with the reason.

### jacobi_p_all

**In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**More detail:** Jacobi polynomials use the weight `(1 - x)^alpha (1 + x)^beta` on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. One forward pass writes each order into the matching output entry. Every finite `x` is accepted, and large results can overflow to infinity.

**How it fits:** Choose [`jacobi_p`](#jacobi_p) for one order. Choose [`jacobi_p_with_derivative`](#jacobi_p_with_derivative) when you also need the slope.

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`alpha`**: the first shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`beta`**: the second shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `alpha` is NaN, infinite or outside its allowed range.
- `beta` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

**Sources:** the same method as [`jacobi_p`](#jacobi_p). Status: complete.

**Uncertain form:** `jacobi_p_all` takes plain numbers only. It has no uncertain form.

## Recurrence coefficients

A recurrence coefficient pair links one order of a family to the next. You need these pairs to build your own Gauss rule.

### recurrence_coefficients

**In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

**More detail:** Each pair describes how to build the next monic polynomial from the two before it. [Closed formulas](https://en.wikipedia.org/wiki/Closed-form_expression) give the pair directly for the chosen family and index. At index 0, `beta` is the integral of the weight. For a symmetric family, `alpha` is exactly 0.

**How it fits:** Use [`Family::check`](#familycheck) to check the family parameters. Use [`recurrence_table`](#recurrence_table) when you need several consecutive pairs.

**Inputs:**

- **`family`**: the family, as a `Family` value (for example `Family::Legendre` or `Family::Jacobi { alpha, beta }`). Its shape parameters have no unit. Laguerre and Jacobi need `alpha` and Jacobi needs `beta`, each finite and greater than -1. Gegenbauer needs `lambda`, finite, greater than -1/2 and not 0.
- **`k`**: the step. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).

**Result:** A pair `(alpha, beta)` of numbers of the same type as the shape parameters of `family`.

**It fails when:**

- `k` is above `MAX_ORDER`.
- A shape parameter of `family` is NaN, infinite or outside its allowed range.

**Method:** It uses closed formulas for each family.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29` (formula; read directly); NIST Digital Library of Mathematical Functions (DLMF), `Table 18.3.1; read 2026-11-29` (range; read directly); NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.2; read 2026-11-29` (formula; read directly). Method notes: [docs/methods/recurrence.md](../methods/recurrence.md#recurrence_coefficients). Status: complete.

**Uncertain form:** [`recurrence_coefficients_u`](#recurrence_coefficients_u) takes one `Measured` number for each real input. `alpha`, `beta` and `lambda` keep their limits, and a `near_limit` warning names the input when the value plus or minus 2 standard deviations leaves its range. No jump: an output is unavailable only on overflow.

### recurrence_table

**In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

**More detail:** The output lists describe successive steps of the monic recurrence. [Closed formulas](https://en.wikipedia.org/wiki/Closed-form_expression) compute each pair without building polynomial values. The first `beta` entry is the total integral of the weight. The caller supplies both lists, so the function makes no memory requests.

**How it fits:** Pass equal-length lists and a family that passes [`Family::check`](#familycheck). Feed the table to [`gauss_from_recurrence`](#gauss_from_recurrence) to build a rule.

**Inputs:**

- **`family`**: the family, as a `Family` value (for example `Family::Legendre` or `Family::Jacobi { alpha, beta }`). Its shape parameters have no unit. Laguerre and Jacobi need `alpha` and Jacobi needs `beta`, each finite and greater than -1. Gegenbauer needs `lambda`, finite, greater than -1/2 and not 0.
- **`alpha`**: the list that receives the first number of each pair. It must have 1 or more entries, and at most 1,048,577.
- **`beta`**: the list that receives the second number of each pair. It must have the same length as `alpha`.

**Result:** Nothing. On success, `alpha[k]` and `beta[k]` hold the pair for step `k`.

**It fails when:**

- `alpha` is empty.
- `alpha` has more than 1,048,577 entries.
- `beta` and `alpha` have different lengths.
- A shape parameter of `family` is NaN, infinite or outside its allowed range.

**Method:** It uses closed formulas for each family.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29` (formula; read directly); NIST Digital Library of Mathematical Functions (DLMF), `Table 18.3.1; read 2026-11-29` (range; read directly); NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.2; read 2026-11-29` (formula; read directly). Method notes: [docs/methods/recurrence.md](../methods/recurrence.md#recurrence_table). Status: complete.

**Uncertain form:** `recurrence_table` takes plain numbers only. It has no uncertain form.

## Gauss rules

A Gauss rule is a list of points (nodes) and factors (weights). To integrate, you compute your function at each node, multiply by its weight and add. The number of nodes is the length of the slice that you give.

### gauss_legendre

**In plain words:** Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.

**More detail:** The nodes are the zeros of the Legendre polynomial of the requested order. [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method) move each guess using the polynomial value and slope. The slope also determines the weight at each node. The nodes come out in increasing order on -1 to 1.

**How it fits:** [`legendre_p_with_derivative`](#legendre_p_with_derivative) supplies the values used in the node search. Choose [`gauss_lobatto_legendre`](#gauss_lobatto_legendre) when both ends must be nodes.

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` has a different length than `nodes`.
- The method does not converge.

**Method:** It refines each node with Newton steps on the Legendre polynomial.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eq. 3.5.21; read 2026-11-29` (formula; read directly). Method notes: [docs/methods/gauss_legendre.md](../methods/gauss_legendre.md#gauss_legendre). Status: complete.

**Uncertain form:** `gauss_legendre` takes plain numbers only. It has no uncertain form.

### gauss_chebyshev_t

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.

**More detail:** The rule includes the weight `1 / sqrt(1 - x^2)` on -1 to 1. [Closed formulas](https://en.wikipedia.org/wiki/Closed-form_expression) place the nodes using cosine values. All node weights equal `pi / n`, where `n` is the number of nodes. Apply the returned weights without applying the weight function again.

**How it fits:** [`chebyshev_t`](#chebyshev_t) evaluates the polynomial whose zeros are these nodes. Choose [`gauss_chebyshev_u`](#gauss_chebyshev_u) for the second-kind weight.

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` has a different length than `nodes`.

**Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eqs. 3.5.22, 3.5.23, 3.5.24; read 2026-11-29` (formula; read directly). Method notes: [docs/methods/gauss_chebyshev.md](../methods/gauss_chebyshev.md#gauss_chebyshev_t). Status: complete.

**Uncertain form:** `gauss_chebyshev_t` takes plain numbers only. It has no uncertain form.

### gauss_chebyshev_u

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.

**More detail:** The rule includes the weight `sqrt(1 - x^2)` on -1 to 1. [Closed formulas](https://en.wikipedia.org/wiki/Closed-form_expression) place the nodes using cosine values. Squared sine values set the weights, so they vary between nodes. Apply the returned weights without applying the weight function again.

**How it fits:** [`chebyshev_u`](#chebyshev_u) evaluates the polynomial whose zeros are these nodes. Choose [`gauss_chebyshev_t`](#gauss_chebyshev_t) for the first-kind weight.

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` has a different length than `nodes`.

**Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eqs. 3.5.22, 3.5.23, 3.5.24; read 2026-11-29` (formula; read directly). Method notes: [docs/methods/gauss_chebyshev.md](../methods/gauss_chebyshev.md#gauss_chebyshev_u). Status: complete.

**Uncertain form:** `gauss_chebyshev_u` takes plain numbers only. It has no uncertain form.

### gauss_lobatto_legendre

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.

**More detail:** The rule fixes nodes at -1 and 1 and finds only the inner nodes. [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method) search for zeros of the slope of a Legendre polynomial. With exactly 2 nodes, there are no inner nodes to find. The iteration limit is 64 steps for each inner node.

**How it fits:** Choose [`gauss_legendre`](#gauss_legendre) when neither endpoint must be included. Choose [`gauss_radau_legendre`](#gauss_radau_legendre) when only the left endpoint is required.

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. It needs at least 2 nodes.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` has a different length than `nodes`.
- `nodes` has exactly 1 entry.
- The Newton steps do not converge in 64 steps. Then the outputs may be partly written.

**Method:** It finds the inner nodes with Newton steps on the slope of a Legendre polynomial.

**Sources:** no published source cited. Method notes: [docs/methods/gauss_lobatto.md](../methods/gauss_lobatto.md#gauss_lobatto_legendre). Status: gap: no source read for the Lobatto and Radau formulas, and no full derivation yet.

**Uncertain form:** `gauss_lobatto_legendre` takes plain numbers only. It has no uncertain form.

### gauss_radau_legendre

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.

**More detail:** The rule fixes the leftmost node at -1. [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method) find the remaining zeros of the sum of two consecutive Legendre polynomials. With exactly 1 node, the fixed node alone gives the rule. The iteration limit is 64 steps for each node being found.

**How it fits:** Choose [`gauss_lobatto_legendre`](#gauss_lobatto_legendre) when both endpoints must be included. Choose [`gauss_legendre`](#gauss_legendre) when neither endpoint is required.

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. One node is allowed.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` has a different length than `nodes`.
- The Newton steps do not converge in 64 steps. Then the outputs may be partly written.

**Method:** It finds the other nodes with Newton steps on a mix of two Legendre polynomials.

**Sources:** no published source cited. Method notes: [docs/methods/gauss_lobatto.md](../methods/gauss_lobatto.md#gauss_radau_legendre). Status: gap: no source read for the Lobatto and Radau formulas, and no full derivation yet.

**Uncertain form:** `gauss_radau_legendre` takes plain numbers only. It has no uncertain form.

### gauss_hermite

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.

**More detail:** The rule includes the weight `exp(-x^2)` on the whole number line. The [Golub–Welsch method](https://en.wikipedia.org/wiki/Gaussian_quadrature#The_Golub%E2%80%93Welsch_algorithm) turns the family recurrence coefficients into nodes and weights. Newton refinement and Christoffel weights improve the computed rule. The nodes come out in increasing order. Apply the returned weights without applying the weight function again.

**How it fits:** [`recurrence_table`](#recurrence_table) supplies the family coefficients for a custom rule built with [`gauss_from_recurrence`](#gauss_from_recurrence). Compare [`gauss_hermite_e`](#gauss_hermite_e) when choosing the weight for your integral.

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.
- **`work`**: scratch space that the function overwrites. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` or `work` has a different length than `nodes`.
- The method does not converge, or a node or weight cannot be stored as a number of the chosen type.

**Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29` (formula; read directly); NIST Digital Library of Mathematical Functions (DLMF), `eq. 3.5.28; read 2026-11-29` (formula; read directly); Calculation of Gauss quadrature rules, `missing` (algorithm; not read). Method notes: [docs/methods/gauss_classical.md](../methods/gauss_classical.md#gauss_hermite). Status: complete.

**Uncertain form:** `gauss_hermite` takes plain numbers only. It has no uncertain form.

### gauss_hermite_e

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.

**More detail:** The rule includes the weight `exp(-x^2 / 2)` on the whole number line. The [Golub–Welsch method](https://en.wikipedia.org/wiki/Gaussian_quadrature#The_Golub%E2%80%93Welsch_algorithm) turns the family recurrence coefficients into nodes and weights. Newton refinement and Christoffel weights improve the computed rule. The nodes come out in increasing order. Apply the returned weights without applying the weight function again.

**How it fits:** [`recurrence_table`](#recurrence_table) supplies the family coefficients for a custom rule built with [`gauss_from_recurrence`](#gauss_from_recurrence). Compare [`gauss_hermite`](#gauss_hermite) when choosing the weight for your integral.

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.
- **`work`**: scratch space that the function overwrites. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` or `work` has a different length than `nodes`.
- The method does not converge, or a node or weight cannot be stored as a number of the chosen type.

**Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29` (formula; read directly); NIST Digital Library of Mathematical Functions (DLMF), `eq. 3.5.28; read 2026-11-29` (formula; read directly); Calculation of Gauss quadrature rules, `missing` (algorithm; not read). Method notes: [docs/methods/gauss_classical.md](../methods/gauss_classical.md#gauss_hermite_e). Status: complete.

**Uncertain form:** `gauss_hermite_e` takes plain numbers only. It has no uncertain form.

### gauss_laguerre

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.

**More detail:** The rule includes the weight `exp(-x)` from 0 to infinity. The [Golub–Welsch method](https://en.wikipedia.org/wiki/Gaussian_quadrature#The_Golub%E2%80%93Welsch_algorithm) turns the family recurrence coefficients into nodes and weights. Newton refinement and Christoffel weights improve the computed rule. The nodes come out in increasing order. Apply the returned weights without applying the weight function again.

**How it fits:** [`recurrence_table`](#recurrence_table) supplies the family coefficients for a custom rule built with [`gauss_from_recurrence`](#gauss_from_recurrence). Compare [`gauss_gen_laguerre`](#gauss_gen_laguerre) when choosing the weight for your integral.

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.
- **`work`**: scratch space that the function overwrites. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` or `work` has a different length than `nodes`.
- The method does not converge, or a node or weight cannot be stored as a number of the chosen type.

**Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29` (formula; read directly); NIST Digital Library of Mathematical Functions (DLMF), `eq. 3.5.27; read 2026-11-29` (formula; read directly); Calculation of Gauss quadrature rules, `missing` (algorithm; not read). Method notes: [docs/methods/gauss_classical.md](../methods/gauss_classical.md#gauss_laguerre). Status: complete.

**Uncertain form:** `gauss_laguerre` takes plain numbers only. It has no uncertain form.

### gauss_gen_laguerre

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. Use it when your integral has this kind of weight in it.

**More detail:** The rule includes the weight `x^alpha exp(-x)` from 0 to infinity. The [Golub–Welsch method](https://en.wikipedia.org/wiki/Gaussian_quadrature#The_Golub%E2%80%93Welsch_algorithm) turns the family recurrence coefficients into nodes and weights. Newton refinement and Christoffel weights improve the computed rule. The nodes come out in increasing order. Apply the returned weights without applying the weight function again.

**How it fits:** [`recurrence_table`](#recurrence_table) supplies the family coefficients for a custom rule built with [`gauss_from_recurrence`](#gauss_from_recurrence). Compare [`gauss_laguerre`](#gauss_laguerre) when choosing the weight for your integral.

**Inputs:**

- **`alpha`**: the shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.
- **`work`**: scratch space that the function overwrites. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` or `work` has a different length than `nodes`.
- `alpha` is NaN, infinite or outside its allowed range.
- The method does not converge, or a node or weight cannot be stored as a number of the chosen type.

**Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29` (formula; read directly); NIST Digital Library of Mathematical Functions (DLMF), `eq. 3.5.27; read 2026-11-29` (formula; read directly); Calculation of Gauss quadrature rules, `missing` (algorithm; not read). Method notes: [docs/methods/gauss_classical.md](../methods/gauss_classical.md#gauss_gen_laguerre). Status: complete.

**Uncertain form:** `gauss_gen_laguerre` takes plain numbers only. It has no uncertain form.

### gauss_gegenbauer

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.

**More detail:** The rule includes the weight `(1 - x^2)^(lambda - 1/2)` on -1 to 1. The [Golub–Welsch method](https://en.wikipedia.org/wiki/Gaussian_quadrature#The_Golub%E2%80%93Welsch_algorithm) turns the family recurrence coefficients into nodes and weights. Newton refinement and Christoffel weights improve the computed rule. The nodes come out in increasing order. Apply the returned weights without applying the weight function again.

**How it fits:** [`recurrence_table`](#recurrence_table) supplies the family coefficients for a custom rule built with [`gauss_from_recurrence`](#gauss_from_recurrence). Compare [`gauss_jacobi`](#gauss_jacobi) when choosing the weight for your integral.

**Inputs:**

- **`lambda`**: the shape parameter. It is a number with no unit. It must be finite, greater than -1/2 and not 0.
- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.
- **`work`**: scratch space that the function overwrites. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` or `work` has a different length than `nodes`.
- `lambda` is NaN, infinite or outside its allowed range.
- The method does not converge, or a node or weight cannot be stored as a number of the chosen type.

**Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29` (formula; read directly); Calculation of Gauss quadrature rules, `missing` (algorithm; not read). Method notes: [docs/methods/gauss_classical.md](../methods/gauss_classical.md#gauss_gegenbauer). Status: complete.

**Uncertain form:** `gauss_gegenbauer` takes plain numbers only. It has no uncertain form.

### gauss_jacobi

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.

**More detail:** The rule includes the weight `(1 - x)^alpha (1 + x)^beta` on -1 to 1. The [Golub–Welsch method](https://en.wikipedia.org/wiki/Gaussian_quadrature#The_Golub%E2%80%93Welsch_algorithm) turns the family recurrence coefficients into nodes and weights. Newton refinement and Christoffel weights improve the computed rule. The nodes come out in increasing order. Apply the returned weights without applying the weight function again.

**How it fits:** [`recurrence_table`](#recurrence_table) supplies the family coefficients for a custom rule built with [`gauss_from_recurrence`](#gauss_from_recurrence). Compare [`gauss_gegenbauer`](#gauss_gegenbauer) when choosing the weight for your integral.

**Inputs:**

- **`alpha`**: the first shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`beta`**: the second shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.
- **`work`**: scratch space that the function overwrites. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` or `work` has a different length than `nodes`.
- `alpha` or `beta` is NaN, infinite or outside its allowed range.
- The method does not converge, or a node or weight cannot be stored as a number of the chosen type.

**Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29` (formula; read directly); NIST Digital Library of Mathematical Functions (DLMF), `eq. 3.5.26; read 2026-11-29` (formula; read directly); Calculation of Gauss quadrature rules, `missing` (algorithm; not read). Method notes: [docs/methods/gauss_classical.md](../methods/gauss_classical.md#gauss_jacobi). Status: complete.

**Uncertain form:** `gauss_jacobi` takes plain numbers only. It has no uncertain form.

### gauss_from_recurrence

**In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

**More detail:** The monic coefficients define a symmetric Jacobi matrix. The [Golub–Welsch method](https://en.wikipedia.org/wiki/Gaussian_quadrature#The_Golub%E2%80%93Welsch_algorithm) finds the nodes from its eigenvalues. Implicit QL iteration carries only the matrix information needed for the rule. Newton refinement and Christoffel sums improve the small weights. The nodes come out in increasing order, and `beta[0]` sets the total weight.

**How it fits:** Obtain coefficients from [`recurrence_table`](#recurrence_table) for a known family or [`stieltjes`](#stieltjes) for weighted points. Choose [`gauss_legendre`](#gauss_legendre) directly for constant weight on -1 to 1.

**Inputs:**

- **`alpha`**: the first number of each recurrence pair. It has the unit of your variable. Each entry must be finite.
- **`beta`**: the second number of each recurrence pair. Entry 0 is the total mass; it sets the unit of the weights. Each entry must be finite and greater than 0. Give the monic form, not the orthonormal form.
- **`nodes`**, **`weights`** and **`work`**: lists that the caller makes. All five lists must have the same length, from 1 to 1,048,576. The nodes come out sorted.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `alpha` (the first list) is empty.
- The length is above 1,048,576.
- The five lists have different lengths.
- An entry of `alpha` is NaN or infinite, or an entry of `beta` is NaN, infinite or not above 0.
- The method uses more than 30 times the length of QL sweeps, a value overflows, or a node or weight cannot be stored.

**Method:** It finds the nodes as the eigenvalues of a small matrix that the coefficients make (Golub–Welsch method).

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29` (formula; read directly); Calculation of Gauss quadrature rules, `missing` (algorithm; not read). Method notes: [docs/methods/golub_welsch.md](../methods/golub_welsch.md#gauss_from_recurrence). Status: complete.

**Uncertain form:** `gauss_from_recurrence` takes plain numbers only. It has no uncertain form.

## Series sums

A series sum adds many polynomials of one family, each times its own factor. It is the usual way to store a smooth curve.

### chebyshev_series

**In plain words:** Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

**More detail:** The result is the sum of `coeffs[k] * T_k(x)` over the supplied entries. [Clenshaw summation](https://en.wikipedia.org/wiki/Clenshaw_algorithm) works backward through the coefficients with two running values. The first coefficient is added in full. Every finite `x` is accepted, but the accuracy bound applies only on -1 to 1. Large values can overflow without an error.

**How it fits:** Use [`chebyshev_t_all`](#chebyshev_t_all) to inspect the individual polynomial values. Choose [`legendre_series`](#legendre_series) when your coefficients belong to the Legendre family.

**Inputs:**

- **`coeffs`**: the factor of each polynomial; entry `k` goes with order `k`. They have the unit of the curve. It must have 1 or more entries. Each entry must be finite.
- **`x`**: the point. It has no unit. It must be finite. The accuracy limits hold for `x` from -1 to 1.

**Result:** The value of the sum, as a number of the same type as `x`.

**It fails when:**

- `coeffs` is empty.
- `coeffs` has more than 1,048,577 entries.
- An entry of `coeffs` is NaN or infinite.
- `x` is NaN or infinite.

**Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.1, Table 18.9.1; read 2026-11-29` (formula; read directly); A note on the summation of Chebyshev series, `missing` (see-also; not read). Method notes: [docs/methods/series.md](../methods/series.md#chebyshev_series). Status: complete.

**Uncertain form:** `uncertain::chebyshev_series_u` takes independent measured coefficients, a measured point and a caller work slice. It returns the plain value bit for bit and a first-order standard deviation in coefficient units; derivatives and variance use `f64`, with the standard deviation rounded to the input type.

### legendre_series

**In plain words:** Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

**More detail:** The result is the sum of `coeffs[k] * P_k(x)` over the supplied entries. [Clenshaw summation](https://en.wikipedia.org/wiki/Clenshaw_algorithm) works backward with the Legendre recurrence and two running values. The first coefficient is added in full. Every finite `x` is accepted, but the accuracy bound applies only on -1 to 1. Large values can overflow without an error.

**How it fits:** Use [`legendre_p_all`](#legendre_p_all) to inspect the individual polynomial values. Choose [`chebyshev_series`](#chebyshev_series) when your coefficients belong to the Chebyshev family.

**Inputs:**

- **`coeffs`**: the factor of each polynomial; entry `k` goes with order `k`. They have the unit of the curve. It must have 1 or more entries. Each entry must be finite.
- **`x`**: the point. It has no unit. It must be finite. The accuracy limits hold for `x` from -1 to 1.

**Result:** The value of the sum, as a number of the same type as `x`.

**It fails when:**

- `coeffs` is empty.
- `coeffs` has more than 1,048,577 entries.
- An entry of `coeffs` is NaN or infinite.
- `x` is NaN or infinite.

**Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.1, Table 18.9.1; read 2026-11-29` (formula; read directly); A note on the summation of Chebyshev series, `missing` (see-also; not read). Method notes: [docs/methods/series.md](../methods/series.md#legendre_series). Status: complete.

**Uncertain form:** `uncertain::legendre_series_u` takes independent measured coefficients, a measured point and a caller work slice. It returns the plain value bit for bit and a first-order standard deviation in coefficient units; derivatives and variance use `f64`, with the standard deviation rounded to the input type.

## Discrete measures

A discrete measure is a finite list of points, each with a mass. These two functions find the recurrence coefficients of such a list. You can then feed them to `gauss_from_recurrence`.

### stieltjes

**In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

**More detail:** The output describes monic polynomials for the supplied weighted points. The [discrete Stieltjes procedure](https://en.wikipedia.org/wiki/Orthogonal_polynomials) builds one polynomial at a time. A weighted mean gives `alpha`, and the squared size of the remaining part gives the next `beta`. Too few distinct points can make that size vanish. The first `beta` entry retains the total mass.

**How it fits:** Feed the output to [`gauss_from_recurrence`](#gauss_from_recurrence) to build a rule. Try [`lanczos`](#lanczos) when this procedure loses accuracy.

**Inputs:**

- **`nodes`**: the points, `N` of them, in the unit of your variable. Each must be finite. `N` is from 1 to 1,048,576.
- **`weights`**: the mass of each point, `N` of them. Each must be finite and greater than 0.
- **`alpha`** and **`beta`**: lists that receive the coefficients. They must have the same length, from 1 up to `N`.
- **`work`**: scratch space of exactly 2 times `N` entries.

**Result:** Nothing. On success, `alpha` and `beta` hold the coefficients. `beta[0]` is the total mass.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights`, `alpha`, `beta` or `work` has a wrong length.
- A node is NaN or infinite, or a weight is NaN, infinite or not above 0.
- A residual norm is not above 0 or is not finite. This happens when there are too few different points.

**Method:** It builds each polynomial from the two before it and measures its size with the weights (the discrete Stieltjes procedure).

**Sources:** Orthogonal Polynomials: Computation and Approximation, `missing` (algorithm; not read); NIST Digital Library of Mathematical Functions (DLMF), `eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29` (see-also; read directly). Method notes: [docs/methods/discrete.md](../methods/discrete.md#stieltjes). Status: gap: only books that were not read (read none) and no full derivation.

**Uncertain form:** `stieltjes` takes plain numbers only. It has no uncertain form.

### lanczos

**In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

**More detail:** The output describes monic polynomials for the same weighted points. The [Lanczos method](https://en.wikipedia.org/wiki/Lanczos_algorithm) reduces a matrix using plane rotations. These rotations combine points while retaining the recurrence information. The first `beta` entry retains the total mass. Both input and work arithmetic use the selected number type.

**How it fits:** This is an alternative to [`stieltjes`](#stieltjes) for the same data. Feed its coefficients to [`gauss_from_recurrence`](#gauss_from_recurrence) to build a rule.

**Inputs:**

- **`nodes`**: the points, `N` of them, in the unit of your variable. Each must be finite. `N` is from 1 to 1,048,576.
- **`weights`**: the mass of each point, `N` of them. Each must be finite and greater than 0.
- **`alpha`** and **`beta`**: lists that receive the coefficients. They must have the same length, from 1 up to `N`.
- **`work`**: scratch space of exactly 2 times `N` entries.

**Result:** Nothing. On success, `alpha` and `beta` hold the coefficients. `beta[0]` is the total mass.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights`, `alpha`, `beta` or `work` has a wrong length.
- A node is NaN or infinite, or a weight is NaN, infinite or not above 0.

**Method:** It turns the problem into a matrix and reduces it with plane rotations (the Lanczos method).

**Sources:** The numerically stable reconstruction of Jacobi matrices from spectral data, `missing` (algorithm; not read); Orthogonal Polynomials: Computation and Approximation, `missing` (algorithm; not read); NIST Digital Library of Mathematical Functions (DLMF), `eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29` (see-also; read directly). Method notes: [docs/methods/discrete.md](../methods/discrete.md#lanczos). Status: gap: only books that were not read (read none) and no full derivation.

**Uncertain form:** `lanczos` takes plain numbers only. It has no uncertain form.

## The `Family` type

`Family` names one of the families. Its methods help you check a family before you use it.

In the Office.js Excel add-in, `ORTHOPOLY.FAMILY_CHECK(code, a, b)` returns 1 when the shape parameters are valid, and `ORTHOPOLY.FAMILY_IS_SYMMETRIC(code, a, b)` returns 1 or 0 for symmetry. See the [Excel family check](../excel.md#family_check) and [symmetry query](../excel.md#family_is_symmetric) for the family codes. The support query has no numeric worksheet equivalent because unbounded families require infinite endpoints.

### Family::check

**In plain words:** Tells you if the shape parameters of a family are allowed. Use it before you build a rule.

**More detail:** The check compares each shape parameter with its permitted bounds. Each parameter controls the shape of the family rather than the evaluation point. Every parameter must be finite, and equality at an excluded bound fails. Families without shape parameters always pass.

**How it fits:** Call this before [`Family::support`](#familysupport) or [`Family::is_symmetric`](#familyis_symmetric) when the parameters may be invalid. [`recurrence_table`](#recurrence_table) also checks its family before computing.

**Inputs:**

- **`self`**: the family. Shape parameters have no unit. Laguerre and Jacobi need `alpha` greater than -1, and Jacobi needs `beta` greater than -1. Gegenbauer needs `lambda` greater than -1/2 and not 0. All must be finite.

**Result:** Nothing on success.

**It fails when:**

- A shape parameter is NaN, infinite or outside its allowed range.

**Method:** It compares each parameter with its bound.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `Table 18.3.1; read 2026-11-29` (range; read directly). Method notes: [docs/methods/family.md](../methods/family.md#familycheck). Status: complete.

**Uncertain form:** `Family::check` takes plain numbers only. It has no uncertain form.

### Family::support

**In plain words:** Tells you the range where the weight of the family lives. Use it to know where the nodes of a rule will fall.

**More detail:** The result gives the two ends of the interval used by the weight. This interval is called the support. Hermite uses the whole number line, and Laguerre starts at 0. The other families use -1 to 1. This query does not limit where a polynomial may be evaluated.

**How it fits:** Use [`Family::check`](#familycheck) first if you need parameter validation. Use [`Family::is_symmetric`](#familyis_symmetric) to ask about reflection around zero.

**Inputs:**

- **`self`**: the family.

**Result:** A pair with the low end and the high end of the range. An end can be infinite.

**It fails when:**

- It does not fail. It does not check the parameters.

**Method:** It reads the range from a table of families.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `Table 18.3.1; read 2026-11-29` (range; read directly). Method notes: [docs/methods/family.md](../methods/family.md#familysupport). Status: complete.

**Uncertain form:** `Family::support` takes plain numbers only. It has no uncertain form.

### Family::is_symmetric

**In plain words:** Tells you if the polynomials of the family are mirror images about zero. Use it to know if the nodes of a rule come in pairs of equal size and opposite sign.

**More detail:** The answer describes symmetry of the weight about zero. Laguerre returns `false`, and Jacobi returns `true` only when its two stored parameters are exactly equal. All the other families return `true`. The method does not check parameter validity or allow a tolerance for nearly equal values.

**How it fits:** Use [`Family::check`](#familycheck) first to establish parameter validity. For a valid symmetric family, [`recurrence_coefficients`](#recurrence_coefficients) gives `alpha` equal to 0.

**Inputs:**

- **`self`**: the family.

**Result:** `true` or `false`.

**It fails when:**

- It does not fail.

**Method:** It reads the answer from a table of families.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `Table 18.3.1; read 2026-11-29` (range; read directly). Method notes: [docs/methods/family.md](../methods/family.md#familyis_symmetric). Status: complete.

**Uncertain form:** `Family::is_symmetric` takes plain numbers only. It has no uncertain form.

## Uncertain numbers

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/guide/numbers-with-an-uncertainty.md) for a plain and an uncertain call side by side. Each function of this part takes numbers with an uncertainty: one `Measured` value (a number and its standard deviation) for each real input, in the order of the plain call. The plain call is not changed. The standard deviation of the result follows from the exact partial derivatives; a standard deviation of 0 marks an exact input. A `near_limit` warning never stops the result, and an output that cannot be given is marked unavailable with a reason. No polynomial here has a jump: each one is smooth in every input, so the only unavailable output is an overflow of the recurrence. The `Measured` type is the one that all ricemath libraries share (`ricemath_core::measured`), so a measured value from one library goes into another with no conversion.
### chebyshev_t_u

**In plain words:** Tells you the value of `chebyshev_t` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`chebyshev_t`](#chebyshev_t) when the inputs are exact. Use [`chebyshev_t_propagate`](#chebyshev_t_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value with its standard deviation and an optional warning.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_u_and_propagate). Status: complete.

### chebyshev_t_propagate

**In plain words:** Tells you the value of `chebyshev_t` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`chebyshev_t`](#chebyshev_t) when the inputs are exact. Use [`chebyshev_t_u`](#chebyshev_t_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_u_and_propagate). Status: complete.

### chebyshev_t_with_derivative_u

**In plain words:** Tells you the value and the slope of `chebyshev_t_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`chebyshev_t_with_derivative`](#chebyshev_t_with_derivative) when the inputs are exact. Use [`chebyshev_t_with_derivative_propagate`](#chebyshev_t_with_derivative_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_with_derivative_u_and_propagate). Status: complete.

### chebyshev_t_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `chebyshev_t_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`chebyshev_t_with_derivative`](#chebyshev_t_with_derivative) when the inputs are exact. Use [`chebyshev_t_with_derivative_u`](#chebyshev_t_with_derivative_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_with_derivative_u_and_propagate). Status: complete.

### chebyshev_u_with_derivative_u

**In plain words:** Tells you the value and the slope of `chebyshev_u_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`chebyshev_u_with_derivative`](#chebyshev_u_with_derivative) when the inputs are exact. Use [`chebyshev_u_with_derivative_propagate`](#chebyshev_u_with_derivative_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_with_derivative_u_and_propagate). Status: complete.

### chebyshev_u_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `chebyshev_u_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`chebyshev_u_with_derivative`](#chebyshev_u_with_derivative) when the inputs are exact. Use [`chebyshev_u_with_derivative_u`](#chebyshev_u_with_derivative_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_with_derivative_u_and_propagate). Status: complete.

### gegenbauer_c_u

**In plain words:** Tells you the value of `gegenbauer_c` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. The input `lambda` gives the `near_limit` warning when `lambda` minus two standard deviations reaches -0.5, or when `lambda` is within two standard deviations of 0 (a corner: the polynomial is smooth there, so the step is 0 and the standard deviation is the one of the smooth continuation).

**How it fits:** Choose [`gegenbauer_c`](#gegenbauer_c) when the inputs are exact. Use [`gegenbauer_c_propagate`](#gegenbauer_c_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`lambda`**: the parameter of the Gegenbauer family. It must be above -0.5 and not 0; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value with its standard deviation and an optional warning.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_u_and_propagate). Status: complete.

### gegenbauer_c_propagate

**In plain words:** Tells you the value of `gegenbauer_c` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. The input `lambda` gives the `near_limit` warning when `lambda` minus two standard deviations reaches -0.5, or when `lambda` is within two standard deviations of 0 (a corner: the polynomial is smooth there, so the step is 0 and the standard deviation is the one of the smooth continuation).

**How it fits:** Choose [`gegenbauer_c`](#gegenbauer_c) when the inputs are exact. Use [`gegenbauer_c_u`](#gegenbauer_c_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`lambda`**: the parameter of the Gegenbauer family. It must be above -0.5 and not 0; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_u_and_propagate). Status: complete.

### gegenbauer_c_with_derivative_u

**In plain words:** Tells you the value and the slope of `gegenbauer_c_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. The input `lambda` gives the `near_limit` warning when `lambda` minus two standard deviations reaches -0.5, or when `lambda` is within two standard deviations of 0 (a corner: the polynomial is smooth there, so the step is 0 and the standard deviation is the one of the smooth continuation).

**How it fits:** Choose [`gegenbauer_c_with_derivative`](#gegenbauer_c_with_derivative) when the inputs are exact. Use [`gegenbauer_c_with_derivative_propagate`](#gegenbauer_c_with_derivative_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`lambda`**: the parameter of the Gegenbauer family. It must be above -0.5 and not 0; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_with_derivative_u_and_propagate). Status: complete.

### gegenbauer_c_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `gegenbauer_c_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. The input `lambda` gives the `near_limit` warning when `lambda` minus two standard deviations reaches -0.5, or when `lambda` is within two standard deviations of 0 (a corner: the polynomial is smooth there, so the step is 0 and the standard deviation is the one of the smooth continuation).

**How it fits:** Choose [`gegenbauer_c_with_derivative`](#gegenbauer_c_with_derivative) when the inputs are exact. Use [`gegenbauer_c_with_derivative_u`](#gegenbauer_c_with_derivative_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`lambda`**: the parameter of the Gegenbauer family. It must be above -0.5 and not 0; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_with_derivative_u_and_propagate). Status: complete.

### hermite_h_u

**In plain words:** Tells you the value of `hermite_h` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`hermite_h`](#hermite_h) when the inputs are exact. Use [`hermite_h_propagate`](#hermite_h_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value with its standard deviation and an optional warning.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_u_and_propagate). Status: complete.

### hermite_h_propagate

**In plain words:** Tells you the value of `hermite_h` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`hermite_h`](#hermite_h) when the inputs are exact. Use [`hermite_h_u`](#hermite_h_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_u_and_propagate). Status: complete.

### hermite_h_with_derivative_u

**In plain words:** Tells you the value and the slope of `hermite_h_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`hermite_h_with_derivative`](#hermite_h_with_derivative) when the inputs are exact. Use [`hermite_h_with_derivative_propagate`](#hermite_h_with_derivative_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_with_derivative_u_and_propagate). Status: complete.

### hermite_h_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `hermite_h_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`hermite_h_with_derivative`](#hermite_h_with_derivative) when the inputs are exact. Use [`hermite_h_with_derivative_u`](#hermite_h_with_derivative_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_with_derivative_u_and_propagate). Status: complete.

### hermite_he_u

**In plain words:** Tells you the value of `hermite_he` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`hermite_he`](#hermite_he) when the inputs are exact. Use [`hermite_he_propagate`](#hermite_he_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value with its standard deviation and an optional warning.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_u_and_propagate). Status: complete.

### hermite_he_propagate

**In plain words:** Tells you the value of `hermite_he` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`hermite_he`](#hermite_he) when the inputs are exact. Use [`hermite_he_u`](#hermite_he_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_u_and_propagate). Status: complete.

### hermite_he_with_derivative_u

**In plain words:** Tells you the value and the slope of `hermite_he_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`hermite_he_with_derivative`](#hermite_he_with_derivative) when the inputs are exact. Use [`hermite_he_with_derivative_propagate`](#hermite_he_with_derivative_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_with_derivative_u_and_propagate). Status: complete.

### hermite_he_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `hermite_he_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`hermite_he_with_derivative`](#hermite_he_with_derivative) when the inputs are exact. Use [`hermite_he_with_derivative_u`](#hermite_he_with_derivative_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_with_derivative_u_and_propagate). Status: complete.

### jacobi_p_u

**In plain words:** Tells you the value of `jacobi_p` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. The inputs `alpha` and `beta` give the `near_limit` warning, naming the input, when its value minus two standard deviations reaches -1.

**How it fits:** Choose [`jacobi_p`](#jacobi_p) when the inputs are exact. Use [`jacobi_p_propagate`](#jacobi_p_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`alpha`**: the parameter of the family. It must be above -1; give its standard deviation too.
- **`beta`**: the second parameter of the Jacobi family. It must be above -1; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value with its standard deviation and an optional warning.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_u_and_propagate). Status: complete.

### jacobi_p_propagate

**In plain words:** Tells you the value of `jacobi_p` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. The inputs `alpha` and `beta` give the `near_limit` warning, naming the input, when its value minus two standard deviations reaches -1.

**How it fits:** Choose [`jacobi_p`](#jacobi_p) when the inputs are exact. Use [`jacobi_p_u`](#jacobi_p_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`alpha`**: the parameter of the family. It must be above -1; give its standard deviation too.
- **`beta`**: the second parameter of the Jacobi family. It must be above -1; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_u_and_propagate). Status: complete.

### recurrence_coefficients_u

**In plain words:** Tells you the two recurrence numbers `alpha_k` and `beta_k` of `recurrence_coefficients` for family parameters with an uncertainty, together with the uncertainty of each result. Use it when a parameter of the family is a measured number.

**More detail:** Give the family with each parameter as one `Measured` pair; the index `k` and the kind of family stay exact. Each value has the same bits as the plain result. The standard deviation comes from the exact first derivatives of the [closed formulas](https://en.wikipedia.org/wiki/Closed-form_expression), including the weight integral at `beta_0`. For the Jacobi family with `alpha` equal to `beta`, the plain call gives exactly 0 for `alpha_k`; the uncertainty keeps the slope of the smooth formula on both sides. A parameter within two standard deviations of its limit gives the `near_limit` warning.

**How it fits:** Choose [`recurrence_coefficients`](#recurrence_coefficients) when the parameters are exact. Use [`recurrence_coefficients_propagate`](#recurrence_coefficients_propagate) for the gradient and correlations.

**Inputs:**

- **`family`**: the family, with a `Measured` value for each parameter it has.
- **`k`**: the index of the step, a whole number from 0 to `MAX_ORDER`. It stays exact.

**Result:** The result holds `alpha` and `beta`, each with its value, its standard deviation and an optional warning.

**It fails when:**

- The plain call refuses its input, for example when `lambda` is 0.
- A standard deviation is negative, infinite or NaN.
- Both outputs are unavailable because the result is not finite.

**Method:** It differentiates the closed formulas once and combines the partial derivatives.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eqs. 3.5.30, 3.5.31; read 2026-11-29` (see-also; read directly). Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#recurrence_coefficients_u). Status: complete.

### recurrence_coefficients_propagate

**In plain words:** Tells you `alpha_k` and `beta_k` with their uncertainty and the full gradient. Use it when the two family parameters are correlated or when you need the partial derivatives.

**More detail:** It takes the two parameters of the family, `a` and `b`, as plain family values, one standard deviation for each, and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. A parameter that the family does not use has gradient 0 and adds nothing. The value has the same bits as the plain result. The gradient comes from the exact derivatives of the [closed formulas](https://en.wikipedia.org/wiki/Closed-form_expression).

**How it fits:** Choose [`recurrence_coefficients`](#recurrence_coefficients) when the parameters are exact. Use [`recurrence_coefficients_u`](#recurrence_coefficients_u) for the call without a matrix.

**Inputs:**

- **`family`**: the family with the values of its parameters.
- **`k`**: the index of the step, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`std_devs`**: the standard deviation of each of the two parameters, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds `alpha` and `beta`, each with its value, its standard deviation, an optional warning and a gradient with one partial derivative for each of the two parameters.

**It fails when:**

- The plain call refuses its input, for example when `lambda` is 0.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Both outputs are unavailable because the result is not finite.

**Method:** It differentiates the closed formulas once and combines the partial derivatives.

**Sources:** NIST Digital Library of Mathematical Functions (DLMF), `eqs. 3.5.30, 3.5.31; read 2026-11-29` (see-also; read directly). Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#recurrence_coefficients_propagate). Status: complete.

### jacobi_p_with_derivative_u

**In plain words:** Tells you the value and the slope of `jacobi_p_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. The inputs `alpha` and `beta` give the `near_limit` warning, naming the input, when its value minus two standard deviations reaches -1.

**How it fits:** Choose [`jacobi_p_with_derivative`](#jacobi_p_with_derivative) when the inputs are exact. Use [`jacobi_p_with_derivative_propagate`](#jacobi_p_with_derivative_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`alpha`**: the parameter of the family. It must be above -1; give its standard deviation too.
- **`beta`**: the second parameter of the Jacobi family. It must be above -1; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_with_derivative_u_and_propagate). Status: complete.

### jacobi_p_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `jacobi_p_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. The inputs `alpha` and `beta` give the `near_limit` warning, naming the input, when its value minus two standard deviations reaches -1.

**How it fits:** Choose [`jacobi_p_with_derivative`](#jacobi_p_with_derivative) when the inputs are exact. Use [`jacobi_p_with_derivative_u`](#jacobi_p_with_derivative_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`alpha`**: the parameter of the family. It must be above -1; give its standard deviation too.
- **`beta`**: the second parameter of the Jacobi family. It must be above -1; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_with_derivative_u_and_propagate). Status: complete.

### laguerre_l_u

**In plain words:** Tells you the value of `laguerre_l` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`laguerre_l`](#laguerre_l) when the inputs are exact. Use [`laguerre_l_propagate`](#laguerre_l_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value with its standard deviation and an optional warning.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_u_and_propagate). Status: complete.

### laguerre_l_propagate

**In plain words:** Tells you the value of `laguerre_l` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`laguerre_l`](#laguerre_l) when the inputs are exact. Use [`laguerre_l_u`](#laguerre_l_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_u_and_propagate). Status: complete.

### laguerre_l_with_derivative_u

**In plain words:** Tells you the value and the slope of `laguerre_l_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`laguerre_l_with_derivative`](#laguerre_l_with_derivative) when the inputs are exact. Use [`laguerre_l_with_derivative_propagate`](#laguerre_l_with_derivative_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_with_derivative_u_and_propagate). Status: complete.

### laguerre_l_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `laguerre_l_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`laguerre_l_with_derivative`](#laguerre_l_with_derivative) when the inputs are exact. Use [`laguerre_l_with_derivative_u`](#laguerre_l_with_derivative_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_with_derivative_u_and_propagate). Status: complete.

### gen_laguerre_l_u

**In plain words:** Tells you the value of `gen_laguerre_l` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. The input `alpha` gives the `near_limit` warning when `alpha` minus two standard deviations reaches -1.

**How it fits:** Choose [`gen_laguerre_l`](#gen_laguerre_l) when the inputs are exact. Use [`gen_laguerre_l_propagate`](#gen_laguerre_l_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`alpha`**: the parameter of the family. It must be above -1; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value with its standard deviation and an optional warning.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_u_and_propagate). Status: complete.

### gen_laguerre_l_propagate

**In plain words:** Tells you the value of `gen_laguerre_l` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. The input `alpha` gives the `near_limit` warning when `alpha` minus two standard deviations reaches -1.

**How it fits:** Choose [`gen_laguerre_l`](#gen_laguerre_l) when the inputs are exact. Use [`gen_laguerre_l_u`](#gen_laguerre_l_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`alpha`**: the parameter of the family. It must be above -1; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_u_and_propagate). Status: complete.

### gen_laguerre_l_with_derivative_u

**In plain words:** Tells you the value and the slope of `gen_laguerre_l_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. The input `alpha` gives the `near_limit` warning when `alpha` minus two standard deviations reaches -1.

**How it fits:** Choose [`gen_laguerre_l_with_derivative`](#gen_laguerre_l_with_derivative) when the inputs are exact. Use [`gen_laguerre_l_with_derivative_propagate`](#gen_laguerre_l_with_derivative_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`alpha`**: the parameter of the family. It must be above -1; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_with_derivative_u_and_propagate). Status: complete.

### gen_laguerre_l_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `gen_laguerre_l_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. The input `alpha` gives the `near_limit` warning when `alpha` minus two standard deviations reaches -1.

**How it fits:** Choose [`gen_laguerre_l_with_derivative`](#gen_laguerre_l_with_derivative) when the inputs are exact. Use [`gen_laguerre_l_with_derivative_u`](#gen_laguerre_l_with_derivative_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`alpha`**: the parameter of the family. It must be above -1; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_with_derivative_u_and_propagate). Status: complete.

### legendre_p_u

**In plain words:** Tells you the value of `legendre_p` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`legendre_p`](#legendre_p) when the inputs are exact. Use [`legendre_p_propagate`](#legendre_p_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value with its standard deviation and an optional warning.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_u_and_propagate). Status: complete.

### legendre_p_propagate

**In plain words:** Tells you the value of `legendre_p` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`legendre_p`](#legendre_p) when the inputs are exact. Use [`legendre_p_u`](#legendre_p_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_u_and_propagate). Status: complete.

### legendre_p_with_derivative_u

**In plain words:** Tells you the value and the slope of `legendre_p_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`legendre_p_with_derivative`](#legendre_p_with_derivative) when the inputs are exact. Use [`legendre_p_with_derivative_propagate`](#legendre_p_with_derivative_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_with_derivative_u_and_propagate). Status: complete.

### legendre_p_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `legendre_p_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`legendre_p_with_derivative`](#legendre_p_with_derivative) when the inputs are exact. Use [`legendre_p_with_derivative_u`](#legendre_p_with_derivative_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

**Sources:** no published source cited. Method notes: [docs/methods/uncertain.md](../methods/uncertain.md#value_with_derivative_u_and_propagate). Status: complete.

## Associated Legendre functions and spherical harmonics

These functions are in the Rust module `ricemath_orthopoly::assoc_legendre`. They work at **one point**. The library `sht` is the right choice for whole fields on a sphere. Every call below takes a `Phase`: `Phase::CondonShortley` keeps the factor (-1)^m in the function, and `Phase::Omitted` leaves it out. The plain call comes first in each group, and the options follow it. The angle `theta` is the colatitude in radians, from 0 (north pole) to pi (south pole); `x` is `cos(theta)`; `phi` is the azimuth in radians. For every function, `l` is the degree and `m` the order, with `m` not above `l`, and `l` at most `MAX_ORDER` (1,048,576). All values are `f32` or `f64`, the type of the angle or of `x`.

In WebAssembly and JavaScript each function has a member of `o.f64` and `o.f32` with the name in camel case (`assocLegendreP`, `assocLegendrePOrthonormalWithDtheta`, `complexSphericalHarmonic`). The `Phase` is the optional last argument `{ phase: "condonShortley" | "omitted" }`, and a result with several values is an object (`{ value, dtheta }`, `{ re, im }`). Each member has a section with an example in [the JavaScript page](../../wasm/js/README.md). In Excel each function has a section with an example in [the Excel page](../excel.md): the names are `ASSOC_LEGENDRE_P`, `ASSOC_LEGENDRE_P_ORTHONORMAL_WITH_DTHETA`, `COMPLEX_SPHERICAL_HARMONIC` and so on, `Phase` is the optional last number (0 keeps the sign, 1 leaves it out), and a result with several values is a row.

#### assoc_legendre_p

**In plain words:** Tells you the value of the associated Legendre function of degree `l` and order `m` at `x`, in the classical plain scale. Use it when you need one value and the textbook definition.

**Inputs:** `l` and `m` (whole numbers, `m <= l`), `x` (from -1 to 1, no unit) and `phase`.

**Result:** The value. For high degrees it can overflow to infinity; use the orthonormal call then.

**It fails when:** `l` is above `MAX_ORDER`, `m` is above `l`, or `x` is NaN, infinite or outside -1 to 1.

**Method:** The recurrence in the degree, run on a scaled copy with a power-of-two exponent so that nothing underflows.

**Example:** `assoc_legendre_p(2, 0, 0.5_f64, Phase::CondonShortley)` gives `Ok(-0.125)`.

#### assoc_legendre_p_orthonormal

**In plain words:** Tells you the value of the orthonormal associated Legendre function, the factor of a spherical harmonic. Use it for high degrees, where the plain value overflows.

**Inputs:** as for `assoc_legendre_p`.

**Result:** The value of `sqrt((2l+1)/(4 pi) (l-m)!/(l+m)!)` times the plain function.

**It fails when:** the same inputs fail as for `assoc_legendre_p`.

**Method:** The same scaled recurrence on the orthonormal copy.

**Example:** `assoc_legendre_p_orthonormal(0, 0, 0.3_f64, Phase::Omitted)` gives 1 divided by the square root of 4 pi.

#### assoc_legendre_p_schmidt

**In plain words:** Tells you the value of the Schmidt semi-normalised function used in geomagnetic models. For order 0 it equals the Legendre polynomial.

**Inputs:** as for `assoc_legendre_p`.

**Result:** The value of `sqrt((2 - delta_m0) (l-m)!/(l+m)!)` times the plain function.

**It fails when:** the same inputs fail as for `assoc_legendre_p`.

**Method:** The orthonormal scaled recurrence with the Schmidt factor.

**Example:** `assoc_legendre_p_schmidt(2, 0, 0.5_f64, Phase::Omitted)` gives -0.125 within rounding.

#### assoc_legendre_p_with_dtheta

**In plain words:** Tells you the plain function and its slope with respect to the angle `theta`. Use it for slopes on the sphere; the slope is finite at the poles.

**Inputs:** `l`, `m`, `theta` (radians, 0 to pi) and `phase`.

**Result:** A pair: the value and the derivative with respect to `theta`.

**It fails when:** `l` or `m` is out of range, or `theta` is NaN, infinite or outside 0 to pi.

**Method:** The derivative of the same recurrence, so there is no division by `sin(theta)`.

**Example:** `assoc_legendre_p_with_dtheta(1, 1, 0.0_f64, Phase::Omitted)` gives `Ok((0.0, 1.0))`.

#### assoc_legendre_p_orthonormal_with_dtheta

**In plain words:** Tells you the orthonormal function and its slope with respect to `theta`, also at the poles.

**Inputs:** as for `assoc_legendre_p_with_dtheta`.

**Result:** A pair: the value and the derivative with respect to `theta`.

**It fails when:** the same inputs fail as for `assoc_legendre_p_with_dtheta`.

**Method:** The derivative of the scaled recurrence.

**Example:** `assoc_legendre_p_orthonormal_with_dtheta(0, 0, 1.0_f64, Phase::Omitted)` gives a positive value and the slope 0.

#### assoc_legendre_p_schmidt_with_dtheta

**In plain words:** Tells you the Schmidt semi-normalised function and its slope with respect to `theta`, also at the poles.

**Inputs:** as for `assoc_legendre_p_with_dtheta`.

**Result:** A pair: the value and the derivative with respect to `theta`.

**It fails when:** the same inputs fail as for `assoc_legendre_p_with_dtheta`.

**Method:** The derivative of the scaled recurrence with the Schmidt factor.

**Example:** `assoc_legendre_p_schmidt_with_dtheta(0, 0, 1.0_f64, Phase::Omitted)` gives the value 1 and the slope 0.

#### assoc_legendre_p_all

**In plain words:** Fills a list with the plain functions for all degrees up to `lmax` and all orders up to each degree, at one `x`.

**Inputs:** `lmax`, `x`, `phase` and the list `out`, which you provide. The entry for degree `l` and order `m` is at `out[l (l + 1) / 2 + m]`, so the length must be `(lmax + 1)(lmax + 2) / 2`.

**Result:** Nothing but the filled list. The call allocates no memory.

**It fails when:** `lmax` is above `MAX_ORDER`, `x` is invalid, or `out` has the wrong length.

**Method:** One pass of the scaled recurrence for each order.

**Example:** `assoc_legendre_p_all(1, 0.0, Phase::Omitted, &mut out)` with a list of 3 gives `[1.0, 0.0, 1.0]`.

#### assoc_legendre_p_orthonormal_all

**In plain words:** Fills a list with the orthonormal functions for all degrees up to `lmax` and all orders, at one `x`.

**Inputs:** as for `assoc_legendre_p_all`.

**Result:** Nothing but the filled list, in the same layout.

**It fails when:** the same inputs fail as for `assoc_legendre_p_all`.

**Method:** One pass of the scaled orthonormal recurrence for each order.

**Example:** `assoc_legendre_p_orthonormal_all(1, 0.5, Phase::Omitted, &mut out)` fills a list of 3 with positive first entry.

#### assoc_legendre_p_schmidt_all

**In plain words:** Fills a list with the Schmidt semi-normalised functions for all degrees up to `lmax` and all orders, at one `x`.

**Inputs:** as for `assoc_legendre_p_all`.

**Result:** Nothing but the filled list, in the same layout.

**It fails when:** the same inputs fail as for `assoc_legendre_p_all`.

**Method:** One pass of the scaled recurrence with the Schmidt factor for each order.

**Example:** `assoc_legendre_p_schmidt_all(1, 0.5, Phase::Omitted, &mut out)` puts 0.5 in `out[1]`.

#### complex_spherical_harmonic

**In plain words:** Tells you the complex spherical harmonic of degree `l` and signed order `m` at one point on the sphere, as a pair (real part, imaginary part).

**Inputs:** `l`, `m` (signed, `|m| <= l`), `theta`, `phi` (radians) and `phase`.

**Result:** The pair. With `Phase::CondonShortley` the order `-m` obeys `(-1)^m` times the conjugate of order `m`.

**It fails when:** `l` or `m` is out of range, `theta` is invalid, or `phi` is NaN or infinite.

**Method:** The orthonormal function times `cos(m phi)` and `sin(m phi)`.

**Example:** `complex_spherical_harmonic(0, 0, 0.7_f64, 0.2, Phase::CondonShortley)` gives 1 divided by the square root of 4 pi, and 0.

#### real_spherical_harmonic

**In plain words:** Tells you the real spherical harmonic of degree `l` and signed order `m` at one point. Use it when your field is real.

**Inputs:** as for `complex_spherical_harmonic`.

**Result:** One number: the cosine form for `m > 0`, the sine form for `m < 0`, and the zonal form for `m = 0`, with the factor `sqrt(2)` for `m` not 0.

**It fails when:** the same inputs fail as for `complex_spherical_harmonic`.

**Method:** The orthonormal function times `cos(|m| phi)` or `sin(|m| phi)`.

**Example:** `real_spherical_harmonic(0, 0, 0.7_f64, 0.2, Phase::CondonShortley)` gives 1 divided by the square root of 4 pi.

## Zernike polynomials

These functions are in the Rust module `ricemath_orthopoly::zernike`. They describe wavefronts on the unit disc, as in optics. The plain call comes first in each group, and the options follow it. `n` is the radial order and `m` the azimuthal order (a whole number, with `|m|` not above `n` and `n - |m|` even); `m >= 0` is the cosine term and `m < 0` the sine term. `rho` is the radius in units of the disc radius (0 to 1), `theta` is the angle in radians, and `(x, y)` is a point with `hypot(x, y) <= 1`. `Normalisation::Unit` gives a radial part that is 1 at the rim; `Normalisation::Orthonormal` gives mean square 1 over the disc (the Noll convention). `IndexOrder::Osa` lists coefficients with the OSA/ANSI index from 0, and `IndexOrder::Noll` with the Noll index from 1; in both, the first coefficient is piston. A coefficient and a wavefront have the same unit, and so has the root-mean-square error. The first 15 terms of both orders are in `docs/expansion/zernike-polynomials-rs.md`. The versions with an uncertainty are not added; the reason is in that note.

In WebAssembly and JavaScript each function has a member of `o.f64` and `o.f32` with the name in camel case (`zernikeRadial`, `zernikeWithGradient`, `zernikeFit`, `zernikeOsaToNm`). The normalisation and the index order are the optional last argument (`{ norm: "unit" | "orthonormal", order: "osa" | "noll" }`), and a result with several values is an object (`{ value, dx, dy }`, `{ n, m }`). `zernikeFit` makes its own working memory. Each member has a section with an example in [the JavaScript page](../../wasm/js/README.md). In Excel each function has a section with an example in [the Excel page](../excel.md): the names are `ZERNIKE_RADIAL`, `ZERNIKE_WITH_GRADIENT`, `ZERNIKE_FIT` and so on, the normalisation (0 unit, 1 orthonormal) and the index order (0 OSA, 1 Noll) are optional last numbers, and a result with several values is a row. `zernike_fit_work_len` has no Excel function: the call makes its own work memory.

In MATLAB and Octave these functions use the C names without the `rm_orthopoly_` prefix,
inside `ricemath.orthopoly`. Wavefronts and fits accept coefficient and sample vectors;
`zernike_fit` manages its workspace. Index conversions return a scalar index or a struct
with `n` and `m`; gradients return a struct with `value`, `dx` and `dy`. The three
`assoc_legendre_p_all`, `assoc_legendre_p_orthonormal_all` and
`assoc_legendre_p_schmidt_all` functions return packed columns. Calls and layout are in
[the MATLAB binding reference](../../matlab/README.md).

#### zernike_radial

**In plain words:** Tells you the radial part of a Zernike term at the radius `rho`. Use it when you need the profile along the radius only.

**Inputs:** `n`, `m` and `rho` (0 to 1, no unit).

**Result:** The value of `R_n^|m|(rho)`, from -1 to 1, equal to 1 at `rho = 1`.

**It fails when:** `n` is above `MAX_ORDER`, `|m|` is above `n`, `n - |m|` is odd, or `rho` is NaN, infinite or outside 0 to 1.

**Method:** The Jacobi polynomial form of the radial polynomial, run by its three-term recurrence.

**Example:** `zernike_radial(2, 0, 0.5_f64)` gives `Ok(-0.5)`.

#### zernike_radial_with_derivative

**In plain words:** Tells you the radial part and its slope along the radius. Use it when you need the slope too.

**Inputs:** as for `zernike_radial`.

**Result:** A pair: the value and the derivative with respect to `rho`.

**It fails when:** the same inputs fail as for `zernike_radial`.

**Method:** The derivative of the same recurrence.

**Example:** `zernike_radial_with_derivative(2, 0, 0.5_f64)` gives `Ok((-0.5, 2.0))`.

#### zernike

**In plain words:** Tells you the value of one Zernike term at a point given by radius and angle. Use it for one term at one point.

**Inputs:** `n`, `m`, `rho`, `theta` (radians) and `norm`.

**Result:** The value: the radial part times the normal factor times `cos(m theta)` or `sin(|m| theta)`.

**It fails when:** the order is not valid, `rho` is outside 0 to 1, or `theta` is NaN or infinite.

**Method:** The radial polynomial times the angle factor.

**Example:** `zernike(2, 0, 1.0_f64, 0.3, Normalisation::Unit)` gives `Ok(1.0)`.

#### zernike_with_gradient

**In plain words:** Tells you the value of one term at a point `(x, y)` and its slopes in `x` and `y`. Use it for ray slopes. The slopes are finite at the centre.

**Inputs:** `n`, `m`, `x`, `y` and `norm`.

**Result:** A triple: the value, `dZ/dx` and `dZ/dy`, per unit of the disc radius.

**It fails when:** the order is not valid, or the point is not finite or is outside the unit disc.

**Method:** The term is a polynomial in `x` and `y` (the real or imaginary part of `(x + i y)^|m|` times a polynomial in `x^2 + y^2`), so there is no division by `rho`.

**Example:** `zernike_with_gradient(1, 1, 0.5_f64, 0.25, Normalisation::Unit)` gives `Ok((0.5, 1.0, 0.0))`.

#### osa_to_nm

**In plain words:** Tells you the orders `(n, m)` of the OSA/ANSI term with index `j`. Use it to read a coefficient list in the OSA/ANSI order.

**Inputs:** `j` (from 0).

**Result:** The pair `(n, m)`, with `j = (n (n + 2) + m) / 2`.

**It fails when:** the order `n` of the index is above `MAX_ORDER`.

**Method:** Whole-number arithmetic on the block of `n + 1` indices of each `n`.

**Example:** `osa_to_nm(4)` gives `Ok((2, 0))`.

#### nm_to_osa

**In plain words:** Tells you the OSA/ANSI index of the term `(n, m)`. It is the inverse of `osa_to_nm`.

**Inputs:** `n` and `m`.

**Result:** The index `j`, from 0.

**It fails when:** `n` is above `MAX_ORDER`, `|m|` is above `n`, or `n - |m|` is odd.

**Method:** The formula `j = (n (n + 2) + m) / 2`.

**Example:** `nm_to_osa(2, -2)` gives `Ok(3)`.

#### noll_to_nm

**In plain words:** Tells you the orders `(n, m)` of the Noll term with index `j`. Use it to read a coefficient list in the Noll order.

**Inputs:** `j` (from 1).

**Result:** The pair `(n, m)`. For `m` not 0, an even `j` is a cosine term and an odd `j` a sine term.

**It fails when:** `j` is 0, or the order `n` of the index is above `MAX_ORDER`.

**Method:** Whole-number arithmetic: the block of `n`, then the place of `|m|` in the block, then the sign from the parity of `j`.

**Example:** `noll_to_nm(5)` gives `Ok((2, -2))`.

#### nm_to_noll

**In plain words:** Tells you the Noll index of the term `(n, m)`. It is the inverse of `noll_to_nm`.

**Inputs:** `n` and `m`.

**Result:** The index `j`, from 1.

**It fails when:** `n` is above `MAX_ORDER`, `|m|` is above `n`, or `n - |m|` is odd.

**Method:** The same rules as `noll_to_nm`, solved for `j`.

**Example:** `nm_to_noll(2, 0)` gives `Ok(4)`.

#### zernike_wavefront

**In plain words:** Tells you the value of a wavefront that is a sum of Zernike terms with your coefficients. Use it to evaluate a measured or designed wavefront at a point.

**Inputs:** `coeffs` (a list, with the first element for piston), `order`, `norm`, `rho` and `theta`.

**Result:** The sum of each coefficient times its term, in the unit of the coefficients.

**It fails when:** `coeffs` is empty or has a value that is NaN or infinite, or `rho` or `theta` is not valid.

**Method:** The sum of the terms of `zernike`; no memory is allocated.

**Example:** `zernike_wavefront(&[0.5_f64, 0.0, 0.0], IndexOrder::Osa, Normalisation::Unit, 0.3, 1.0)` gives `Ok(0.5)`.

#### zernike_wavefront_with_gradient

**In plain words:** Tells you the wavefront at a point `(x, y)` and its slopes in `x` and `y`. Use it for the tilt of the rays.

**Inputs:** `coeffs`, `order`, `norm`, `x` and `y`.

**Result:** A triple: the value, `dW/dx` and `dW/dy`.

**It fails when:** the same inputs fail as for `zernike_wavefront`, or the point is outside the unit disc.

**Method:** The sum of the terms of `zernike_with_gradient`.

**Example:** `zernike_wavefront_with_gradient(&[0.0_f64, 0.0, 2.0], IndexOrder::Osa, Normalisation::Unit, 0.5, 0.0)` gives `Ok((1.0, 2.0, 0.0))`.

#### zernike_fit_work_len

**In plain words:** Tells you how long the work slice for `zernike_fit` must be. Use it to size the memory before the fit.

**Inputs:** `ncoeffs`, the number of coefficients.

**Result:** `(ncoeffs + 1)^2`.

**It fails when:** it does not fail.

**Method:** A square factor, a vector for the right side, a row and one spare place.

**Example:** `zernike_fit_work_len(3)` gives 16.

#### zernike_fit

**In plain words:** Finds the coefficients that fit a wavefront to values at points in the unit disc, in the least-squares sense. Use it to turn measured samples into Zernike coefficients.

**Inputs:** `order`, `norm`, `xs`, `ys` (the points), `values` (the wavefront at the points), `coeffs` (written; its length is the number of terms) and `work` (at least `zernike_fit_work_len` places).

**Result:** Nothing; `coeffs` holds the fitted coefficients, in the unit of `values`.

**It fails when:** the lists differ in length or are empty, `work` is too short, there are fewer points than coefficients, a point is outside the disc, a value is NaN or infinite, or the points do not fix the coefficients (for example all points at one place).

**Method:** A QR factorisation, built by one Givens rotation for each point, then a back substitution. It does not form the normal equations.

**Example:** the nine points of a 3 by 3 grid with the wavefront `0.5 + 2 x` fit to `[0.5, 0.0, 2.0]` in the OSA order, within `1e-12`.

#### zernike_rms

**In plain words:** Tells you the root-mean-square wavefront error over the disc, with the mean (piston) taken out. Use it as the usual quality figure.

**Inputs:** `coeffs`, `order` and `norm`.

**Result:** The root of the sum of the squares of the coefficients without piston (for `Orthonormal`; `Unit` terms are weighted by their mean square), in the unit of the coefficients.

**It fails when:** `coeffs` is empty or has a value that is NaN or infinite.

**Method:** The terms are orthogonal on the disc, so no sample points are needed.

**Example:** `zernike_rms(&[7.0_f64, 3.0, 4.0], IndexOrder::Osa, Normalisation::Orthonormal)` gives `Ok(5.0)`.

#### zernike_rms_total

**In plain words:** Tells you the root-mean-square value of the wavefront with the piston included. Use it when the mean level counts too.

**Inputs:** as for `zernike_rms`.

**Result:** The root of the sum of all squares, weighted as in `zernike_rms`.

**It fails when:** the same inputs fail as for `zernike_rms`.

**Method:** The same rule with the piston term kept.

**Example:** `zernike_rms_total(&[3.0_f64, 4.0], IndexOrder::Noll, Normalisation::Orthonormal)` gives `Ok(5.0)`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
