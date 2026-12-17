with Ricemath_Orthopoly;

--  Jacobi polynomials P(n)(alpha, beta; x) (Rust src/jacobi.rs).
--  DLMF 18.9.2: p(k+1) = (A(k) x + B(k)) p(k) - C(k) p(k-1), p(0) = 1,
--  p(1) = ((alpha+beta+2) x + alpha-beta) / 2. All inputs are dimensionless;
--  alpha and beta are finite and above -1. Overflow gives an infinity.
--  Errors in order: "n" (Order_Too_Large), "alpha", "beta", "x". The _All
--  procedure checks "out" (Empty_Slice, Order_Too_Large) first, then the
--  rest, and writes nothing on error.

generic
   with package Base is new Ricemath_Orthopoly (<>);
package Ricemath_Orthopoly_Jacobi with
    SPARK_Mode => Off
    --  Float arithmetic is outside SPARK.
is
   --  P(n)(alpha, beta; x). Units: none.
   function Jacobi_P
     (N : Natural; Alpha, Beta, X : Base.Real) return Base.Value_Result;
   --  P(n)(alpha, beta; x) and its slope with respect to x.
   function Jacobi_P_With_Derivative
     (N : Natural; Alpha, Beta, X : Base.Real) return Base.Derivative_Result;
   --  P(k)(alpha, beta; x) into Values (Values'First + k) for each k.
   procedure Jacobi_P_All
     (Alpha, Beta, X : Base.Real;
      Values         : in out Base.Real_Array;
      Result         : out Base.Error);
end Ricemath_Orthopoly_Jacobi;
