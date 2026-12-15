with Ricemath_Orthopoly;

--  Clenshaw sums of Chebyshev and Legendre series (Rust src/series.rs).
--  Chebyshev: b(k) = c(k) + 2 x b(k+1) - b(k+2) for k >= 1, result
--  c(0) + x b(1) - b(2). Legendre: b(k) = c(k) + A(k) x b(k+1)
--  - C(k+1) b(k+2) with A(k) = (2k+1)/(k+1), C(k) = k/(k+1), result b(0).
--  DLMF 18.9.1 and Table 18.9.1. x is dimensionless; the accuracy bound holds
--  on [-1, 1] only and a large |x| can give an infinity. Errors in order:
--  Empty_Slice or Order_Too_Large (name "coeffs"), Invalid_Input for the
--  first bad coefficient (name "coeffs"), then Invalid_Input for "x".

generic
   with package Base is new Ricemath_Orthopoly (<>);
package Ricemath_Orthopoly_Series with
    SPARK_Mode => Off
    --  Float arithmetic is outside SPARK.
is
   --  sum of Coeffs (Coeffs'First + k) T(k)(x). Units: none.
   function Chebyshev_Series
     (Coeffs : Base.Real_Array; X : Base.Real) return Base.Value_Result;
   --  sum of Coeffs (Coeffs'First + k) P(k)(x). Units: none.
   function Legendre_Series
     (Coeffs : Base.Real_Array; X : Base.Real) return Base.Value_Result;
end Ricemath_Orthopoly_Series;
