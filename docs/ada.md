# Ada package ricemath_orthopoly

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orthopoly/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orthopoly/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-orthopoly/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orthopoly/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orthopoly/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orthopoly/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orthopoly/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orthopoly/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orthopoly/blob/main/cobol/README.md)

The Ada library in `ada/` is a native Ada 2022 port of the Rust crate.
It gives you the values of orthogonal polynomials and the nodes and weights of Gauss rules.
It uses no allocation and no library other than the Ada standard library.
You can use it with `Float` or `Long_Float`.

## Install

- With Alire, from a copy of this repository: run `alr with ricemath_orthopoly --use=<path of the copy>/ada`. The crate `ricemath_orthopoly` is not in the Alire index yet, so `alr with ricemath_orthopoly` alone does not work today. In the future, all Ada libraries of this project will go into one crate with the name `ricemath`.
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

### `Recurrence_Coefficients_U`

**In plain words:** Tells you the two recurrence numbers `alpha_k` and `beta_k` of `recurrence_coefficients` for family parameters with an uncertainty, together with the uncertainty of each result. Use it when a parameter of the family is a measured number.

**Call:** in the package `Ricemath_Orthopoly_Uncertain`: `Measure.Recurrence_Coefficients (Kind, K, P1, P2, Corr)`.

**Inputs:** `Kind` and `K` as in `Recurrence_Coefficients`; `P1` and `P2` are the measured family parameters; `Corr` is an optional correlation matrix.

**Result:** a `Coefficient_Pair` with `Alpha` and `Beta` results.

**Errors:** a parameter outside its range raises the same error as the plain call (for example `lambda` equal to 0); a negative, infinite or NaN standard deviation raises the bad standard deviation error.

### `Recurrence_Coefficients_Propagate`

**In plain words:** Tells you `alpha_k` and `beta_k` with their uncertainty and the full gradient. Use it when the two family parameters are correlated or when you need the partial derivatives.

**Call:** the same overload; read the gradient with `Measure.Gradient_Of` (two partial derivatives over `P1` and `P2`).

**Inputs:** as for `Recurrence_Coefficients_U`, with the correlation matrix in `Corr`.

**Result:** as for `Recurrence_Coefficients_U`.

**Errors:** a parameter outside its range raises the same error as the plain call (for example `lambda` equal to 0); a negative, infinite or NaN standard deviation raises the bad standard deviation error.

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

### Gauss_Hermite

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.

**Ada call:** in the package `Ricemath_Orthopoly_Gauss_Classical`.

```ada
procedure Gauss_Hermite (Nodes, Weights, Work : in out Base.Real_Array; Result : out Base.Error);
```

**Inputs:**

- **`Nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`Weights`**: the list that receives the weights. It must have the same length as `Nodes`.
- **`Work`**: scratch space. It must have the same length as `Nodes`. Its values after the call have no meaning.

**Units:** Nodes and weights have no unit. The weights include the weight exp(-x^2); do not multiply it in again. They sum to the square root of pi.

**Result:** Nothing. On success, `Nodes` (rising) and `Weights` hold the rule.

**Errors:** the kind and the text come from `Base.Error`.

- `Nodes` is empty.
- `Nodes` has more than 1,048,576 entries.
- `Weights` has a different length than `Nodes`.
- `Work` has a different length than `Nodes`.
- The method does not converge, or a node or weight cannot be shown in the number type.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Gauss_Classical (Base);
declare
   Nodes, Weights, Work : Base.Real_Array (0 .. 4);
   Failure        : Base.Error;
begin
   Pkg.Gauss_Hermite (Nodes, Weights, Work, Failure);
   if Failure.Kind /= Base.Status_Kind'(Base.Okay) then
      Ada.Text_IO.Put_Line (Base.Text (Failure));
   end if;
end;
```

### Gauss_Hermite_E

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.

**Ada call:** in the package `Ricemath_Orthopoly_Gauss_Classical`.

```ada
procedure Gauss_Hermite_E (Nodes, Weights, Work : in out Base.Real_Array; Result : out Base.Error);
```

**Inputs:**

- **`Nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`Weights`**: the list that receives the weights. It must have the same length as `Nodes`.
- **`Work`**: scratch space. It must have the same length as `Nodes`. Its values after the call have no meaning.

**Units:** Nodes and weights have no unit. The weights include the weight exp(-x^2 / 2); do not multiply it in again. They sum to the square root of 2 pi.

**Result:** Nothing. On success, `Nodes` (rising) and `Weights` hold the rule.

**Errors:** the kind and the text come from `Base.Error`.

- `Nodes` is empty.
- `Nodes` has more than 1,048,576 entries.
- `Weights` has a different length than `Nodes`.
- `Work` has a different length than `Nodes`.
- The method does not converge, or a node or weight cannot be shown in the number type.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Gauss_Classical (Base);
declare
   Nodes, Weights, Work : Base.Real_Array (0 .. 4);
   Failure        : Base.Error;
begin
   Pkg.Gauss_Hermite_E (Nodes, Weights, Work, Failure);
   if Failure.Kind /= Base.Status_Kind'(Base.Okay) then
      Ada.Text_IO.Put_Line (Base.Text (Failure));
   end if;
end;
```

