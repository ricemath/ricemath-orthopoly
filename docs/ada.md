# Ada package ricemath_orthopoly

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orthopoly/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orthopoly/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-orthopoly/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orthopoly/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#vb)

The Ada library in `ada/` is a native Ada 2022 port of the Rust crate.
It gives you the values of orthogonal polynomials and the nodes and weights of Gauss rules.
It uses no allocation and no library other than the Ada standard library.
You can use it with `Float` or `Long_Float`.

## Install

- With Alire: `alr with ricemath_orthopoly`.
- From a clone: build `ada/ricemath_orthopoly.gpr` with `gprbuild -P ada/ricemath_orthopoly.gpr`, then add `with "ricemath_orthopoly.gpr";` to your project file.
- Use GNAT with Ada 2022 support (`-gnat2022`).

## Use

Each package is generic. It takes one instance of `Ricemath_Orthopoly`, called `Base` here.
Use the ready instance `Ricemath_Orthopoly_F64` (`Long_Float`) or `Ricemath_Orthopoly_F32` (`Float`).
`Base.Max_Order` is 1,048,576.

```ada
with Ricemath_Orthopoly_F64;
with Ricemath_Orthopoly_Legendre;
package Base renames Ricemath_Orthopoly_F64;
package Pkg is new Ricemath_Orthopoly_Legendre (Base);
```

## Errors

A function with one result returns a record. `Success` is `True` and `Value` holds the result, or `Success` is `False` and `Failure` holds the error.
A procedure has an `out Base.Error` parameter `Result` or `Failure`. Its `Kind` is `Okay` when all is well.
The other kinds are `Invalid_Input`, `Order_Too_Large`, `Length_Mismatch`, `Empty_Slice` and `No_Convergence`.
`Base.Text (Failure)` gives the same text as the Rust `Display`.
No routine raises an exception for a bad input. All arrays of a rule start at index 0.

## Example

The code of `ada/examples/orthopoly_example.adb` (procedure `Run`). An AUnit test keeps this text equal to the file and the output equal to the program.

```ada
procedure Run (Put : not null access procedure (Line : String)) is
   Nodes, Weights : Base.Real_Array (0 .. 4);
   Failure        : Base.Error;
   Integral       : Long_Float := 0.0;
begin
   Rule.Gauss_Legendre (Nodes, Weights, Failure);
   if Failure.Kind /= Ricemath_Orthopoly_Errors.Okay then
      Put (Base.Text (Failure));
      return;
   end if;
   for I in Nodes'Range loop
      Put (Image (Nodes (I)) & " " & Image (Weights (I)));
      Integral := Integral + Weights (I) * Nodes (I)**8;
   end loop;
   Put ("integral of x^8 on [-1, 1]: " & Image (Integral));
   declare
      Bad : constant Base.Value_Result :=
        Hermite.Hermite_H (Base.Max_Order + 1, 0.5);
   begin
      if not Bad.Success then
         Put (Base.Status_Kind'Image (Bad.Failure.Kind));
         Put (Base.Text (Bad.Failure));
      end if;
   end;
end Run;
```

<!-- expected output of ada/examples/orthopoly_example.adb -->
```text
-0.906179845939 0.236926885056
-0.538469310106 0.478628670499
0.000000000000 0.568888888889
0.538469310106 0.478628670499
0.906179845939 0.236926885056
integral of x^8 on [-1, 1]: 0.222222222222
ORDER_TOO_LARGE
n = 1048577 is above the limit 1048576
```

## Numbers with an uncertainty

The plain example above comes first and does not change. Some inputs come from a measurement and have a standard deviation. The generic package `Ricemath_Orthopoly_Uncertain` gives each polynomial function (the value and the `_With_Derivative` forms) a same-name overload that takes a `Measured` for each real input, in the order of the plain function. The order `N` stays a plain integer. The package is in `ada/src/ricemath_orthopoly_uncertain.ads`, and the program `ada/examples/uncertain_main.adb` calls both forms.

Both calls side by side (`Base` is `Ricemath_Orthopoly_F64`):

```ada
package Plain is new Ricemath_Orthopoly_Legendre (Base);
package Measure is new Ricemath_Orthopoly_Uncertain (Base);
use Plain;
use Measure;

Item  : constant Base.Value_Result := Legendre_P (3, 0.5);
Fancy : constant Measure.Result :=
  Legendre_P (3, Measure.Make (0.5, 0.01));
```

`Measure.Value (Fancy)` is the plain result, bit for bit. `Measure.Std_Dev (Fancy)` is the propagated standard deviation, and `Measure.Gradient_Of (Fancy)` is the exact partial derivatives in the order of the inputs. A `Std_Dev` of 0 (`Measure.Exact`) is an exact input. Pass a `Correlation` as the last argument to give the correlation of the inputs (the default is the identity). The variance is the sum of g(i) g(j) u(i) u(j) r(i, j) over all i and j.

To read a note, call `Measure.Note_Of (Fancy)`. A `Near_Limit` note names the input (`Measure.Alpha`, `Measure.Beta`, `Measure.Lambda` or `Measure.X`) whose range, nominal +/- 2 `Std_Dev`, reaches the edge of its domain, or the lambda = 0 corner of the Gegenbauer family. `Measure.Image (Fancy)` shows the value, the standard deviation and the note, for example `near_limit: alpha`.

`Measure.Recurrence_Coefficients (Kind, K, P1, P2)` is the overload of `Recurrence_Coefficients`. `P1` and `P2` are the measured family parameters (Laguerre `alpha`; Gegenbauer `lambda`; Jacobi `alpha` and `beta`). It returns a `Coefficient_Pair` with an `Alpha` and a `Beta` result. Families with no parameter give exact results. Plain calls do not change.

Errors: `Bad_Std_Dev` for a `Std_Dev` that is negative, infinite or NaN (the message names the input). `Input_Error` for an invalid nominal input or another core error (the message is the text of the core error). `Bad_Correlation` for a matrix that is not a correlation matrix. When a recurrence overflows, the output is unavailable: `Measure.Available` is false, `Measure.Reason` gives the reason, and reading its value raises `Unavailable_Output`. When every output of a call is unavailable, `All_Unavailable` is raised.

Plain calls do not change.

## Functions

### Legendre_P

**In plain words:** Tells you the value of the Legendre polynomial of order `n` at the point `x`. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.

**Ada call:** in the package `Ricemath_Orthopoly_Legendre`.

```ada
procedure Legendre_P (N : Natural;
function Legendre_P (N : Natural; X : Base.Real) return Base.Value_Result;
```

**Inputs:**

- **`N`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `Max_Order` (1,048,576).
- **`X`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `X` from -1 to 1 for this family.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** The value, as a number of the same type as `X` (`Float` or `Long_Float`).

**Errors:** the kind and the text come from `Base.Error`.

- `N` is above `Max_Order` (1,048,576).
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Legendre (Base);
declare
   R : constant Base.Value_Result := Pkg.Legendre_P (5, 0.3);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Value));
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

### Legendre_P_With_Derivative

**In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Ada call:** in the package `Ricemath_Orthopoly_Legendre`.

```ada
procedure Legendre_P_With_Derivative (N : Natural;
function Legendre_P_With_Derivative (N : Natural; X : Base.Real) return Base.Derivative_Result;
```

**Inputs:**

- **`N`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `Max_Order` (1,048,576).
- **`X`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `X` from -1 to 1 for this family.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** A pair: the value and the slope, both of the same type as `X`.

**Errors:** the kind and the text come from `Base.Error`.

- `N` is above `Max_Order` (1,048,576).
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Legendre (Base);
declare
   R : constant Base.Derivative_Result := Pkg.Legendre_P_With_Derivative (5, 0.3);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Value) & Long_Float'Image (R.Derivative));
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

### Legendre_P_All

**In plain words:** Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Ada call:** in the package `Ricemath_Orthopoly_Legendre`.

```ada
procedure Legendre_P_All (X : Base.Real; Values : in out Base.Real_Array; Result : out Base.Error);
```

**Inputs:**

- **`X`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`Values`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `Values` stays unchanged.

**Errors:** the kind and the text come from `Base.Error`.

- `Values` is empty.
- `Values` has more than 1,048,577 entries (the order is above `Max_Order`).
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Legendre (Base);
declare
   Values  : Base.Real_Array (0 .. 5);
   Failure : Base.Error;
