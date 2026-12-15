with Ricemath_Orthopoly;

--  Laguerre polynomials L(n)(x) and generalized L(n, alpha)(x) (Rust
--  src/laguerre.rs). DLMF 18.9.1: (k+1) p(k+1) = (2k+1+alpha-x) p(k)
--  - (k+alpha) p(k-1), p(0) = 1. Alpha = 0 gives L(n). x and alpha are
--  dimensionless; alpha must be finite and above -1. Overflow gives an
--  infinity. Errors in order: "n" (Order_Too_Large), "alpha", "x". The
--  _All procedures check "out" (Empty_Slice, Order_Too_Large) first, then
--  "alpha", then "x", and write nothing on error.

generic
   with package Base is new Ricemath_Orthopoly (<>);
package Ricemath_Orthopoly_Laguerre with
    SPARK_Mode => Off
    --  Float arithmetic is outside SPARK.
is
   --  L(n)(x). Units: none. Errors: "n", "x".
   function Laguerre_L (N : Natural; X : Base.Real) return Base.Value_Result;
   --  L(n)(x) and its slope with respect to x.
   function Laguerre_L_With_Derivative
     (N : Natural; X : Base.Real) return Base.Derivative_Result;
   --  L(k)(x) into Values (Values'First + k) for each k.
   procedure Laguerre_L_All
     (X : Base.Real; Values : in out Base.Real_Array; Result : out Base.Error);
   --  L(n, alpha)(x). Units: none. Errors: "n", "alpha", "x".
   function Gen_Laguerre_L
     (N : Natural; Alpha, X : Base.Real) return Base.Value_Result;
   --  L(n, alpha)(x) and its slope with respect to x.
   function Gen_Laguerre_L_With_Derivative
     (N : Natural; Alpha, X : Base.Real) return Base.Derivative_Result;
   --  L(k, alpha)(x) into Values (Values'First + k) for each k.
   procedure Gen_Laguerre_L_All
     (Alpha, X : Base.Real;
      Values   : in out Base.Real_Array;
      Result   : out Base.Error);
end Ricemath_Orthopoly_Laguerre;
