with Ricemath_Orthopoly;

--  The three-term recurrence engine (Rust src/recur.rs).
--  p(k+1) = (A x + B) p(k) - C p(k-1), with p(0) = 1 and p(-1) = 0.
--  A term that overflows gives a signed infinity, never NaN.

generic
   with package Base is new Ricemath_Orthopoly (<>);
package Ricemath_Orthopoly_Recur with
    SPARK_Mode => Off
    --  Float arithmetic is outside SPARK.
is
   subtype Real is Base.Real;
   type Coefficients is record
      A, B, C : Real;
   end record;
   --  p(n)(x): one value.
   function Value
     (N    : Natural;
      X    : Real;
      Coef : not null access function (K : Natural) return Coefficients)
      return Real;
   --  p(n)(x) and its derivative with respect to x.
   procedure Value_And_Derivative
     (N           : Natural;
      X           : Real;
      Coef        : not null access function (K : Natural) return Coefficients;
      Item, Slope : out Real);
   --  Writes p(k)(x) into Values (Values'First + k) for every index.
   procedure Fill
     (X      : Real;
      Values : in out Base.Real_Array;
      Coef   : not null access function (K : Natural) return Coefficients);
end Ricemath_Orthopoly_Recur;