begin
   Pkg.Legendre_P_All (0.3, Values, Failure);
   if Failure.Kind /= Base.Status_Kind'(Base.Okay) then
      Ada.Text_IO.Put_Line (Base.Text (Failure));
   end if;
end;
```

### Chebyshev_T

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

**Ada call:** in the package `Ricemath_Orthopoly_Chebyshev`.

```ada
function Chebyshev_T (N : Natural; X : Base.Real) return Base.Value_Result;
```

**Inputs:**

- **`N`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `Max_Order` (1,048,576).
- **`X`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `X` from -1 to 1 for this family.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** The value, as a number of the same type as `X` (`Float` or `Long_Float`).

**Errors:** the kind and the text come from `Base.Error`.

- `N` is above `Max_Order` (1,048,576).
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Chebyshev (Base);
declare
   R : constant Base.Value_Result := Pkg.Chebyshev_T (5, 0.3);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Value));
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

### Chebyshev_T_With_Derivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Ada call:** in the package `Ricemath_Orthopoly_Chebyshev`.

```ada
function Chebyshev_T_With_Derivative (N : Natural; X : Base.Real) return Base.Derivative_Result;
```

**Inputs:**

- **`N`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `Max_Order` (1,048,576).
- **`X`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `X` from -1 to 1 for this family.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** A pair: the value and the slope, both of the same type as `X`.

**Errors:** the kind and the text come from `Base.Error`.

- `N` is above `Max_Order` (1,048,576).
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Chebyshev (Base);
declare
   R : constant Base.Derivative_Result := Pkg.Chebyshev_T_With_Derivative (5, 0.3);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Value) & Long_Float'Image (R.Derivative));
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

### Chebyshev_T_All

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Ada call:** in the package `Ricemath_Orthopoly_Chebyshev`.

```ada
procedure Chebyshev_T_All (X : Base.Real; Values : in out Base.Real_Array; Result : out Base.Error);
```

**Inputs:**

- **`X`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`Values`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `Values` stays unchanged.

**Errors:** the kind and the text come from `Base.Error`.

- `Values` is empty.
- `Values` has more than 1,048,577 entries (the order is above `Max_Order`).
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Chebyshev (Base);
declare
   Values  : Base.Real_Array (0 .. 5);
   Failure : Base.Error;
begin
   Pkg.Chebyshev_T_All (0.3, Values, Failure);
   if Failure.Kind /= Base.Status_Kind'(Base.Okay) then
      Ada.Text_IO.Put_Line (Base.Text (Failure));
   end if;
end;
```

### Chebyshev_U

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

**Ada call:** in the package `Ricemath_Orthopoly_Chebyshev`.

```ada
function Chebyshev_U (N : Natural; X : Base.Real) return Base.Value_Result;
```

**Inputs:**

- **`N`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `Max_Order` (1,048,576).
- **`X`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `X` from -1 to 1 for this family.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** The value, as a number of the same type as `X` (`Float` or `Long_Float`).

**Errors:** the kind and the text come from `Base.Error`.

- `N` is above `Max_Order` (1,048,576).
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Chebyshev (Base);
declare
   R : constant Base.Value_Result := Pkg.Chebyshev_U (5, 0.3);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Value));
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

### Chebyshev_U_With_Derivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Ada call:** in the package `Ricemath_Orthopoly_Chebyshev`.

```ada
function Chebyshev_U_With_Derivative (N : Natural; X : Base.Real) return Base.Derivative_Result;
```

**Inputs:**

- **`N`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `Max_Order` (1,048,576).
- **`X`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `X` from -1 to 1 for this family.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** A pair: the value and the slope, both of the same type as `X`.

**Errors:** the kind and the text come from `Base.Error`.

- `N` is above `Max_Order` (1,048,576).
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Chebyshev (Base);
declare
   R : constant Base.Derivative_Result := Pkg.Chebyshev_U_With_Derivative (5, 0.3);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Value) & Long_Float'Image (R.Derivative));
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

### Chebyshev_U_All

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Ada call:** in the package `Ricemath_Orthopoly_Chebyshev`.

```ada
procedure Chebyshev_U_All (X : Base.Real; Values : in out Base.Real_Array; Result : out Base.Error);
```

**Inputs:**

- **`X`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`Values`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `Values` stays unchanged.

**Errors:** the kind and the text come from `Base.Error`.

- `Values` is empty.
- `Values` has more than 1,048,577 entries (the order is above `Max_Order`).
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Chebyshev (Base);
declare
   Values  : Base.Real_Array (0 .. 5);
   Failure : Base.Error;
begin
   Pkg.Chebyshev_U_All (0.3, Values, Failure);
   if Failure.Kind /= Base.Status_Kind'(Base.Okay) then
      Ada.Text_IO.Put_Line (Base.Text (Failure));
   end if;
end;
```

### Hermite_H

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

**Ada call:** in the package `Ricemath_Orthopoly_Hermite`.

```ada
function Hermite_H (N : Natural; X : Base.Real) return Base.Value_Result;
```

**Inputs:**

- **`N`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `Max_Order` (1,048,576).
- **`X`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Any finite number is allowed.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** The value, as a number of the same type as `X` (`Float` or `Long_Float`).

**Errors:** the kind and the text come from `Base.Error`.

- `N` is above `Max_Order` (1,048,576).
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Hermite (Base);
declare
   R : constant Base.Value_Result := Pkg.Hermite_H (5, 0.3);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Value));
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

### Hermite_H_With_Derivative

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Ada call:** in the package `Ricemath_Orthopoly_Hermite`.

```ada
function Hermite_H_With_Derivative (N : Natural; X : Base.Real) return Base.Derivative_Result;
```

**Inputs:**

- **`N`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `Max_Order` (1,048,576).
- **`X`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Any finite number is allowed.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** A pair: the value and the slope, both of the same type as `X`.

**Errors:** the kind and the text come from `Base.Error`.

- `N` is above `Max_Order` (1,048,576).
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Hermite (Base);
declare
   R : constant Base.Derivative_Result := Pkg.Hermite_H_With_Derivative (5, 0.3);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Value) & Long_Float'Image (R.Derivative));
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

### Hermite_H_All

**In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Ada call:** in the package `Ricemath_Orthopoly_Hermite`.

```ada
procedure Hermite_H_All (X : Base.Real; Values : in out Base.Real_Array; Result : out Base.Error);
```

**Inputs:**

- **`X`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`Values`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `Values` stays unchanged.

**Errors:** the kind and the text come from `Base.Error`.

- `Values` is empty.
- `Values` has more than 1,048,577 entries (the order is above `Max_Order`).
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Hermite (Base);
declare
   Values  : Base.Real_Array (0 .. 5);
   Failure : Base.Error;
begin
   Pkg.Hermite_H_All (0.3, Values, Failure);
   if Failure.Kind /= Base.Status_Kind'(Base.Okay) then
      Ada.Text_IO.Put_Line (Base.Text (Failure));
   end if;
end;
```

### Hermite_He

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems with the bell curve of statistics.

**Ada call:** in the package `Ricemath_Orthopoly_Hermite`.

```ada
function Hermite_He (N : Natural; X : Base.Real) return Base.Value_Result;
```

**Inputs:**

- **`N`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `Max_Order` (1,048,576).
- **`X`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Any finite number is allowed.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** The value, as a number of the same type as `X` (`Float` or `Long_Float`).

**Errors:** the kind and the text come from `Base.Error`.

- `N` is above `Max_Order` (1,048,576).
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Hermite (Base);
declare
   R : constant Base.Value_Result := Pkg.Hermite_He (5, 0.3);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Value));
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

### Hermite_He_With_Derivative

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Ada call:** in the package `Ricemath_Orthopoly_Hermite`.

```ada
function Hermite_He_With_Derivative (N : Natural; X : Base.Real) return Base.Derivative_Result;
```

**Inputs:**

- **`N`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `Max_Order` (1,048,576).
- **`X`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Any finite number is allowed.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** A pair: the value and the slope, both of the same type as `X`.

**Errors:** the kind and the text come from `Base.Error`.

- `N` is above `Max_Order` (1,048,576).
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Hermite (Base);
declare
   R : constant Base.Derivative_Result := Pkg.Hermite_He_With_Derivative (5, 0.3);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Value) & Long_Float'Image (R.Derivative));
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

### Hermite_He_All

**In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Ada call:** in the package `Ricemath_Orthopoly_Hermite`.

```ada
procedure Hermite_He_All (X : Base.Real; Values : in out Base.Real_Array; Result : out Base.Error);
```

