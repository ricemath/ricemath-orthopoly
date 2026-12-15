with Ada.Numerics.Generic_Elementary_Functions;

generic
   type Real is digits <>;
   --  Native floating arithmetic is outside SPARK.
package Ricemath_Orthopoly_Floats with SPARK_Mode => Off is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Overflow (X : Real) return Real
   is (X * 2.0);
   Infinity : constant Real := Overflow (Real'Last);
   NaN      : constant Real := Infinity - Infinity;
   function Is_Nan (X : Real) return Boolean
   is (X /= X);
   function Is_Finite (X : Real) return Boolean
   is (abs X <= Real'Last);
   function Is_Sign_Negative (X : Real) return Boolean
   is (Real'Copy_Sign (1.0, X) < 0.0);
   function Copy_Sign (X, Sign : Real) return Real
   is (Real'Copy_Sign (X, Sign));
   function Absolute (X : Real) return Real
   is (abs X);
   function From_F64 (X : Long_Float) return Real
   is (if Long_Long_Float (abs X)
         >= Long_Long_Float (Real'Last)
            + 2.0**(Real'Machine_Emax - Real'Machine_Mantissa - 1)
       then (if X > 0.0 then Infinity else -Infinity)
       elsif X > Long_Float (Real'Last)
       then Real'Last
       elsif X < -Long_Float (Real'Last)
       then -Real'Last
       else Real (X));
   function From_Natural (X : Natural) return Real
   is (Real (X));
   function To_F64 (X : Real) return Long_Float
   is (Long_Float (X));
   function Maximum (X, Y : Real) return Real
   is (if X >= Y or else Is_Nan (Y) then X else Y);
   function Minimum (X, Y : Real) return Real
   is (if X <= Y or else Is_Nan (Y) then X else Y);
   function Sqrt (X : Real) return Real;
   function Ln (X : Real) return Real;
   function Exp (X : Real) return Real;
   function Sin (X : Real) return Real;
   function Cos (X : Real) return Real;
   function Pow (X, Y : Real) return Real;
   function Hypot (X, Y : Real) return Real;
   function Ln_Gamma (X : Real) return Real;
end Ricemath_Orthopoly_Floats;
