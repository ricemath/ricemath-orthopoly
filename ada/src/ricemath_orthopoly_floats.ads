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
   function Maximum (X, Y : Real) return Real
   is (if X >= Y or else Is_Nan (Y) then X else Y);
   function Minimum (X, Y : Real) return Real
   is (if X <= Y or else Is_Nan (Y) then X else Y);
   function Exp (X : Real) return Real;
   function Pow (X, Y : Real) return Real;
   function Hypot (X, Y : Real) return Real;
   function Ln_Gamma (X : Real) return Real;
   function Sqrt (X : Real) return Real
   is (if X < 0.0 or else Is_Nan (X) then NaN else Math.Sqrt (X));
   function Ln (X : Real) return Real
   is (if X < 0.0 or else Is_Nan (X)
       then NaN
       elsif X = 0.0
       then -Infinity
       else Math.Log (X));
   function Sin (X : Real) return Real
   is (if Is_Finite (X) then Math.Sin (X) else NaN);
   function Cos (X : Real) return Real
   is (if Is_Finite (X) then Math.Cos (X) else NaN);
end Ricemath_Orthopoly_Floats;