**Inputs:**

- **`X`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`Values`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `Values` stays unchanged.

**Errors:** the kind and the text come from `Base.Error`.

- `Values` is empty.
- `Values` has more than 1,048,577 entries (the order is above `Max_Order`).
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Hermite (Base);
declare
   Values  : Base.Real_Array (0 .. 5);
   Failure : Base.Error;
begin
   Pkg.Hermite_He_All (0.3, Values, Failure);
   if Failure.Kind /= Base.Status_Kind'(Base.Okay) then
      Ada.Text_IO.Put_Line (Base.Text (Failure));
   end if;
end;
```

### Laguerre_L

**In plain words:** Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

**Ada call:** in the package `Ricemath_Orthopoly_Laguerre`.

```ada
function Laguerre_L (N : Natural; X : Base.Real) return Base.Value_Result;
```

**Inputs:**

- **`N`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `Max_Order` (1,048,576).
- **`X`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `X` of 0 or more for this family.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** The value, as a number of the same type as `X` (`Float` or `Long_Float`).

**Errors:** the kind and the text come from `Base.Error`.

- `N` is above `Max_Order` (1,048,576).
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Laguerre (Base);
declare
   R : constant Base.Value_Result := Pkg.Laguerre_L (5, 0.3);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Value));
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

### Laguerre_L_With_Derivative

**In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Ada call:** in the package `Ricemath_Orthopoly_Laguerre`.

```ada
function Laguerre_L_With_Derivative (N : Natural; X : Base.Real) return Base.Derivative_Result;
```

**Inputs:**

- **`N`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `Max_Order` (1,048,576).
- **`X`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `X` of 0 or more for this family.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** A pair: the value and the slope, both of the same type as `X`.

**Errors:** the kind and the text come from `Base.Error`.

- `N` is above `Max_Order` (1,048,576).
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Laguerre (Base);
declare
   R : constant Base.Derivative_Result := Pkg.Laguerre_L_With_Derivative (5, 0.3);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Value) & Long_Float'Image (R.Derivative));
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

### Laguerre_L_All

**In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Ada call:** in the package `Ricemath_Orthopoly_Laguerre`.

```ada
procedure Laguerre_L_All (X : Base.Real; Values : in out Base.Real_Array; Result : out Base.Error);
```

**Inputs:**

- **`X`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`Values`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `Values` stays unchanged.

**Errors:** the kind and the text come from `Base.Error`.

- `Values` is empty.
- `Values` has more than 1,048,577 entries (the order is above `Max_Order`).
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Laguerre (Base);
declare
   Values  : Base.Real_Array (0 .. 5);
   Failure : Base.Error;
begin
   Pkg.Laguerre_L_All (0.3, Values, Failure);
   if Failure.Kind /= Base.Status_Kind'(Base.Okay) then
      Ada.Text_IO.Put_Line (Base.Text (Failure));
   end if;
end;
```

### Gen_Laguerre_L

**In plain words:** Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.

**Ada call:** in the package `Ricemath_Orthopoly_Laguerre`.

```ada
function Gen_Laguerre_L (N : Natural; Alpha, X : Base.Real) return Base.Value_Result;
```

**Inputs:**

- **`N`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `Max_Order` (1,048,576).
- **`Alpha`**: the shape parameter. It is a number with no unit. It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial.
- **`X`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `X` of 0 or more for this family.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** The value, as a number of the same type as `X` (`Float` or `Long_Float`).

**Errors:** the kind and the text come from `Base.Error`.

- `N` is above `Max_Order` (1,048,576).
- `Alpha` is NaN, infinite or outside its allowed range.
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Laguerre (Base);
declare
   R : constant Base.Value_Result := Pkg.Gen_Laguerre_L (5, 0.5, 0.3);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Value));
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

### Gen_Laguerre_L_With_Derivative

**In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Ada call:** in the package `Ricemath_Orthopoly_Laguerre`.

```ada
function Gen_Laguerre_L_With_Derivative (N : Natural; Alpha, X : Base.Real) return Base.Derivative_Result;
```

**Inputs:**

- **`N`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `Max_Order` (1,048,576).
- **`Alpha`**: the shape parameter. It is a number with no unit. It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial.
- **`X`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `X` of 0 or more for this family.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** A pair: the value and the slope, both of the same type as `X`.

**Errors:** the kind and the text come from `Base.Error`.

- `N` is above `Max_Order` (1,048,576).
- `Alpha` is NaN, infinite or outside its allowed range.
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Laguerre (Base);
declare
   R : constant Base.Derivative_Result := Pkg.Gen_Laguerre_L_With_Derivative (5, 0.5, 0.3);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Value) & Long_Float'Image (R.Derivative));
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

### Gen_Laguerre_L_All

**In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Ada call:** in the package `Ricemath_Orthopoly_Laguerre`.

```ada
procedure Gen_Laguerre_L_All (Alpha, X : Base.Real;
```

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`alpha`**: the shape parameter. It is a number with no unit. It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial.
- **`Values`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `Values` stays unchanged.

**Errors:** the kind and the text come from `Base.Error`.

- `Values` is empty.
- `Values` has more than 1,048,577 entries (the order is above `Max_Order`).
- `alpha` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Laguerre (Base);
declare
   Values  : Base.Real_Array (0 .. 5);
   Failure : Base.Error;
begin
   Pkg.Gen_Laguerre_L_All (0.5, 0.3, Values, Failure);
   if Failure.Kind /= Base.Status_Kind'(Base.Okay) then
      Ada.Text_IO.Put_Line (Base.Text (Failure));
   end if;
end;
```

### Gegenbauer_C

**In plain words:** Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.

**Ada call:** in the package `Ricemath_Orthopoly_Gegenbauer`.

```ada
function Gegenbauer_C (N : Natural; Lambda, X : Base.Real) return Base.Value_Result;
```

**Inputs:**

- **`N`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `Max_Order` (1,048,576).
- **`Lambda`**: the shape parameter. It is a number with no unit. It must be finite, greater than -1/2 and not 0.
- **`X`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `X` from -1 to 1 for this family.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** The value, as a number of the same type as `X` (`Float` or `Long_Float`).

**Errors:** the kind and the text come from `Base.Error`.

- `N` is above `Max_Order` (1,048,576).
- `Lambda` is NaN, infinite or outside its allowed range.
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Gegenbauer (Base);
declare
   R : constant Base.Value_Result := Pkg.Gegenbauer_C (5, 1.0, 0.3);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Value));
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

### Gegenbauer_C_With_Derivative

**In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Ada call:** in the package `Ricemath_Orthopoly_Gegenbauer`.

```ada
function Gegenbauer_C_With_Derivative (N : Natural; Lambda, X : Base.Real) return Base.Derivative_Result;
```

**Inputs:**

- **`N`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `Max_Order` (1,048,576).
- **`Lambda`**: the shape parameter. It is a number with no unit. It must be finite, greater than -1/2 and not 0.
- **`X`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `X` from -1 to 1 for this family.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** A pair: the value and the slope, both of the same type as `X`.

**Errors:** the kind and the text come from `Base.Error`.

- `N` is above `Max_Order` (1,048,576).
- `Lambda` is NaN, infinite or outside its allowed range.
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Gegenbauer (Base);
declare
   R : constant Base.Derivative_Result := Pkg.Gegenbauer_C_With_Derivative (5, 1.0, 0.3);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Value) & Long_Float'Image (R.Derivative));
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

### Gegenbauer_C_All

**In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Ada call:** in the package `Ricemath_Orthopoly_Gegenbauer`.

```ada
procedure Gegenbauer_C_All (Lambda, X : Base.Real;
```

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`lambda`**: the shape parameter. It is a number with no unit. It must be finite, greater than -1/2 and not 0.
- **`Values`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `Values` stays unchanged.

**Errors:** the kind and the text come from `Base.Error`.

- `Values` is empty.
- `Values` has more than 1,048,577 entries (the order is above `Max_Order`).
- `lambda` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Gegenbauer (Base);
declare
   Values  : Base.Real_Array (0 .. 5);
   Failure : Base.Error;
begin
   Pkg.Gegenbauer_C_All (1.0, 0.3, Values, Failure);
   if Failure.Kind /= Base.Status_Kind'(Base.Okay) then
      Ada.Text_IO.Put_Line (Base.Text (Failure));
   end if;
end;
```

### Jacobi_P

**In plain words:** Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

**Ada call:** in the package `Ricemath_Orthopoly_Jacobi`.

```ada
function Jacobi_P (N : Natural; Alpha, Beta, X : Base.Real) return Base.Value_Result;
```

**Inputs:**

- **`N`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `Max_Order` (1,048,576).
- **`Alpha`**: the first shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`Beta`**: the second shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`X`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `X` from -1 to 1 for this family.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** The value, as a number of the same type as `X` (`Float` or `Long_Float`).

**Errors:** the kind and the text come from `Base.Error`.

- `N` is above `Max_Order` (1,048,576).
- `Alpha` is NaN, infinite or outside its allowed range.
- `Beta` is NaN, infinite or outside its allowed range.
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Jacobi (Base);
declare
   R : constant Base.Value_Result := Pkg.Jacobi_P (5, 0.5, 0.5, 0.3);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Value));
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

