with Ricemath_Orthopoly;

--  Monic recurrence coefficients (Rust src/recurrence.rs).
--  x p(k) = p(k+1) + alpha(k) p(k) + beta(k) p(k-1); beta(0) is the integral
--  of the weight. DLMF 3.5.30, Table 18.3.1 and 18.9.2. Symmetric families
--  have alpha(k) = 0 exactly. Parameters are dimensionless: Laguerre alpha
--  and Jacobi alpha, beta above -1; Gegenbauer lambda above -1/2, not 0.
--  Errors in order: Order_Too_Large for K above Max_Order (name "k"), then
--  Invalid_Input for "alpha", "beta" or "lambda". The table procedure checks
--  "alpha" (Empty_Slice, Order_Too_Large), then "beta" (Length_Mismatch),
--  then the family, and writes nothing on error.

generic
   with package Base is new Ricemath_Orthopoly (<>);
package Ricemath_Orthopoly_Recurrence with
    SPARK_Mode => Off
    --  Float arithmetic is outside SPARK.
is
   type Pair_Result (Success : Boolean := True) is record
      case Success is
         when True =>
            Alpha, Beta : Base.Real := 0.0;

         when False =>
            Failure : Base.Error;
      end case;
   end record;

   --  (alpha(k), beta(k)). Units: none. Errors: "k", family parameter.
   function Recurrence_Coefficients
     (Item : Base.Family; K : Natural) return Pair_Result;
   --  alpha(k) and beta(k) into Alpha (Alpha'First + k) and Beta likewise.
   procedure Recurrence_Table
     (Item        : Base.Family;
      Alpha, Beta : in out Base.Real_Array;
      Result      : out Base.Error);
end Ricemath_Orthopoly_Recurrence;
