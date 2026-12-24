with Ricemath_Orthopoly;

--  Numbers with an uncertainty: same-name overloads of the plain functions.
--  Each real input is a Measured (value and standard deviation, in the unit
--  of the value), in the argument order of the plain function. The order N
--  stays a plain integer. The value is the plain result bit for bit. The
--  gradient is exact (the recurrence is differentiated in Ada). Variance is
--  the sum of g(i) g(j) u(i) u(j) r(i, j) over all i and j. A Std_Dev of 0
--  is an exact input. A nonfinite result is unavailable.

generic
   with package Base is new Ricemath_Orthopoly (<>);
package Ricemath_Orthopoly_Uncertain with
    SPARK_Mode => Off
    --  Float arithmetic is outside SPARK.
is
   subtype Real is Base.Real;

   --  A number with a standard deviation.
   type Measured is record
      Value, Std_Dev : Real;
   end record;

   --  Raised for a Std_Dev that is negative, infinite or NaN. The message
   --  names the input ("Std_Dev of x").
   Bad_Std_Dev        : exception;
   --  Raised for an invalid nominal input or another core error. The message
   --  is the text of the core error.
   Input_Error        : exception;
   --  Raised for a correlation that is not a correlation matrix.
   Bad_Correlation    : exception;
   --  Raised when an unavailable output is read.
   Unavailable_Output : exception;
   --  Raised when every output of a call is unavailable.
   All_Unavailable    : exception;

   --  Makes a Measured; raises Bad_Std_Dev for a bad Std_Dev.
   function Make (Value, Std_Dev : Real) return Measured;
   --  A Measured with Std_Dev 0.
   function Exact (Value : Real) return Measured
   is ((Value => Value, Std_Dev => 0.0));

   --  Correlation of the inputs, in argument order (rows and columns 1 ..
   --  the number of measured inputs of the call). The default is identity.
   type Correlation is array (1 .. 3, 1 .. 3) of Real;
   Independent : constant Correlation :=
     [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

   type Note_Kind is (No_Note, Near_Limit);
   type Input_Name is (No_Input, Lambda, Alpha, Beta, X);
   --  A warning. Near_Limit: the range of the named input (nominal +/- 2
   --  Std_Dev) reaches the edge of its domain or the lambda = 0 corner.
   type Note is record
      Kind  : Note_Kind := No_Note;
      Input : Input_Name := No_Input;
   end record;

   type Gradient is array (Positive range <>) of Real;

   --  One output: value, Std_Dev, gradient and note, or unavailable.
   type Result is private;
   --  False when the output is unavailable (see Reason).
   function Available (Item : Result) return Boolean;
   --  The next four raise Unavailable_Output when Item is unavailable.
   function Value (Item : Result) return Real;
   function Std_Dev (Item : Result) return Real;
   --  The partial derivatives, in the order of the measured inputs.
   function Gradient_Of (Item : Result) return Gradient;
   function Note_Of (Item : Result) return Note;
   function Reason (Item : Result) return String;
   --  "value +/- std_dev" and, with a note, " (note: near_limit: x)".
   function Image (Item : Result) return String;
   function Image (Item : Note) return String;

   --  The value and the x slope of a polynomial.
   type Pair_Result is record
      Value, Derivative : Result;
   end record;

   --  alpha(k) and beta(k) of the monic recurrence (plain function
   --  Recurrence_Coefficients).
   type Coefficient_Pair is record
      Alpha, Beta : Result;
   end record;

   --  The measured parameters of the family, in argument order: Laguerre
   --  Alpha in P1; Gegenbauer Lambda in P1; Jacobi Alpha in P1, Beta in P2.
   --  Other families have no measured input, so both outputs are exact.
   function Recurrence_Coefficients
     (Kind : Base.Family_Kind;
      K    : Natural;
      P1   : Measured := (0.0, 0.0);
      P2   : Measured := (0.0, 0.0);
      Corr : Correlation := Independent) return Coefficient_Pair;

   function Legendre_P
     (N : Natural; X : Measured; Corr : Correlation := Independent)
      return Result;
   function Legendre_P_With_Derivative
     (N : Natural; X : Measured; Corr : Correlation := Independent)
      return Pair_Result;
   function Chebyshev_T
     (N : Natural; X : Measured; Corr : Correlation := Independent)
      return Result;
   function Chebyshev_T_With_Derivative
     (N : Natural; X : Measured; Corr : Correlation := Independent)
      return Pair_Result;
   function Chebyshev_U
     (N : Natural; X : Measured; Corr : Correlation := Independent)
      return Result;
   function Chebyshev_U_With_Derivative
     (N : Natural; X : Measured; Corr : Correlation := Independent)
      return Pair_Result;
   function Hermite_H
     (N : Natural; X : Measured; Corr : Correlation := Independent)
      return Result;
   function Hermite_H_With_Derivative
     (N : Natural; X : Measured; Corr : Correlation := Independent)
      return Pair_Result;
   function Hermite_He
     (N : Natural; X : Measured; Corr : Correlation := Independent)
      return Result;
   function Hermite_He_With_Derivative
     (N : Natural; X : Measured; Corr : Correlation := Independent)
      return Pair_Result;
   function Laguerre_L
     (N : Natural; X : Measured; Corr : Correlation := Independent)
      return Result;
   function Laguerre_L_With_Derivative
     (N : Natural; X : Measured; Corr : Correlation := Independent)
      return Pair_Result;
   function Gen_Laguerre_L
     (N     : Natural;
      Alpha : Measured;
      X     : Measured;
      Corr  : Correlation := Independent) return Result;
   function Gen_Laguerre_L_With_Derivative
     (N     : Natural;
      Alpha : Measured;
      X     : Measured;
      Corr  : Correlation := Independent) return Pair_Result;
   function Gegenbauer_C
     (N      : Natural;
      Lambda : Measured;
      X      : Measured;
      Corr   : Correlation := Independent) return Result;
   function Gegenbauer_C_With_Derivative
     (N      : Natural;
      Lambda : Measured;
      X      : Measured;
      Corr   : Correlation := Independent) return Pair_Result;
   function Jacobi_P
     (N           : Natural;
      Alpha, Beta : Measured;
      X           : Measured;
      Corr        : Correlation := Independent) return Result;
   function Jacobi_P_With_Derivative
     (N           : Natural;
      Alpha, Beta : Measured;
      X           : Measured;
      Corr        : Correlation := Independent) return Pair_Result;

private
   type Result is record
      Ok       : Boolean := False;
      Val, Dev : Real := 0.0;
      Count    : Natural := 0;
      Grad     : Gradient (1 .. 3) := [others => 0.0];
      Warn     : Note;
   end record;
end Ricemath_Orthopoly_Uncertain;