### Jacobi_P_With_Derivative

**In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Ada call:** in the package `Ricemath_Orthopoly_Jacobi`.

```ada
function Jacobi_P_With_Derivative (N : Natural; Alpha, Beta, X : Base.Real) return Base.Derivative_Result;
```

**Inputs:**

- **`N`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `Max_Order` (1,048,576).
- **`Alpha`**: the first shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`Beta`**: the second shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`X`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `X` from -1 to 1 for this family.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** A pair: the value and the slope, both of the same type as `X`.

**Errors:** the kind and the text come from `Base.Error`.

- `N` is above `Max_Order` (1,048,576).
- `Alpha` is NaN, infinite or outside its allowed range.
- `Beta` is NaN, infinite or outside its allowed range.
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Jacobi (Base);
declare
   R : constant Base.Derivative_Result := Pkg.Jacobi_P_With_Derivative (5, 0.5, 0.5, 0.3);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Value) & Long_Float'Image (R.Derivative));
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

### Jacobi_P_All

**In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Ada call:** in the package `Ricemath_Orthopoly_Jacobi`.

```ada
procedure Jacobi_P_All (Alpha, Beta, X : Base.Real;
```

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`alpha`**: the first shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`beta`**: the second shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`Values`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Units:** No unit. N is a count of steps. X and the shape values have no unit.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `Values` stays unchanged.

**Errors:** the kind and the text come from `Base.Error`.

- `Values` is empty.
- `Values` has more than 1,048,577 entries (the order is above `Max_Order`).
- `alpha` is NaN, infinite or outside its allowed range.
- `beta` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Jacobi (Base);
declare
   Values  : Base.Real_Array (0 .. 5);
   Failure : Base.Error;
begin
   Pkg.Jacobi_P_All (0.5, 0.5, 0.3, Values, Failure);
   if Failure.Kind /= Base.Status_Kind'(Base.Okay) then
      Ada.Text_IO.Put_Line (Base.Text (Failure));
   end if;
end;
```

### Recurrence_Coefficients

**In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

**Ada call:** in the package `Ricemath_Orthopoly_Recurrence`.

```ada
function Recurrence_Coefficients (Item : Base.Family; K : Natural) return Pair_Result;
```

**Inputs:**

- **`family`**: the family, as a `Family` value (for example `Family::Legendre` or `Family::Jacobi { alpha, beta }`). Its shape parameters have no unit. Laguerre and Jacobi need `alpha` and Jacobi needs `beta`, each finite and greater than -1. Gegenbauer needs `lambda`, finite, greater than -1/2 and not 0.
- **`K`**: the step. It is a whole number with no unit. It must be 0 or more and at most `Max_Order` (1,048,576).

**Units:** The shape values Alpha, Beta and Lambda have no unit. The pairs have no unit.

**Result:** A pair `(alpha, beta)` of numbers of the same type as the shape parameters of `family`.

**Errors:** the kind and the text come from `Base.Error`.

- `K` is above `Max_Order`.
- A shape parameter of `family` is NaN, infinite or outside its allowed range.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Recurrence (Base);
declare
   R : constant Pkg.Pair_Result :=
     Pkg.Recurrence_Coefficients ((Kind => Base.Legendre), 3);
begin
   if not R.Success then
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
   if Failure.Kind /= Base.Status_Kind'(Base.Okay) then
      Ada.Text_IO.Put_Line (Base.Text (Failure));
   end if;
end;
```

### Recurrence_Table

**In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

**Ada call:** in the package `Ricemath_Orthopoly_Recurrence`.

```ada
procedure Recurrence_Table (Item : Base.Family;
```

**Inputs:**

- **`family`**: the family, as a `Family` value (for example `Family::Legendre` or `Family::Jacobi { alpha, beta }`). Its shape parameters have no unit. Laguerre and Jacobi need `alpha` and Jacobi needs `beta`, each finite and greater than -1. Gegenbauer needs `lambda`, finite, greater than -1/2 and not 0.
- **`alpha`**: the list that receives the first number of each pair. It must have 1 or more entries, and at most 1,048,577.
- **`beta`**: the list that receives the second number of each pair. It must have the same length as `alpha`.

**Units:** The shape values Alpha, Beta and Lambda have no unit. The pairs have no unit.

**Result:** Nothing. On success, `alpha[k]` and `beta[k]` hold the pair for step `k`.

**Errors:** the kind and the text come from `Base.Error`.

- `alpha` is empty.
- `alpha` has more than 1,048,577 entries.
- `beta` and `alpha` have different lengths.
- A shape parameter of `family` is NaN, infinite or outside its allowed range.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Recurrence (Base);
declare
   Alpha, Beta : Base.Real_Array (0 .. 7);
   Failure     : Base.Error;
begin
   Pkg.Recurrence_Table ((Kind => Base.Legendre), Alpha, Beta, Failure);
   if Failure.Kind /= Base.Status_Kind'(Base.Okay) then
      Ada.Text_IO.Put_Line (Base.Text (Failure));
   end if;
end;
```

### Gauss_Legendre

**In plain words:** Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.

**Ada call:** in the package `Ricemath_Orthopoly_Gauss_Legendre`.

```ada
procedure Gauss_Legendre (Nodes, Weights : in out Base.Real_Array; Result : out Base.Error);
```

**Inputs:**

- **`Nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`Weights`**: the list that receives the weights. It must have the same length as `Nodes`.

**Units:** Nodes have no unit (the range -1 to 1). The weights sum to the total mass of the weight function.

**Result:** Nothing. On success, `Nodes` and `Weights` hold the rule.

**Errors:** the kind and the text come from `Base.Error`.

- `Nodes` is empty.
- `Nodes` has more than 1,048,576 entries.
- `Weights` has a different length than `Nodes`.
- The method does not converge.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Gauss_Legendre (Base);
declare
   Nodes, Weights : Base.Real_Array (0 .. 4);
   Failure        : Base.Error;
begin
   Pkg.Gauss_Legendre (Nodes, Weights, Failure);
   if Failure.Kind /= Base.Status_Kind'(Base.Okay) then
      Ada.Text_IO.Put_Line (Base.Text (Failure));
   end if;
end;
```

### Gauss_Chebyshev_T

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.

**Ada call:** in the package `Ricemath_Orthopoly_Gauss_Chebyshev`.

```ada
procedure Gauss_Chebyshev_T (Nodes, Weights : in out Base.Real_Array; Result : out Base.Error);
```

**Inputs:**

- **`Nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`Weights`**: the list that receives the weights. It must have the same length as `Nodes`.

**Units:** Nodes have no unit (the range -1 to 1). The weights sum to the total mass of the weight function.

**Result:** Nothing. On success, `Nodes` and `Weights` hold the rule.

**Errors:** the kind and the text come from `Base.Error`.

- `Nodes` is empty.
- `Nodes` has more than 1,048,576 entries.
- `Weights` has a different length than `Nodes`.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Gauss_Chebyshev (Base);
declare
   Nodes, Weights : Base.Real_Array (0 .. 4);
   Failure        : Base.Error;
begin
   Pkg.Gauss_Chebyshev_T (Nodes, Weights, Failure);
   if Failure.Kind /= Base.Status_Kind'(Base.Okay) then
      Ada.Text_IO.Put_Line (Base.Text (Failure));
   end if;
end;
```

### Gauss_Chebyshev_U

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.

**Ada call:** in the package `Ricemath_Orthopoly_Gauss_Chebyshev`.

```ada
procedure Gauss_Chebyshev_U (Nodes, Weights : in out Base.Real_Array; Result : out Base.Error);
```

**Inputs:**

- **`Nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`Weights`**: the list that receives the weights. It must have the same length as `Nodes`.