### Gauss_Laguerre

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.

**Ada call:** in the package `Ricemath_Orthopoly_Gauss_Classical`.

```ada
procedure Gauss_Laguerre (Nodes, Weights, Work : in out Base.Real_Array; Result : out Base.Error);
```

**Inputs:**

- **`Nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`Weights`**: the list that receives the weights. It must have the same length as `Nodes`.
- **`Work`**: scratch space. It must have the same length as `Nodes`. Its values after the call have no meaning.

**Units:** Nodes and weights have no unit. The weights include the weight exp(-x); do not multiply it in again. They sum to 1.

**Result:** Nothing. On success, `Nodes` (rising) and `Weights` hold the rule.

**Errors:** the kind and the text come from `Base.Error`.

- `Nodes` is empty.
- `Nodes` has more than 1,048,576 entries.
- `Weights` has a different length than `Nodes`.
- `Work` has a different length than `Nodes`.
- The method does not converge, or a node or weight cannot be shown in the number type.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Gauss_Classical (Base);
declare
   Nodes, Weights, Work : Base.Real_Array (0 .. 4);
   Failure        : Base.Error;
begin
   Pkg.Gauss_Laguerre (Nodes, Weights, Work, Failure);
   if Failure.Kind /= Base.Status_Kind'(Base.Okay) then
      Ada.Text_IO.Put_Line (Base.Text (Failure));
   end if;
end;
```

### Gauss_Gen_Laguerre

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. Use it when your integral has this kind of weight in it.

**Ada call:** in the package `Ricemath_Orthopoly_Gauss_Classical`.

```ada
procedure Gauss_Gen_Laguerre (Alpha : Base.Real; Nodes, Weights, Work : in out Base.Real_Array; Result : out Base.Error);
```

**Inputs:**

- **`Alpha`**: the power of x. It must be finite and more than -1.
- **`Nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`Weights`**: the list that receives the weights. It must have the same length as `Nodes`.
- **`Work`**: scratch space. It must have the same length as `Nodes`. Its values after the call have no meaning.

**Units:** Nodes and weights have no unit. The weights include the weight; do not multiply it in again.

**Result:** Nothing. On success, `Nodes` (rising) and `Weights` hold the rule.

**Errors:** the kind and the text come from `Base.Error`.

- `Nodes` is empty.
- `Nodes` has more than 1,048,576 entries.
- `Weights` has a different length than `Nodes`.
- `Work` has a different length than `Nodes`.
- A parameter is not finite or is not in the range that is given above.
- The method does not converge, or a node or weight cannot be shown in the number type.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Gauss_Classical (Base);
declare
   Nodes, Weights, Work : Base.Real_Array (0 .. 4);
   Failure        : Base.Error;
begin
   Pkg.Gauss_Gen_Laguerre (1.0, Nodes, Weights, Work, Failure);
   if Failure.Kind /= Base.Status_Kind'(Base.Okay) then
      Ada.Text_IO.Put_Line (Base.Text (Failure));
   end if;
end;
```

### Gauss_Gegenbauer

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.

**Ada call:** in the package `Ricemath_Orthopoly_Gauss_Classical`.

```ada
procedure Gauss_Gegenbauer (Lambda : Base.Real; Nodes, Weights, Work : in out Base.Real_Array; Result : out Base.Error);
```

**Inputs:**

- **`Lambda`**: the shape of the weight. It must be finite, more than -1/2 and not zero.
- **`Nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`Weights`**: the list that receives the weights. It must have the same length as `Nodes`.
- **`Work`**: scratch space. It must have the same length as `Nodes`. Its values after the call have no meaning.

**Units:** Nodes and weights have no unit. The weights include the weight; do not multiply it in again.

**Result:** Nothing. On success, `Nodes` (rising) and `Weights` hold the rule.

**Errors:** the kind and the text come from `Base.Error`.

- `Nodes` is empty.
- `Nodes` has more than 1,048,576 entries.
- `Weights` has a different length than `Nodes`.
- `Work` has a different length than `Nodes`.
- A parameter is not finite or is not in the range that is given above.
- The method does not converge, or a node or weight cannot be shown in the number type.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Gauss_Classical (Base);
declare
   Nodes, Weights, Work : Base.Real_Array (0 .. 4);
   Failure        : Base.Error;
begin
   Pkg.Gauss_Gegenbauer (1.0, Nodes, Weights, Work, Failure);
   if Failure.Kind /= Base.Status_Kind'(Base.Okay) then
      Ada.Text_IO.Put_Line (Base.Text (Failure));
   end if;
end;
```

### Gauss_Jacobi

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.

