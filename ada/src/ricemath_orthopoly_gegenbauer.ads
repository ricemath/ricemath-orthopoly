with Ricemath_Orthopoly;

--  Gegenbauer polynomials C(n)(lambda; x) (Rust src/gegenbauer.rs).
--  Recurrence of DLMF 18.9.1 and Table 18.9.1:
--  (k+1) p(k+1) = 2 (k+lambda) x p(k) - (k+2 lambda-1) p(k-1).
--  x and lambda are dimensionless. lambda must be finite, above -1/2 and not
--  zero; x is any finite value. A value that overflows is a signed infinity.
--  Errors, checked in this order: Order_Too_Large for n > Max_Order (name
--  "n"), Invalid_Input for lambda, then for x. The _All procedure checks
--  Empty_Slice and Order_Too_Large (name "out") first, then lambda, then x.
--  It writes nothing on error.

generic
   with package Base is new Ricemath_Orthopoly (<>);
package Ricemath_Orthopoly_Gegenbauer with
    SPARK_Mode => Off
    --  Float arithmetic is outside SPARK.
is
   --  C(n)(lambda; x). Units: none.
   function Gegenbauer_C
     (N : Natural; Lambda, X : Base.Real) return Base.Value_Result;
   --  C(n)(lambda; x) and its slope with respect to x.
   function Gegenbauer_C_With_Derivative
     (N : Natural; Lambda, X : Base.Real) return Base.Derivative_Result;
   --  C(k)(lambda; x) into Values (Values'First + k) for each k.
   procedure Gegenbauer_C_All
     (Lambda, X : Base.Real;
      Values    : in out Base.Real_Array;
      Result    : out Base.Error);
end Ricemath_Orthopoly_Gegenbauer;