**Units:** Nodes have no unit (the range -1 to 1). The weights sum to the total mass of the weight function.

**Result:** Nothing. On success, `Nodes` and `Weights` hold the rule.

**Errors:** the kind and the text come from `Base.Error`.

- `Nodes` is empty.
- `Nodes` has more than 1,048,576 entries.
- `Weights` has a different length than `Nodes`.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Gauss_Chebyshev (Base);
declare
   Nodes, Weights : Base.Real_Array (0 .. 4);
   Failure        : Base.Error;
begin
   Pkg.Gauss_Chebyshev_U (Nodes, Weights, Failure);
   if Failure.Kind /= Base.Status_Kind'(Base.Okay) then
      Ada.Text_IO.Put_Line (Base.Text (Failure));
   end if;
end;
```

### Gauss_From_Recurrence

**In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

**Ada call:** in the package `Ricemath_Orthopoly_Golub_Welsch`.

```ada
procedure Gauss_From_Recurrence (Alpha, Beta : Base.Real_Array;
```

**Inputs:**

- **`alpha`**: the first number of each recurrence pair. It has the unit of your variable. Each entry must be finite.
- **`beta`**: the second number of each recurrence pair. Entry 0 is the total mass; it sets the unit of the weights. Each entry must be finite and greater than 0. Give the monic form, not the orthonormal form.
- **`nodes`**, **`weights`** and **`work`**: lists that the caller makes. All five lists must have the same length, from 1 to 1,048,576. The nodes come out sorted.

**Units:** Alpha has the unit of your variable. Beta (0) is the total mass and sets the unit of the weights.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**Errors:** the kind and the text come from `Base.Error`.

- `alpha` (the first list) is empty.
- The length is above 1,048,576.
- The five lists have different lengths.
- An entry of `alpha` is NaN or infinite, or an entry of `beta` is NaN, infinite or not above 0.
- The method uses more than 30 times the length of QL sweeps, a value overflows, or a node or weight cannot be stored.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Golub_Welsch (Base);
declare
   Alpha, Beta, Nodes, Weights, Work : Base.Real_Array (0 .. 4);
   Failure : Base.Error;
begin
   Pkg.Recurrence_Table ((Kind => Base.Legendre), Alpha, Beta, Failure);
   Pkg.Gauss_From_Recurrence (Alpha, Beta, Nodes, Weights, Work, Failure);
   if Failure.Kind /= Base.Status_Kind'(Base.Okay) then
      Ada.Text_IO.Put_Line (Base.Text (Failure));
   end if;
end;
```

### Chebyshev_Series

**In plain words:** Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

**Ada call:** in the package `Ricemath_Orthopoly_Series`.

```ada
function Chebyshev_Series (Coeffs : Base.Real_Array; X : Base.Real) return Base.Value_Result;
```

**Inputs:**

- **`Coeffs`**: the factor of each polynomial; entry `k` goes with order `k`. They have the unit of the curve. It must have 1 or more entries. Each entry must be finite.
- **`X`**: the point. It has no unit. It must be finite. The accuracy limits hold for `X` from -1 to 1.

**Units:** The coefficients and the result share one unit (the unit of the series value). X has no unit and the bound holds on -1 to 1 only.

**Result:** The value of the sum, as a number of the same type as `X`.

**Errors:** the kind and the text come from `Base.Error`.

- `Coeffs` is empty.
- `Coeffs` has more than 1,048,577 entries.
- An entry of `Coeffs` is NaN or infinite.
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Series (Base);
declare
   Coeffs : constant Base.Real_Array := (0 => 1.0, 1 => 0.5, 2 => 0.25);
   R : constant Base.Value_Result := Pkg.Chebyshev_Series (Coeffs, 0.3);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Value));
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

### Legendre_Series

**In plain words:** Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

**Ada call:** in the package `Ricemath_Orthopoly_Series`.

```ada
function Legendre_Series (Coeffs : Base.Real_Array; X : Base.Real) return Base.Value_Result;
```

**Inputs:**

- **`Coeffs`**: the factor of each polynomial; entry `k` goes with order `k`. They have the unit of the curve. It must have 1 or more entries. Each entry must be finite.
- **`X`**: the point. It has no unit. It must be finite. The accuracy limits hold for `X` from -1 to 1.

**Units:** The coefficients and the result share one unit (the unit of the series value). X has no unit and the bound holds on -1 to 1 only.

**Result:** The value of the sum, as a number of the same type as `X`.

**Errors:** the kind and the text come from `Base.Error`.

- `Coeffs` is empty.
- `Coeffs` has more than 1,048,577 entries.
- An entry of `Coeffs` is NaN or infinite.
- `X` is NaN or infinite.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Series (Base);
declare
   Coeffs : constant Base.Real_Array := (0 => 1.0, 1 => 0.5, 2 => 0.25);
   R : constant Base.Value_Result := Pkg.Legendre_Series (Coeffs, 0.3);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Value));
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

### Stieltjes

**In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

**Ada call:** in the package `Ricemath_Orthopoly_Discrete`.

```ada
procedure Stieltjes (Nodes, Weights : Base.Real_Array;
```

**Inputs:**

- **`nodes`**: the points, `N` of them, in the unit of your variable. Each must be finite. `N` is from 1 to 1,048,576.
- **`weights`**: the mass of each point, `N` of them. Each must be finite and greater than 0.
- **`alpha`** and **`beta`**: lists that receive the coefficients. They must have the same length, from 1 up to `N`.
- **`work`**: scratch space of exactly 2 times `N` entries.

**Units:** Nodes and Alpha have the unit of your variable. Weights are masses. Beta has the mass times the unit of the nodes squared to the power k.

**Result:** Nothing. On success, `alpha` and `beta` hold the coefficients. `beta[0]` is the total mass.

**Errors:** the kind and the text come from `Base.Error`.

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights`, `alpha`, `beta` or `work` has a wrong length.
- A node is NaN or infinite, or a weight is NaN, infinite or not above 0.
- A residual norm is not above 0 or is not finite. This happens when there are too few different points.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Discrete (Base);
declare
   Nodes   : constant Base.Real_Array := (0 => 0.0, 1 => 1.0, 2 => 2.0);
   Weights : constant Base.Real_Array := (0 => 1.0, 1 => 1.0, 2 => 1.0);
   Alpha, Beta : Base.Real_Array (0 .. 2);
   Work    : Base.Real_Array (0 .. 5);
   Failure : Base.Error;
begin
   Pkg.Stieltjes (Nodes, Weights, Alpha, Beta, Work, Failure);
   if Failure.Kind /= Base.Status_Kind'(Base.Okay) then
      Ada.Text_IO.Put_Line (Base.Text (Failure));
   end if;
end;
```

### Lanczos

**In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

**Ada call:** in the package `Ricemath_Orthopoly_Discrete`.

```ada
procedure Lanczos (Nodes, Weights : Base.Real_Array;
```

**Inputs:**

- **`nodes`**: the points, `N` of them, in the unit of your variable. Each must be finite. `N` is from 1 to 1,048,576.
- **`weights`**: the mass of each point, `N` of them. Each must be finite and greater than 0.
- **`alpha`** and **`beta`**: lists that receive the coefficients. They must have the same length, from 1 up to `N`.
- **`work`**: scratch space of exactly 2 times `N` entries.

**Units:** Nodes and Alpha have the unit of your variable. Weights are masses. Beta has the mass times the unit of the nodes squared to the power k.

**Result:** Nothing. On success, `alpha` and `beta` hold the coefficients. `beta[0]` is the total mass.

**Errors:** the kind and the text come from `Base.Error`.

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights`, `alpha`, `beta` or `work` has a wrong length.
- A node is NaN or infinite, or a weight is NaN, infinite or not above 0.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Discrete (Base);
declare
   Nodes   : constant Base.Real_Array := (0 => 0.0, 1 => 1.0, 2 => 2.0);
   Weights : constant Base.Real_Array := (0 => 1.0, 1 => 1.0, 2 => 1.0);
   Alpha, Beta : Base.Real_Array (0 .. 2);
   Work    : Base.Real_Array (0 .. 5);
   Failure : Base.Error;
begin
   Pkg.Lanczos (Nodes, Weights, Alpha, Beta, Work, Failure);
   if Failure.Kind /= Base.Status_Kind'(Base.Okay) then
      Ada.Text_IO.Put_Line (Base.Text (Failure));
   end if;
end;
```