**Ada call:** in the package `Ricemath_Orthopoly_Gauss_Classical`.

```ada
procedure Gauss_Jacobi (Alpha, Beta : Base.Real; Nodes, Weights, Work : in out Base.Real_Array; Result : out Base.Error);
```

**Inputs:**

- **`Alpha`**: the power of (1 - x). It must be finite and more than -1.
- **`Beta`**: the power of (1 + x). It must be finite and more than -1.
- **`Nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`Weights`**: the list that receives the weights. It must have the same length as `Nodes`.
- **`Work`**: scratch space. It must have the same length as `Nodes`. Its values after the call have no meaning.

**Units:** Nodes and weights have no unit. The weights include the weight; do not multiply it in again. `Alpha` belongs to the factor (1 - x).

**Result:** Nothing. On success, `Nodes` (rising) and `Weights` hold the rule.

**Errors:** the kind and the text come from `Base.Error`.

- `Nodes` is empty.
- `Nodes` has more than 1,048,576 entries.
- `Weights` has a different length than `Nodes`.
- `Work` has a different length than `Nodes`.
- A parameter is not finite or is not in the range that is given above.
- The method does not converge, or a node or weight cannot be shown in the number type.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Gauss_Classical (Base);
declare
   Nodes, Weights, Work : Base.Real_Array (0 .. 4);
   Failure        : Base.Error;
begin
   Pkg.Gauss_Jacobi (0.5, 0.5, Nodes, Weights, Work, Failure);
   if Failure.Kind /= Base.Status_Kind'(Base.Okay) then
      Ada.Text_IO.Put_Line (Base.Text (Failure));
   end if;
end;
```

### Gauss_Lobatto_Legendre

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.

**Ada call:** in the package `Ricemath_Orthopoly_Gauss_Lobatto`.

```ada
procedure Gauss_Lobatto_Legendre (Nodes, Weights : in out Base.Real_Array; Result : out Base.Error);
```

**Inputs:**

- **`Nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 2 or more entries, and at most 1,048,576.
- **`Weights`**: the list that receives the weights. It must have the same length as `Nodes`.

**Units:** Nodes have no unit (the range -1 to 1). The weights sum to 2.

**Result:** Nothing. On success, `Nodes` (rising) and `Weights` hold the rule.

**Errors:** the kind and the text come from `Base.Error`.

- `Nodes` is empty.
- `Nodes` has more than 1,048,576 entries.
- `Weights` has a different length than `Nodes`.
- `Nodes` has one entry. The rule needs two nodes.
- The Newton iteration does not converge. The lists can then hold part of the rule.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Gauss_Lobatto (Base);
declare
   Nodes, Weights : Base.Real_Array (0 .. 4);
   Failure        : Base.Error;
begin
   Pkg.Gauss_Lobatto_Legendre (Nodes, Weights, Failure);
   if Failure.Kind /= Base.Status_Kind'(Base.Okay) then
      Ada.Text_IO.Put_Line (Base.Text (Failure));
   end if;
end;
```

### Gauss_Radau_Legendre

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.

**Ada call:** in the package `Ricemath_Orthopoly_Gauss_Lobatto`.

```ada
procedure Gauss_Radau_Legendre (Nodes, Weights : in out Base.Real_Array; Result : out Base.Error);
```

**Inputs:**

- **`Nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`Weights`**: the list that receives the weights. It must have the same length as `Nodes`.

**Units:** Nodes have no unit (the range -1 to 1). The weights sum to 2.

**Result:** Nothing. On success, `Nodes` (rising) and `Weights` hold the rule.

**Errors:** the kind and the text come from `Base.Error`.

- `Nodes` is empty.
- `Nodes` has more than 1,048,576 entries.
- `Weights` has a different length than `Nodes`.
- The Newton iteration does not converge. The lists can then hold part of the rule.

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Gauss_Lobatto (Base);
declare
   Nodes, Weights : Base.Real_Array (0 .. 4);
   Failure        : Base.Error;
begin
   Pkg.Gauss_Radau_Legendre (Nodes, Weights, Failure);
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

**In plain words:** Tells you the associated Legendre function of degree `L` and order `M` in the plain form, at `X` = cos(theta). Use it when you need the classical definition for one point. The plain value grows fast with the degree and gives an infinity above the largest finite number.

**Ada call:** in the package `Ricemath_Orthopoly_Assoc_Legendre`. The same package has `Assoc_Legendre_P_Orthonormal` and `Assoc_Legendre_P_Schmidt` with the same inputs, and the type `Phase` (`Condon_Shortley` or `Omitted`).

```ada
function Assoc_Legendre_P (L, M : Natural; X : Base.Real; Sign : Phase) return Base.Value_Result;
```

**Inputs:** `L` is the degree and `M` the order, with `M` not above `L` and `L` at most `Max_Order`. `X` is in -1 to 1. `Sign` says if the factor (-1)^M is in the result.

**Units:** No unit. The angle is in radians.

**Result:** The value, of the same type as `X`.

**Errors:** the kind and the text come from `Base.Error`: `L` above `Max_Order` (name `l`), `M` above `L` (name `m`), `X` not finite or outside -1 to 1 (name `x`).

**Example:**

```ada
package Pkg is new Ricemath_Orthopoly_Assoc_Legendre (Base);
declare
   R : constant Base.Value_Result := Pkg.Assoc_Legendre_P (2, 0, 0.5, Pkg.Condon_Shortley);
