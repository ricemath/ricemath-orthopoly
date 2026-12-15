with Ricemath_Orthopoly;

--  Legendre polynomials P_n(x) (the part of Rust src/legendre.rs that the
--  Gauss rules call). x is dimensionless. Errors, in the order of the checks:
--  Order_Too_Large (n), then Invalid_Input (x, not finite). The _All
--  procedure checks "out" (Empty_Slice, Order_Too_Large) first, then "x",
--  and writes nothing on error. Overflow gives an infinity.

generic
   with package Base is new Ricemath_Orthopoly (<>);
package Ricemath_Orthopoly_Legendre with
    SPARK_Mode => Off
    --  Float arithmetic is outside SPARK.
is
   --  P_n(x) from the recurrence (k+1) P(k+1) = (2k+1) x P(k) - k P(k-1).
   procedure Legendre_P
     (N      : Natural;
      X      : Base.Real;
      Item   : out Base.Real;
      Result : out Base.Error);

   --  P_n(x) and the derivative P_n'(x).
   procedure Legendre_P_With_Derivative
     (N           : Natural;
      X           : Base.Real;
      Item, Slope : out Base.Real;
      Result      : out Base.Error);

   --  P_n(x) as a result value. Units: none. Errors: "n", "x".
   function Legendre_P
     (N : Natural; X : Base.Real) return Base.Value_Result;

   --  P_n(x) and P_n'(x) as a result value.
   function Legendre_P_With_Derivative
     (N : Natural; X : Base.Real) return Base.Derivative_Result;

   --  P_k(x) into Values (Values'First + k) for each k.
   procedure Legendre_P_All
     (X : Base.Real; Values : in out Base.Real_Array; Result : out Base.Error);
end Ricemath_Orthopoly_Legendre;
