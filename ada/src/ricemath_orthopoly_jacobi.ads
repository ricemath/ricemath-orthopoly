with Ricemath_Orthopoly;

--  Jacobi polynomials P(n)(alpha, beta; x) (Rust src/jacobi.rs).
--  Recurrence of DLMF 18.9.2 and Table 18.9.1:
--  p(k+1) = (A(k) x + B(k)) p(k) - C(k) p(k-1), with p(0) = 1 and
--  p(1) = ((alpha+beta+2) x + alpha-beta) / 2.
--  x, alpha and beta are dimensionless. alpha and beta must be finite and
--  above -1; x is any finite value. A value that overflows is a signed
--  infinity, not an error.
--  Errors, checked in this order: Order_Too_Large for n > Max_Order (name
--  "n"), Invalid_Input for alpha, for beta, then for x. The _All procedure
--  checks Empty_Slice and Order_Too_Large (name "out") first, then alpha,
--  beta and x. It writes nothing on error.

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