### Assoc_Legendre_P

**In plain words:** Tells you the value of the associated Legendre function of degree `L` and order `M` at `X`. Use it when you need one value in the plain, orthonormal or Schmidt scale.

**Ada call:** in the package `Ricemath_Orthopoly_Assoc_Legendre`.

```ada
function Assoc_Legendre_P (Kind : Scheme; L, M : Natural; X : Base.Real;
   Order : Phase) return Base.Value_Result;
```

**Inputs:**

- **`Kind`**: the scale: `Plain`, `Orthonormal` or `Schmidt`.
- **`L`**: the degree, a whole number from 0 to `Max_Order` (1,048,576).
- **`M`**: the order, a whole number from 0 to `L`.
- **`X`**: the cosine of the colatitude, from -1 to 1.
- **`Order`**: `Condon_Shortley` keeps the factor (-1)^m; `Omitted` leaves it out.

**Units:** No unit for the degree `L`, the order `M` and `X`. `Theta` and `Phi` are in radians.

**Result:** The value, as a number of the same type as `X` (`Float` or `Long_Float`).

**Errors:** the kind and the text come from `Base.Error`.

- `L` is above `Max_Order` (error `Order_Too_Large`, name `l`).
- `M` is larger than `L` (name `m`).
- `X` is NaN, infinite or outside -1 to 1 (name `x`).

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Assoc_Legendre (Base);
declare
   R : constant Base.Value_Result :=
     Pkg.Assoc_Legendre_P (Pkg.Plain, 2, 0, 0.5, Pkg.Condon_Shortley);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Value));  --  -0.125
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

### Assoc_Legendre_P_With_Dtheta

**In plain words:** Tells you the value and the slope in the angle `Theta` of the associated Legendre function. Use it when you need the derivative; it stays finite at both poles.

**Ada call:** in the package `Ricemath_Orthopoly_Assoc_Legendre`.

```ada
function Assoc_Legendre_P_With_Dtheta (Kind : Scheme; L, M : Natural;
   Theta : Base.Real; Order : Phase) return Base.Derivative_Result;
```

**Inputs:**

- **`Kind`**: the scale: `Plain`, `Orthonormal` or `Schmidt`.
- **`L`**: the degree, a whole number from 0 to `Max_Order` (1,048,576).
- **`M`**: the order, a whole number from 0 to `L`.
- **`Theta`**: the colatitude in radians, from 0 to pi.
- **`Order`**: `Condon_Shortley` keeps the factor (-1)^m; `Omitted` leaves it out.

**Units:** No unit for the degree `L`, the order `M` and `X`. `Theta` and `Phi` are in radians.

**Result:** The value and the derivative `d value / d Theta` (fields `Value` and `Derivative`).

**Errors:** the kind and the text come from `Base.Error`.

- `L` is above `Max_Order` (error `Order_Too_Large`, name `l`).
- `M` is larger than `L` (name `m`).
- `Theta` is NaN, infinite or outside 0 to pi (name `theta`).

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Assoc_Legendre (Base);
declare
   R : constant Base.Derivative_Result :=
     Pkg.Assoc_Legendre_P_With_Dtheta
       (Pkg.Plain, 2, 1, 1.0, Pkg.Condon_Shortley);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Derivative));
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

### Assoc_Legendre_P_All

**In plain words:** Fills a table with every `P_l^m(X)` for `L` up to `Lmax`. Use it when you need many degrees at one point. The value of degree `l` and order `m` is at `Values (Values'First + l * (l + 1) / 2 + m)`.

**Ada call:** in the package `Ricemath_Orthopoly_Assoc_Legendre`.

```ada
procedure Assoc_Legendre_P_All (Kind : Scheme; Lmax : Natural;
   X : Base.Real; Order : Phase; Values : in out Base.Real_Array;
   Result : out Base.Error);
```

**Inputs:**

- **`Kind`**, **`X`**, **`Order`**: as for `Assoc_Legendre_P`.
- **`Lmax`**: the highest degree, from 0 to `Max_Order`.
- **`Values`**: the table. Its length must be `(Lmax + 1) * (Lmax + 2) / 2`.

**Units:** No unit for the degree `L`, the order `M` and `X`. `Theta` and `Phi` are in radians.

**Result:** `Values` holds the table; it is not changed on error.

**Errors:** the kind and the text come from `Base.Error`.

- `Lmax` is above `Max_Order` (name `lmax`).
- `X` is NaN, infinite or outside -1 to 1 (name `x`).
- The length of `Values` is wrong (error `Length_Mismatch`, name `out`).

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Assoc_Legendre (Base);
declare
   Table  : Base.Real_Array (0 .. 5);
   Failed : Base.Error;
