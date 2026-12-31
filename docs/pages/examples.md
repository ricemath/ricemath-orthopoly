# Worked examples

Use these examples to evaluate a polynomial, build recurrence coefficients, or integrate a function.

## Find a polynomial value and slope

At the dimensionless coordinate `x = 0.5`, find the third-order Legendre value and its slope.
Both results are dimensionless.

```rust
use ricemath_orthopoly::{Error, legendre_p_with_derivative};

fn main() -> Result<(), Error> {
    let (value, slope) = legendre_p_with_derivative(3, 0.5_f64)?;
    println!("value = {value:.6}, slope = {slope:.6}");
    Ok(())
}
```

```python
from pyrmathorthopoly import legendre_p_with_derivative

value, slope = legendre_p_with_derivative(3, 0.5)
print(f"value = {value:.6f}, slope = {slope:.6f}")
```

Printed result:

```text
value = -0.437500, slope = 0.375000
```

The slope tells you how quickly the polynomial changes at that coordinate.

## Build coefficients for a symmetric interval

For the Legendre family on the dimensionless interval `[-1, 1]`, calculate the first three monic recurrence coefficients.
The coefficients are dimensionless.

```rust
use ricemath_orthopoly::{Error, Family, recurrence_table};

fn main() -> Result<(), Error> {
    let (mut alpha, mut beta) = ([0.0_f64; 3], [0.0_f64; 3]);
    recurrence_table(Family::Legendre, &mut alpha, &mut beta)?;
    println!("alpha = {alpha:.6?}");
    println!("beta = {beta:.6?}");
    Ok(())
}
```

```python
from pyrmathorthopoly import Family, recurrence_table

alpha, beta = recurrence_table(Family.legendre(), 3)
print(f"alpha = {alpha}")
print(f"beta = {beta}")
```

Printed result:

```text
alpha = [0.000000, 0.000000, 0.000000]
beta = [2.000000, 0.333333, 0.266667]
```

These values define the recurrence used to build the Legendre family.

## Estimate an area with four points

Estimate the integral of `x²` over `[-1, 1]` with a four-point Gauss-Legendre rule.
The coordinate, nodes, weights, and integral are dimensionless.

```rust
use ricemath_orthopoly::{Error, gauss_legendre};

fn main() -> Result<(), Error> {
    let (mut nodes, mut weights) = ([0.0_f64; 4], [0.0_f64; 4]);
    gauss_legendre(&mut nodes, &mut weights)?;
    let integral: f64 = nodes.iter().zip(weights).map(|(x, w)| w * x * x).sum();
    println!("integral = {integral:.6}");
    Ok(())
}
```

```python
from pyrmathorthopoly import gauss_legendre

nodes, weights = gauss_legendre(4)
integral = sum(weight * node**2 for node, weight in zip(nodes, weights))
print(f"integral = {integral:.6f}")
```

Printed result:

```text
integral = 0.666667
```

The estimate matches the exact dimensionless integral `2/3` to the printed precision.
