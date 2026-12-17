with Ricemath_Orthopoly;

--  Clenshaw sums of Chebyshev and Legendre series (Rust src/series.rs).
--  DLMF 18.9.1. x is dimensionless; the bound holds on [-1, 1] only.
--  Errors: Empty_Slice or Order_Too_Large ("coeffs"), Invalid_Input for a
--  coefficient ("coeffs"), then Invalid_Input for "x".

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
