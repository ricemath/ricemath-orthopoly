with Ricemath_Orthopoly;

--  Chebyshev polynomials T(n)(x) and U(n)(x) (Rust src/chebyshev.rs).
--  Recurrence of DLMF 18.9.1: p(k+1) = 2 x p(k) - p(k-1); T(1) = x,
--  U(1) = 2 x.
--  x is a finite, dimensionless coordinate, not an angle. On [-1, 1],
--  |T(n)| <= 1 and |U(n)| <= n + 1; outside it a value can overflow to a
--  signed infinity. Errors, checked in this order:
--  Order_Too_Large for n > Max_Order (name "n"), Invalid_Input for NaN or
--  infinite x (name "x"). The _All procedures check Empty_Slice and
--  Order_Too_Large (name "out") first, then x. They write nothing on error.

generic
   with package Base is new Ricemath_Orthopoly (<>);
package Ricemath_Orthopoly_Chebyshev
  with SPARK_Mode => Off
--  Float arithmetic is outside SPARK.
is
   --  T(n)(x), the first kind. Units: none.
   function Chebyshev_T
     (N : Natural; X : Base.Real) return Base.Value_Result;
   --  T(n)(x) and T(n)'(x); T(n)'(1) = n**2.
   function Chebyshev_T_With_Derivative
     (N : Natural; X : Base.Real) return Base.Derivative_Result;
   --  T(k)(x) into Values (Values'First + k) for each k.
   procedure Chebyshev_T_All
     (X : Base.Real; Values : in out Base.Real_Array; Result : out Base.Error);
   --  U(n)(x), the second kind. Units: none.
   function Chebyshev_U
     (N : Natural; X : Base.Real) return Base.Value_Result;
   --  U(n)(x) and U(n)'(x).
   function Chebyshev_U_With_Derivative
     (N : Natural; X : Base.Real) return Base.Derivative_Result;
   --  U(k)(x) into Values (Values'First + k) for each k.
   procedure Chebyshev_U_All
     (X : Base.Real; Values : in out Base.Real_Array; Result : out Base.Error);
end Ricemath_Orthopoly_Chebyshev;