begin
   if R.Success then
      Ada.Text_IO.Put_Line (Long_Float'Image (R.Value));
   else
      Ada.Text_IO.Put_Line (Base.Text (R.Failure));
   end if;
end;
```

### Assoc_Legendre_P_Orthonormal

**In plain words:** Tells you the associated Legendre function scaled so that the square integrates to 1 over the sphere. Use it for spherical harmonics and for high degrees, where the plain value overflows.

**Ada call:** in the package `Ricemath_Orthopoly_Assoc_Legendre`.

```ada
function Assoc_Legendre_P_Orthonormal (L, M : Natural; X : Base.Real; Sign : Phase) return Base.Value_Result;
```

**Inputs:** the same as `Assoc_Legendre_P`.

**Units:** No unit.

**Result:** The value.

**Errors:** the same as `Assoc_Legendre_P`.

**Example:**

```ada
declare
   R : constant Base.Value_Result := Pkg.Assoc_Legendre_P_Orthonormal (0, 0, 0.3, Pkg.Omitted);
begin
   null;
end;
```

### Assoc_Legendre_P_Schmidt

**In plain words:** Tells you the Schmidt semi-normalised associated Legendre function, as used in geomagnetism.

**Ada call:** in the package `Ricemath_Orthopoly_Assoc_Legendre`.

```ada
function Assoc_Legendre_P_Schmidt (L, M : Natural; X : Base.Real; Sign : Phase) return Base.Value_Result;
```

**Inputs:** the same as `Assoc_Legendre_P`.

**Units:** No unit.

**Result:** The value.

**Errors:** the same as `Assoc_Legendre_P`.

**Example:**

```ada
declare
   R : constant Base.Value_Result := Pkg.Assoc_Legendre_P_Schmidt (1, 1, 0.3, Pkg.Omitted);
begin
   null;
end;
```

### Assoc_Legendre_P_With_Dtheta

**In plain words:** Tells you the plain associated Legendre function and its derivative in the angle theta. The derivative is finite at the poles.

**Ada call:** in the package `Ricemath_Orthopoly_Assoc_Legendre`.

```ada
function Assoc_Legendre_P_With_Dtheta (L, M : Natural; Theta : Base.Real; Sign : Phase) return Base.Derivative_Result;
```

**Inputs:** `L`, `M` and `Sign` as for `Assoc_Legendre_P`. `Theta` is the colatitude in radians, from 0 to pi.

**Units:** `Theta` is in radians. The derivative is per radian.

**Result:** The value and the derivative in theta.

**Errors:** as for `Assoc_Legendre_P`, but `Theta` outside 0 to pi or not finite gives the name `theta`.

**Example:**

```ada
declare
   R : constant Base.Derivative_Result := Pkg.Assoc_Legendre_P_With_Dtheta (2, 1, 0.5, Pkg.Omitted);
begin
   null;
end;
```

### Assoc_Legendre_P_Orthonormal_With_Dtheta

**In plain words:** The same as `Assoc_Legendre_P_With_Dtheta`, for the orthonormal form.

**Ada call:** in the package `Ricemath_Orthopoly_Assoc_Legendre`.

```ada
function Assoc_Legendre_P_Orthonormal_With_Dtheta (L, M : Natural; Theta : Base.Real; Sign : Phase) return Base.Derivative_Result;
```

**Inputs:** the same as `Assoc_Legendre_P_With_Dtheta`.

**Units:** `Theta` is in radians.

**Result:** The value and the derivative in theta.

**Errors:** the same as `Assoc_Legendre_P_With_Dtheta`.

**Example:**

```ada
declare
   R : constant Base.Derivative_Result := Pkg.Assoc_Legendre_P_Orthonormal_With_Dtheta (2, 1, 0.5, Pkg.Omitted);
begin
   null;
end;
```

### Assoc_Legendre_P_Schmidt_With_Dtheta

**In plain words:** The same as `Assoc_Legendre_P_With_Dtheta`, for the Schmidt form.

**Ada call:** in the package `Ricemath_Orthopoly_Assoc_Legendre`.

```ada
function Assoc_Legendre_P_Schmidt_With_Dtheta (L, M : Natural; Theta : Base.Real; Sign : Phase) return Base.Derivative_Result;
```

**Inputs:** the same as `Assoc_Legendre_P_With_Dtheta`.

**Units:** `Theta` is in radians.

**Result:** The value and the derivative in theta.

**Errors:** the same as `Assoc_Legendre_P_With_Dtheta`.

**Example:**

```ada
declare
   R : constant Base.Derivative_Result := Pkg.Assoc_Legendre_P_Schmidt_With_Dtheta (2, 1, 0.5, Pkg.Omitted);
begin
   null;
end;
```

### Assoc_Legendre_P_All

**In plain words:** Fills a list with the plain associated Legendre functions for all degrees up to `Lmax` and all orders up to the degree. The place of degree `L` and order `M` is `L (L + 1) / 2 + M` from the first index.

**Ada call:** in the package `Ricemath_Orthopoly_Assoc_Legendre`.

```ada
procedure Assoc_Legendre_P_All (Lmax : Natural; X : Base.Real; Sign : Phase; Values : in out Base.Real_Array; Result : out Base.Error);
```

**Inputs:** `Lmax` at most `Max_Order`, `X` from -1 to 1, `Values` with exactly (`Lmax` + 1)(`Lmax` + 2) / 2 entries.

**Units:** No unit.

**Result:** Nothing. On success `Values` holds the functions. On error it is not changed.

**Errors:** `Lmax` above `Max_Order` (name `lmax`), `X` (name `x`), a wrong length of `Values` (name `out`).

**Example:**

```ada
declare
   Values : Base.Real_Array (0 .. 5);
   Failure : Base.Error;
begin
   Pkg.Assoc_Legendre_P_All (2, 0.5, Pkg.Omitted, Values, Failure);
end;
```

### Assoc_Legendre_P_Orthonormal_All

**In plain words:** The same as `Assoc_Legendre_P_All`, for the orthonormal form.

**Ada call:** in the package `Ricemath_Orthopoly_Assoc_Legendre`.

```ada
procedure Assoc_Legendre_P_Orthonormal_All (Lmax : Natural; X : Base.Real; Sign : Phase; Values : in out Base.Real_Array; Result : out Base.Error);
```

**Inputs:** the same as `Assoc_Legendre_P_All`.

**Units:** No unit.

**Result:** Nothing. On success `Values` holds the functions.

**Errors:** the same as `Assoc_Legendre_P_All`.

**Example:**

```ada
declare
   Values : Base.Real_Array (0 .. 5);
   Failure : Base.Error;
begin
   Pkg.Assoc_Legendre_P_Orthonormal_All (2, 0.5, Pkg.Omitted, Values, Failure);
end;
```

### Assoc_Legendre_P_Schmidt_All

**In plain words:** The same as `Assoc_Legendre_P_All`, for the Schmidt form.

**Ada call:** in the package `Ricemath_Orthopoly_Assoc_Legendre`.

```ada
procedure Assoc_Legendre_P_Schmidt_All (Lmax : Natural; X : Base.Real; Sign : Phase; Values : in out Base.Real_Array; Result : out Base.Error);
```

**Inputs:** the same as `Assoc_Legendre_P_All`.

**Units:** No unit.

**Result:** Nothing. On success `Values` holds the functions.

**Errors:** the same as `Assoc_Legendre_P_All`.

**Example:**

```ada
declare
   Values : Base.Real_Array (0 .. 5);
   Failure : Base.Error;
begin
   Pkg.Assoc_Legendre_P_Schmidt_All (2, 0.5, Pkg.Omitted, Values, Failure);
end;
```

### Complex_Spherical_Harmonic

**In plain words:** Tells you the complex spherical harmonic at one point on the sphere, as a real part and an imaginary part.

**Ada call:** in the package `Ricemath_Orthopoly_Assoc_Legendre`.

```ada
procedure Complex_Spherical_Harmonic (L : Natural; M : Integer; Theta : Base.Real; Phi : Base.Real; Sign : Phase; Re, Im : out Base.Real; Result : out Base.Error);
```

**Inputs:** `L` the degree and `M` the signed order with `abs M` not above `L`. `Theta` is the colatitude from 0 to pi. `Phi` is the azimuth, any finite value.

**Units:** `Theta` and `Phi` are in radians.

**Result:** `Re` and `Im`. On error both are 0.

**Errors:** `L` above `Max_Order` (name `l`), `abs M` above `L` (name `m`), `Theta` (name `theta`), `Phi` not finite (name `phi`).

**Example:**

```ada
declare
   Re, Im  : Base.Real;
   Failure : Base.Error;
begin
   Pkg.Complex_Spherical_Harmonic (1, 1, 0.5, 0.2, Pkg.Condon_Shortley, Re, Im, Failure);
end;
```

### Real_Spherical_Harmonic

**In plain words:** Tells you the real spherical harmonic at one point on the sphere: the cosine form for a positive order and the sine form for a negative order.

**Ada call:** in the package `Ricemath_Orthopoly_Assoc_Legendre`.

```ada
function Real_Spherical_Harmonic (L : Natural; M : Integer; Theta : Base.Real; Phi : Base.Real; Sign : Phase) return Base.Value_Result;
```

**Inputs:** the same as `Complex_Spherical_Harmonic`.

**Units:** `Theta` and `Phi` are in radians.

**Result:** The value.

**Errors:** the same as `Complex_Spherical_Harmonic`.

**Example:**

```ada
declare
   R : constant Base.Value_Result := Pkg.Real_Spherical_Harmonic (1, -1, 0.5, 0.2, Pkg.Omitted);
begin
   null;
end;
```

## Not in the Ada library

The Gauss rules of all classical weights are in this library, with `Gauss_Lobatto_Legendre` and `Gauss_Radau_Legendre`.

The generic package `Ricemath_Orthopoly_Family` provides `Family_Check`, `Family_Support` and `Family_Is_Symmetric`.

`Family_Check` validates shape parameters. Support and symmetry report the family properties without validating shape parameters.

Not in this language: chebyshev_t_u, chebyshev_t_propagate, chebyshev_t_with_derivative_u, chebyshev_t_with_derivative_propagate, chebyshev_u_with_derivative_u, chebyshev_u_with_derivative_propagate, gegenbauer_c_u, gegenbauer_c_propagate, gegenbauer_c_with_derivative_u, gegenbauer_c_with_derivative_propagate, hermite_h_u, hermite_h_propagate, hermite_h_with_derivative_u, hermite_h_with_derivative_propagate, hermite_he_u, hermite_he_propagate, hermite_he_with_derivative_u, hermite_he_with_derivative_propagate, jacobi_p_u, jacobi_p_propagate, jacobi_p_with_derivative_u, jacobi_p_with_derivative_propagate, laguerre_l_u, laguerre_l_propagate, laguerre_l_with_derivative_u, laguerre_l_with_derivative_propagate, gen_laguerre_l_u, gen_laguerre_l_propagate, gen_laguerre_l_with_derivative_u, gen_laguerre_l_with_derivative_propagate, legendre_p_u, legendre_p_propagate, legendre_p_with_derivative_u, legendre_p_with_derivative_propagate

## Release notes

- 0.1.1: the first Ada release. It has the polynomial values, the series sums, the recurrence tables and the rules for Legendre and Chebyshev weights. It also has the rules for the Hermite, Laguerre, Gegenbauer and Jacobi weights, the Lobatto and Radau rules, `Gauss_From_Recurrence`, `Stieltjes` and `Lanczos`.

## Licence

MIT or Apache 2.0, at your option. See the footer.

For the other languages, see the links in the first line. All functions are described on the [function page](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/functions.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Family properties

Instantiate `Ricemath_Orthopoly_Family (Base)`. Shape parameters have no units.

### Family_Check

**In plain words:** Tells you if the shape parameters of a family are allowed. Use it before you build a rule.

**Ada call:** `Family_Check (Item)` returns `Base.Error`.

**Units:** Shape parameters and support endpoints have no units.

**Errors:** `Invalid_Input` names alpha, beta or lambda when its parameter rule fails.

**Example:** `Pkg.Family_Check ((Kind => Base.Legendre))` returns an `Okay` error record.

### Family_Support

**In plain words:** Tells you the range where the weight of the family lives. Use it to know where the nodes of a rule will fall.

**Ada call:** `Family_Support (Item, Lower, Upper, Result)` writes the endpoints, including infinities for unbounded intervals.

**Units:** Shape parameters and support endpoints have no units.

**Errors:** No parameter errors; the family kind determines the result.

**Example:** `Pkg.Family_Support ((Kind => Base.Legendre), Lower, Upper, Result)` writes -1 and 1.

### Family_Is_Symmetric

**In plain words:** Tells you if the polynomials of the family are mirror images about zero. Use it to know if the nodes of a rule come in pairs of equal size and opposite sign.

**Ada call:** `Family_Is_Symmetric (Item, Symmetric, Result)` writes a Boolean.

**Units:** Shape parameters and support endpoints have no units.

**Errors:** No parameter errors; the family kind determines the result.

**Example:** `Pkg.Family_Is_Symmetric ((Kind => Base.Legendre), Symmetric, Result)` writes `True`.

## Zernike polynomials and wavefronts

Instantiate `Ricemath_Orthopoly_Zernike (Base)`. `Normalisation` is `Unit`
(radial value 1 at the rim) or `Orthonormal` (disc mean square 1).
`Index_Order` is `Osa` (indices from 0) or `Noll` (indices from 1).
Arrays start at any natural lower bound; their first coefficient is piston.
`Index` is a nonnegative `Long_Long_Integer` and supports every mode through
`Base.Max_Order`. `Mode_Result` holds `N` and signed `M`; `Index_Result` holds
`Value`. Both have `Success` and `Failure`, as do the other result records.
`Gradient_Result` holds `Value`, `Dx` and `Dy` on success.

Coordinates are dimensionless fractions of the disc radius. Polar angles are
in radians. Radial derivatives and Cartesian slopes are per disc radius.
Orders satisfy `abs M <= N` and `N - abs M` even. Invalid orders and inputs
return `Base.Error`; `N > Base.Max_Order` gives `Order_Too_Large`.
Polar rho lies in [0, 1] and theta must be finite; Cartesian points must be
finite and in the unit disc. A negative M selects sine and a positive M cosine.
Coefficient arrays must be nonempty, within the order limit, and finite.

### Zernike_Radial

**In plain words:** Returns the radial polynomial at rho.

**Ada call:** `Zernike_Radial (N, M, Rho) → Base.Value_Result`.

**Units:** Coordinates are fractions of the disc radius, angles are radians, and slopes are per disc radius. Wavefront results have the units of their coefficients.

**Errors:** `Order_Too_Large` for an excessive order or coefficient count; `Invalid_Input` for bad modes or nonfinite or out-of-domain coordinates. Wavefront sums also reject empty or nonfinite coefficients.

**Example:** `Z.Zernike_Radial (0, 0, 0.5)` returns value 1.

### Zernike_Radial_With_Derivative

**In plain words:** Returns the radial polynomial and its derivative in rho.

**Ada call:** `Zernike_Radial_With_Derivative (N, M, Rho) → Base.Derivative_Result`.

**Units:** Coordinates are fractions of the disc radius, angles are radians, and slopes are per disc radius. Wavefront results have the units of their coefficients.

**Errors:** `Order_Too_Large` for an excessive order or coefficient count; `Invalid_Input` for bad modes or nonfinite or out-of-domain coordinates. Wavefront sums also reject empty or nonfinite coefficients.

**Example:** `Z.Zernike_Radial_With_Derivative (0, 0, 0.5)` returns value 1 and derivative 0.

### Zernike

**In plain words:** Returns one real Zernike mode in polar coordinates.

**Ada call:** `Zernike (N, M, Rho, Theta, Norm) → Base.Value_Result`.

**Units:** Coordinates are fractions of the disc radius, angles are radians, and slopes are per disc radius. Wavefront results have the units of their coefficients.

**Errors:** `Order_Too_Large` for an excessive order or coefficient count; `Invalid_Input` for bad modes or nonfinite or out-of-domain coordinates. Wavefront sums also reject empty or nonfinite coefficients.

**Example:** `Z.Zernike (1, 1, 0.5, 0.0, Z.Unit)` returns value 0.5.

### Zernike_With_Gradient

**In plain words:** Returns one mode and its Cartesian slopes, including at the centre.

**Ada call:** `Zernike_With_Gradient (N, M, X, Y, Norm) → Gradient_Result`.

**Units:** Coordinates are fractions of the disc radius, angles are radians, and slopes are per disc radius. Wavefront results have the units of their coefficients.

**Errors:** `Order_Too_Large` for an excessive order or coefficient count; `Invalid_Input` for bad modes or nonfinite or out-of-domain coordinates. Wavefront sums also reject empty or nonfinite coefficients.

**Example:** `Z.Zernike_With_Gradient (1, 1, 0.5, 0.25, Z.Unit)` returns value 0.5 and slopes 1 and 0.

### Zernike_Nm_To_Osa

**In plain words:** Converts a radial and azimuthal order to a zero-based OSA index.

**Ada call:** `Zernike_Nm_To_Osa (N, M) → Index_Result`.

**Units:** Orders and indices are integer counts.

**Errors:** `Order_Too_Large` for an order above `Base.Max_Order`; `Invalid_Input` for an invalid mode or Noll index zero.

**Example:** `Z.Zernike_Nm_To_Osa (1, -1)` returns index 1.

### Zernike_Nm_To_Noll

**In plain words:** Converts a radial and azimuthal order to a one-based Noll index.

**Ada call:** `Zernike_Nm_To_Noll (N, M) → Index_Result`.

**Units:** Orders and indices are integer counts.

**Errors:** `Order_Too_Large` for an order above `Base.Max_Order`; `Invalid_Input` for an invalid mode or Noll index zero.

**Example:** `Z.Zernike_Nm_To_Noll (1, 1)` returns index 2.

### Zernike_Osa_To_Nm

**In plain words:** Converts a zero-based OSA index to radial and signed azimuthal orders.

**Ada call:** `Zernike_Osa_To_Nm (J) → Mode_Result`.

**Units:** Orders and indices are integer counts.

**Errors:** `Order_Too_Large` for an order above `Base.Max_Order`; `Invalid_Input` for an invalid mode or Noll index zero.

**Example:** `Z.Zernike_Osa_To_Nm (1)` returns N = 1 and M = -1.

### Zernike_Noll_To_Nm

**In plain words:** Converts a one-based Noll index to radial and signed azimuthal orders. Index zero is invalid.

**Ada call:** `Zernike_Noll_To_Nm (J) → Mode_Result`.

**Units:** Orders and indices are integer counts.

**Errors:** `Order_Too_Large` for an order above `Base.Max_Order`; `Invalid_Input` for an invalid mode or Noll index zero.

**Example:** `Z.Zernike_Noll_To_Nm (2)` returns N = 1 and M = 1.

### Zernike_Wavefront

**In plain words:** Sums a wavefront from coefficients at a polar point.

**Ada call:** `Zernike_Wavefront (Coeffs, Order, Norm, Rho, Theta) → Base.Value_Result`.

**Units:** Coordinates are fractions of the disc radius, angles are radians, and slopes are per disc radius. Wavefront results have the units of their coefficients.

**Errors:** `Order_Too_Large` for an excessive order or coefficient count; `Invalid_Input` for bad modes or nonfinite or out-of-domain coordinates. Wavefront sums also reject empty or nonfinite coefficients.

**Example:** For `Coeffs = [1.0]`, `Z.Zernike_Wavefront (Coeffs, Z.Osa, Z.Unit, 0.5, 0.0)` returns 1.

### Zernike_Wavefront_With_Gradient

**In plain words:** Sums a wavefront and its Cartesian slopes.

**Ada call:** `Zernike_Wavefront_With_Gradient (Coeffs, Order, Norm, X, Y) → Gradient_Result`.

**Units:** Coordinates are fractions of the disc radius, angles are radians, and slopes are per disc radius. Wavefront results have the units of their coefficients.

**Errors:** `Order_Too_Large` for an excessive order or coefficient count; `Invalid_Input` for bad modes or nonfinite or out-of-domain coordinates. Wavefront sums also reject empty or nonfinite coefficients.

**Example:** For `Coeffs = [1.0]`, `Z.Zernike_Wavefront_With_Gradient (Coeffs, Z.Osa, Z.Unit, 0.5, 0.0)` returns 1 with zero slopes.

### Zernike_Fit_Work_Len

**In plain words:** Returns (Ncoeffs + 1) squared, saturating at Natural'Last.

**Ada call:** `Zernike_Fit_Work_Len (Ncoeffs) → Natural`.

**Units:** Input and result count array elements.

**Errors:** None; a size that cannot fit saturates at `Natural'Last`.

**Example:** `Z.Zernike_Fit_Work_Len (6)` returns 49.

### Zernike_Fit

**In plain words:** Fits coefficients to samples with streaming QR least squares and caller-owned workspace.

**Ada call:** `Zernike_Fit (Order, Norm, Xs, Ys, Values, Coeffs, Work, Result)`.

**Units:** Coordinates are fractions of the disc radius; coefficients have the units of sample values.

**Errors:** `Length_Mismatch` for unequal sample lengths or short work; `Empty_Slice` for empty inputs; `Order_Too_Large` for excessive lengths; `Invalid_Input` for bad points, nonfinite values, too few samples or deficient rank.

**Example:** With `Xs = [0.0]`, `Ys = [0.0]`, `Values = [2.0]`, one coefficient and four work entries, `Z.Zernike_Fit (Z.Osa, Z.Unit, Xs, Ys, Values, Coeffs, Work, Result)` writes coefficient 2.

### Zernike_Rms

**In plain words:** Returns the disc RMS with piston excluded.

**Ada call:** `Zernike_Rms (Coeffs, Order, Norm) → Base.Value_Result`.

**Units:** The result has the units of the input coefficients.

**Errors:** `Empty_Slice`, `Order_Too_Large` or `Invalid_Input` for empty, excessive or nonfinite coefficients.

**Example:** For `Coeffs = [1.0]`, `Z.Zernike_Rms (Coeffs, Z.Osa, Z.Unit)` returns 0.

### Zernike_Rms_Total

**In plain words:** Returns the disc RMS with piston included.

**Ada call:** `Zernike_Rms_Total (Coeffs, Order, Norm) → Base.Value_Result`.

The fit requires equal nonzero sample-array lengths and at least as many samples
as coefficients. `Work` has at least `Zernike_Fit_Work_Len (Coeffs'Length)`
elements. Length errors return `Length_Mismatch`; invalid points, nonfinite
values, too few samples and deficient rank return `Invalid_Input`. Validation
errors leave coefficients and work unchanged. A rank failure may leave partial
results. Workspace entries beyond the required prefix are preserved.

For example, with a package instance named `Z`,
`Z.Zernike (1, 1, 0.5, 0.0, Z.Unit)` returns the x tilt value 0.5;
`Z.Zernike_With_Gradient (1, 1, 0.5, 0.25, Z.Unit)` returns that
value and slopes 1 and 0.

**Units:** The result has the units of the input coefficients.

**Errors:** `Empty_Slice`, `Order_Too_Large` or `Invalid_Input` for empty, excessive or nonfinite coefficients.

**Example:** For `Coeffs = [1.0]`, `Z.Zernike_Rms_Total (Coeffs, Z.Osa, Z.Unit)` returns 1.