begin
   Pkg.Assoc_Legendre_P_All
     (Pkg.Plain, 2, 0.5, Pkg.Condon_Shortley, Table, Failed);
   Ada.Text_IO.Put_Line (Long_Float'Image (Table (3)));  --  -0.125
end;
```

### Complex_Spherical_Harmonic

**In plain words:** Tells you the complex spherical harmonic `Y` of degree `L` and order `M` at the angles `Theta` and `Phi`. Use it for fields on a sphere.

**Ada call:** in the package `Ricemath_Orthopoly_Assoc_Legendre`.

```ada
function Complex_Spherical_Harmonic (L : Natural; M : Integer;
   Theta, Phi : Base.Real; Order : Phase) return Complex_Result;
```

**Inputs:**

- **`L`**: the degree, a whole number from 0 to `Max_Order`.
- **`M`**: the order, a whole number from -`L` to `L`.
- **`Theta`**: the colatitude in radians, from 0 to pi.
- **`Phi`**: the azimuth in radians, finite.
- **`Order`**: `Condon_Shortley` or `Omitted`.

**Units:** No unit for the degree `L`, the order `M` and `X`. `Theta` and `Phi` are in radians.

**Result:** The real part `Re` and the imaginary part `Im`.

**Errors:** the kind and the text come from `Base.Error`.

- `L` is above `Max_Order` (error `Order_Too_Large`, name `l`).
- The size of `M` is larger than `L` (name `m`).
- `Theta` is outside 0 to pi or not finite (name `theta`); `Phi` is not finite (name `phi`).

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Assoc_Legendre (Base);
declare
   R : constant Pkg.Complex_Result :=
     Pkg.Complex_Spherical_Harmonic (1, 0, 0.0, 0.0, Pkg.Omitted);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Re));  --  0.4886025
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

### Real_Spherical_Harmonic

**In plain words:** Tells you the real spherical harmonic of degree `L` and order `M`. Use it when you want real basis functions on a sphere.

**Ada call:** in the package `Ricemath_Orthopoly_Assoc_Legendre`.

```ada
function Real_Spherical_Harmonic (L : Natural; M : Integer;
   Theta, Phi : Base.Real; Order : Phase) return Base.Value_Result;
```

**Inputs:**

- **`L`**: the degree, a whole number from 0 to `Max_Order`.
- **`M`**: the order, a whole number from -`L` to `L`.
- **`Theta`**: the colatitude in radians, from 0 to pi.
- **`Phi`**: the azimuth in radians, finite.
- **`Order`**: `Condon_Shortley` or `Omitted`.

**Units:** No unit for the degree `L`, the order `M` and `X`. `Theta` and `Phi` are in radians.

**Result:** The value, as a number of the same type as `Theta`.

**Errors:** the kind and the text come from `Base.Error`.

- `L` is above `Max_Order` (error `Order_Too_Large`, name `l`).
- The size of `M` is larger than `L` (name `m`).
- `Theta` is outside 0 to pi or not finite (name `theta`); `Phi` is not finite (name `phi`).

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Assoc_Legendre (Base);
declare
   R : constant Base.Value_Result :=
     Pkg.Real_Spherical_Harmonic (1, 0, 0.0, 0.0, Pkg.Omitted);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Value));  --  0.4886025
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

## Not in the Ada library

The Zernike polynomials are not in the Ada library in this release; they follow in a later release.

The Gauss rules of the classical weights are not in this release. Make them with `Recurrence_Table` and `Gauss_From_Recurrence`, as the example of `Gauss_From_Recurrence` shows.

Not in this language: `gauss_lobatto_legendre`, `gauss_radau_legendre`, `gauss_hermite`, `gauss_hermite_e`, `gauss_laguerre`, `gauss_gen_laguerre`, `gauss_gegenbauer`, `gauss_jacobi`, `Family::check`, `Family::support`, `Family::is_symmetric`

Not in this language: chebyshev_t_u, chebyshev_t_propagate, chebyshev_t_with_derivative_u, chebyshev_t_with_derivative_propagate, chebyshev_u_with_derivative_u, chebyshev_u_with_derivative_propagate, gegenbauer_c_u, gegenbauer_c_propagate, gegenbauer_c_with_derivative_u, gegenbauer_c_with_derivative_propagate, hermite_h_u, hermite_h_propagate, hermite_h_with_derivative_u, hermite_h_with_derivative_propagate, hermite_he_u, hermite_he_propagate, hermite_he_with_derivative_u, hermite_he_with_derivative_propagate, jacobi_p_u, jacobi_p_propagate, jacobi_p_with_derivative_u, jacobi_p_with_derivative_propagate, laguerre_l_u, laguerre_l_propagate, laguerre_l_with_derivative_u, laguerre_l_with_derivative_propagate, gen_laguerre_l_u, gen_laguerre_l_propagate, gen_laguerre_l_with_derivative_u, gen_laguerre_l_with_derivative_propagate, legendre_p_u, legendre_p_propagate, legendre_p_with_derivative_u, legendre_p_with_derivative_propagate, recurrence_coefficients_u, recurrence_coefficients_propagate

## Release notes

- 0.1.1: the first Ada release. It has the polynomial values, the series sums, the recurrence tables and the rules for Legendre and Chebyshev weights. It also has `Gauss_From_Recurrence`, `Stieltjes` and `Lanczos`.

## Licence

MIT or Apache 2.0, at your option. See the footer.

For the other languages, see the links in the first line. All functions are described on the [function page](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/functions.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### Zernike_Radial

**In plain words:** Tells you the radial polynomial `R(n, |m|)` of a Zernike term at the radius `Rho`. Use it when you need only the radial part.

**Ada call:** in the package `Ricemath_Orthopoly_Zernike`.

```ada
function Zernike_Radial (N : Natural; M : Integer; Rho : Base.Real)
   return Base.Value_Result;
```

**Inputs:**

- **`N`**: the radial order, from 0 to `Max_Order`.
- **`M`**: the azimuthal order; `abs M` is at most `N` and `N - abs M` is even.
- **`Rho`**: the radius in units of the disc radius, from 0 to 1.

**Units:** No unit. `Rho` is a fraction of the disc radius.

**Result:** The value, with `R = 1` at the rim (`Rho = 1`).

**Errors:** the kind and the text come from `Base.Error`.

- `N` is above `Max_Order` (error `Order_Too_Large`, name `n`).
- `M` does not fit `N` (name `m`).
- `Rho` is NaN or outside 0 to 1 (name `rho`).

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Zernike (Base);
declare
R : constant Base.Value_Result := Pkg.Zernike_Radial (2, 0, 0.5);
--  R.Value is -0.5
begin
   null;
end;
```

### Zernike_Radial_With_Derivative

**In plain words:** Tells you the radial polynomial and its slope in `Rho`.

**Ada call:** in the package `Ricemath_Orthopoly_Zernike`.

```ada
function Zernike_Radial_With_Derivative (N : Natural; M : Integer;
   Rho : Base.Real) return Base.Derivative_Result;
```

**Inputs:**

- **`N`**: the radial order.
- **`M`**: the azimuthal order.
- **`Rho`**: the radius, from 0 to 1.

**Units:** No unit.

**Result:** The value and the derivative `d value / d Rho` (fields `Value` and `Derivative`).

**Errors:** the kind and the text come from `Base.Error`.

- `N` is above `Max_Order` (error `Order_Too_Large`, name `n`).
- `M` does not fit `N` (name `m`).
- `Rho` is outside 0 to 1 (name `rho`).

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Zernike (Base);
declare
R : constant Base.Derivative_Result :=
  Pkg.Zernike_Radial_With_Derivative (2, 0, 0.5);
--  R.Value is -0.5, R.Derivative is 2.0
begin
   null;
end;
```

### Zernike

**In plain words:** Tells you the value of one Zernike term at the polar point (`Rho`, `Theta`). A positive `M` is the cosine term, a negative `M` the sine term.

**Ada call:** in the package `Ricemath_Orthopoly_Zernike`.

```ada
function Zernike (N : Natural; M : Integer; Rho, Theta : Base.Real;
   Norm : Normalisation) return Base.Value_Result;
```

**Inputs:**

- **`N`, `M`**: the orders.
- **`Rho`**: the radius, from 0 to 1.
- **`Theta`**: the angle in radians.
- **`Norm`**: `Unit` (value 1 at the rim) or `Orthonormal` (mean square 1 on the disc).

**Units:** `Theta` is in radians. `Rho` is a fraction of the disc radius.

**Result:** The value of the term.

**Errors:** the kind and the text come from `Base.Error`.

- `N` is above `Max_Order` (error `Order_Too_Large`, name `n`).
- `M` does not fit `N` (name `m`).
- `Rho` is outside 0 to 1 (name `rho`).
- `Theta` is NaN or infinite (name `theta`).

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Zernike (Base);
declare
R : constant Base.Value_Result := Pkg.Zernike (2, 0, 0.5, 0.0, Pkg.Unit);
--  R.Value is -0.5
begin
   null;
end;
```

### Zernike_With_Gradient

**In plain words:** Tells you the value of one Zernike term at the point (`X`, `Y`) and its slopes in `X` and `Y`. The slopes stay finite at the centre.

**Ada call:** in the package `Ricemath_Orthopoly_Zernike`.

```ada
function Zernike_With_Gradient (N : Natural; M : Integer; X, Y : Base.Real;
   Norm : Normalisation) return Gradient_Result;
```

**Inputs:**

- **`N`, `M`**: the orders.
- **`X`, `Y`**: the point; the distance to the centre is at most 1.
- **`Norm`**: `Unit` or `Orthonormal`.

**Units:** `X` and `Y` are fractions of the disc radius.

**Result:** The value and the derivatives (fields `Value`, `Dx` and `Dy`).

**Errors:** the kind and the text come from `Base.Error`.

- `N` is above `Max_Order` (error `Order_Too_Large`, name `n`).
- `M` does not fit `N` (name `m`).
- `X` or `Y` is NaN, infinite or outside the unit disc (name `x` or `y`).

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Zernike (Base);
declare
R : constant Pkg.Gradient_Result :=
  Pkg.Zernike_With_Gradient (1, 1, 0.5, 0.0, Pkg.Unit);
--  R.Value is 0.5, R.Dx is 1.0, R.Dy is 0.0
begin
   null;
end;
```

### Osa_To_Nm

**In plain words:** Tells you the orders (`N`, `M`) of the OSA/ANSI index `J`, counted from 0.

**Ada call:** in the package `Ricemath_Orthopoly_Zernike`.

```ada
function Osa_To_Nm (J : Natural) return Order_Result;
```

**Inputs:**

- **`J`**: the OSA index, from 0.

**Units:** No unit.

**Result:** The orders (fields `N` and `M`).

**Errors:** the kind and the text come from `Base.Error`.

- `J` gives an order above `Max_Order` (error `Order_Too_Large`, name `j`).

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Zernike (Base);
declare
R : constant Pkg.Order_Result := Pkg.Osa_To_Nm (1);
--  R.N is 1, R.M is -1
begin
   null;
end;
```

### Nm_To_Osa

**In plain words:** Tells you the OSA/ANSI index of the term (`N`, `M`).

**Ada call:** in the package `Ricemath_Orthopoly_Zernike`.

```ada
function Nm_To_Osa (N : Natural; M : Integer) return Index_Result;
```

**Inputs:**

- **`N`, `M`**: the orders.

**Units:** No unit.

**Result:** The index (field `J`).

**Errors:** the kind and the text come from `Base.Error`.

- `N` is above `Max_Order` (error `Order_Too_Large`, name `n`).
- `M` does not fit `N` (name `m`).

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Zernike (Base);
declare
R : constant Pkg.Index_Result := Pkg.Nm_To_Osa (1, -1);
--  R.J is 1
begin
   null;
end;
```

### Noll_To_Nm

**In plain words:** Tells you the orders (`N`, `M`) of the Noll index `J`, counted from 1.

**Ada call:** in the package `Ricemath_Orthopoly_Zernike`.

```ada
function Noll_To_Nm (J : Natural) return Order_Result;
```

**Inputs:**

- **`J`**: the Noll index, from 1.

**Units:** No unit.

**Result:** The orders (fields `N` and `M`).

**Errors:** the kind and the text come from `Base.Error`.

- `J` is 0 (name `j`).
- `J` gives an order above `Max_Order` (error `Order_Too_Large`, name `j`).

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Zernike (Base);
declare
R : constant Pkg.Order_Result := Pkg.Noll_To_Nm (5);
--  R.N is 2, R.M is -2
begin
   null;
end;
```

### Nm_To_Noll

**In plain words:** Tells you the Noll index of the term (`N`, `M`).

**Ada call:** in the package `Ricemath_Orthopoly_Zernike`.

```ada
function Nm_To_Noll (N : Natural; M : Integer) return Index_Result;
```

**Inputs:**

- **`N`, `M`**: the orders.

**Units:** No unit.

**Result:** The index (field `J`).

**Errors:** the kind and the text come from `Base.Error`.

- `N` is above `Max_Order` (error `Order_Too_Large`, name `n`).
- `M` does not fit `N` (name `m`).

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Zernike (Base);
declare
R : constant Pkg.Index_Result := Pkg.Nm_To_Noll (2, -2);
--  R.J is 5
begin
   null;
end;
```

### Zernike_Wavefront

**In plain words:** Tells you the sum of the terms, each times its coefficient, at the polar point (`Rho`, `Theta`).

**Ada call:** in the package `Ricemath_Orthopoly_Zernike`.

```ada
function Zernike_Wavefront (Coeffs : Base.Real_Array; Order : Index_Order;
   Norm : Normalisation; Rho, Theta : Base.Real) return Base.Value_Result;
```

**Inputs:**

- **`Coeffs`**: the coefficients, in the unit of the wavefront.
- **`Order`**: `Osa` (from 0) or `Noll` (from 1).
- **`Norm`**: `Unit` or `Orthonormal`.
- **`Rho`, `Theta`**: the point; `Theta` in radians.

**Units:** The wavefront has the unit of the coefficients.

**Result:** The wavefront value.

**Errors:** the kind and the text come from `Base.Error`.

- `Coeffs` is empty (error `Empty_Slice`, name `coeffs`).
- A coefficient is NaN or infinite (name `coeffs`).
- `Rho` is outside 0 to 1 (name `rho`).

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Zernike (Base);
declare
R : constant Base.Value_Result :=
  Pkg.Zernike_Wavefront ([0.0, 0.0, 0.0, 0.0, 1.0], Pkg.Osa, Pkg.Unit,
    0.5, 0.0);
--  R.Value is -0.5
begin
   null;
end;
```

### Zernike_Wavefront_With_Gradient

**In plain words:** Tells you the wavefront at (`X`, `Y`) and its slopes in `X` and `Y`.

**Ada call:** in the package `Ricemath_Orthopoly_Zernike`.

```ada
function Zernike_Wavefront_With_Gradient (Coeffs : Base.Real_Array;
   Order : Index_Order; Norm : Normalisation; X, Y : Base.Real)
   return Gradient_Result;
```

**Inputs:**

- **`Coeffs`**: the coefficients.
- **`Order`**: `Osa` or `Noll`.
- **`Norm`**: `Unit` or `Orthonormal`.
- **`X`, `Y`**: the point in the unit disc.

**Units:** The wavefront has the unit of the coefficients.

**Result:** The value and the derivatives (fields `Value`, `Dx` and `Dy`).

**Errors:** the kind and the text come from `Base.Error`.

- `Coeffs` is empty (error `Empty_Slice`, name `coeffs`).
- `X` or `Y` is outside the unit disc (name `x`).

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Zernike (Base);
declare
R : constant Pkg.Gradient_Result :=
  Pkg.Zernike_Wavefront_With_Gradient ([0.0, 1.0], Pkg.Osa, Pkg.Unit,
    0.5, 0.0);
--  R.Dy is 1.0
begin
   null;
end;
```

### Zernike_Fit_Work_Len

**In plain words:** Tells you how many work cells `Zernike_Fit` needs for `Ncoeffs` coefficients: `(Ncoeffs + 1)^2`.

**Ada call:** in the package `Ricemath_Orthopoly_Zernike`.

```ada
function Zernike_Fit_Work_Len (Ncoeffs : Natural) return Natural;
```

**Inputs:**

- **`Ncoeffs`**: the number of coefficients.

**Units:** No unit.

**Result:** A whole number.

**Errors:** the kind and the text come from `Base.Error`.

- None.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Zernike (Base);
declare
Ada.Text_IO.Put_Line (Natural'Image (Pkg.Zernike_Fit_Work_Len (6)));  --  49
begin
   null;
end;
```

### Zernike_Fit

**In plain words:** Finds the coefficients that fit samples of a wavefront by least squares (Givens rotations). Use it to describe measured data with Zernike terms.

**Ada call:** in the package `Ricemath_Orthopoly_Zernike`.

```ada
procedure Zernike_Fit (Order : Index_Order; Norm : Normalisation;
   Xs, Ys, Values : Base.Real_Array; Coeffs : in out Base.Real_Array;
   Work : in out Base.Real_Array; Result : out Base.Error);
```

**Inputs:**

- **`Order`, `Norm`**: the numbering and the scale.
- **`Xs`, `Ys`**: the sample points in the unit disc.
- **`Values`**: the measured values, one for each point.
- **`Coeffs`**: receives one coefficient for each term; its length sets the number of terms.
- **`Work`**: work memory of `Zernike_Fit_Work_Len (Coeffs'Length)` cells.

**Units:** The coefficients have the unit of `Values`.

**Result:** `Coeffs` holds the fit. `Result` has kind `Okay`.

**Errors:** the kind and the text come from `Base.Error`.

- `Coeffs` or `Xs` is empty (error `Empty_Slice`).
- `Ys`, `Values` or `Work` has the wrong length (error `Length_Mismatch`).
- Fewer points than coefficients, or points that do not fix the coefficients (name `points`).
- A point outside the disc (name `x`).

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Zernike (Base);
declare
Pkg.Zernike_Fit (Pkg.Osa, Pkg.Orthonormal, Xs, Ys, Values, Coeffs, Work,
  Failed);
--  Failed.Kind is Okay
begin
   null;
end;
```

### Zernike_Rms

**In plain words:** Tells you the root mean square of the wavefront, with the piston term left out.

**Ada call:** in the package `Ricemath_Orthopoly_Zernike`.

```ada
function Zernike_Rms (Coeffs : Base.Real_Array; Order : Index_Order;
   Norm : Normalisation) return Base.Value_Result;
```

**Inputs:**

- **`Coeffs`**: the coefficients.
- **`Order`**: `Osa` or `Noll`.
- **`Norm`**: `Unit` or `Orthonormal`.

**Units:** The result has the unit of the coefficients.

**Result:** The rms value.

**Errors:** the kind and the text come from `Base.Error`.

- `Coeffs` is empty (error `Empty_Slice`, name `coeffs`).
- A coefficient is NaN or infinite (name `coeffs`).

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Zernike (Base);
declare
R : constant Base.Value_Result :=
  Pkg.Zernike_Rms ([3.0, 3.0, 4.0], Pkg.Osa, Pkg.Orthonormal);
--  R.Value is 5.0
begin
   null;
end;
```

### Zernike_Rms_Total

**In plain words:** Tells you the root mean square of the wavefront, with the piston term kept.

**Ada call:** in the package `Ricemath_Orthopoly_Zernike`.

```ada
function Zernike_Rms_Total (Coeffs : Base.Real_Array; Order : Index_Order;
   Norm : Normalisation) return Base.Value_Result;
```

**Inputs:**

- **`Coeffs`**: the coefficients.
- **`Order`**: `Osa` or `Noll`.
- **`Norm`**: `Unit` or `Orthonormal`.

**Units:** The result has the unit of the coefficients.

**Result:** The rms value.

**Errors:** the kind and the text come from `Base.Error`.

- `Coeffs` is empty (error `Empty_Slice`, name `coeffs`).
- A coefficient is NaN or infinite (name `coeffs`).

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Zernike (Base);
declare
R : constant Base.Value_Result :=
  Pkg.Zernike_Rms_Total ([3.0, 4.0], Pkg.Osa, Pkg.Orthonormal);
--  R.Value is 5.0
begin
   null;
end;
```
