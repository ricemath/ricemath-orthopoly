with Ricemath_Orthopoly;

--  Hermite polynomials H(n)(x) and He(n)(x) (Rust src/hermite.rs).
--  Recurrences of DLMF 18.9.1 and Table 18.9.1:
--  H(k+1) = 2 x H(k) - 2 k H(k-1), with H(0) = 1 and H(1) = 2 x.
--  He(k+1) = x He(k) - k He(k-1), with He(0) = 1 and He(1) = x.
--  x is dimensionless and any finite value. A value that overflows is a
--  signed infinity, not an error.
--  Errors, checked in this order: Order_Too_Large for n > Max_Order (name
--  "n"), then Invalid_Input for x (name "x"). The _All procedures check
--  Empty_Slice and Order_Too_Large (name "out") first, then x. They write
--  nothing on error.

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
     (X      : Base.Real;
      Values : in out Base.Real_Array;
      Result : out Base.Error);

   --  He(n)(x), probabilists. Units: none.
   function Hermite_He (N : Natural; X : Base.Real) return Base.Value_Result;
   --  He(n)(x) and its slope with respect to x.
   function Hermite_He_With_Derivative
     (N : Natural; X : Base.Real) return Base.Derivative_Result;
   --  He(k)(x) into Values (Values'First + k) for each k.
   procedure Hermite_He_All
     (X      : Base.Real;
      Values : in out Base.Real_Array;
      Result : out Base.Error);
end Ricemath_Orthopoly_Hermite;
