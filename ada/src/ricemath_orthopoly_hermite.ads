with Ricemath_Orthopoly;

--  Hermite polynomials H(n)(x) and He(n)(x) (Rust src/hermite.rs).
--  DLMF 18.9.1: H(k+1) = 2 x H(k) - 2 k H(k-1), H(0) = 1, H(1) = 2 x.
--  He(k+1) = x He(k) - k He(k-1), He(0) = 1, He(1) = x.
--  x is dimensionless and finite. Overflow gives an infinity.
--  Errors in order: "n" (Order_Too_Large), "x". The _All procedures check
--  "out" (Empty_Slice, Order_Too_Large) first, then "x", and write nothing
--  on error.

generic
   with package Base is new Ricemath_Orthopoly (<>);
package Ricemath_Orthopoly_Hermite with
    SPARK_Mode => Off
    --  Float arithmetic is outside SPARK.
is
   --  H(n)(x), physicists. Units: none.
   function Hermite_H (N : Natural; X : Base.Real) return Base.Value_Result;
   --  H(n)(x) and its slope with respect to x.
   function Hermite_H_With_Derivative
     (N : Natural; X : Base.Real) return Base.Derivative_Result;
   --  H(k)(x) into Values (Values'First + k) for each k.
   procedure Hermite_H_All
     (X : Base.Real; Values : in out Base.Real_Array; Result : out Base.Error);

   --  He(n)(x), probabilists. Units: none.
   function Hermite_He (N : Natural; X : Base.Real) return Base.Value_Result;
   --  He(n)(x) and its slope with respect to x.
   function Hermite_He_With_Derivative
     (N : Natural; X : Base.Real) return Base.Derivative_Result;
   --  He(k)(x) into Values (Values'First + k) for each k.
   procedure Hermite_He_All
     (X : Base.Real; Values : in out Base.Real_Array; Result : out Base.Error);
end Ricemath_Orthopoly_Hermite;
