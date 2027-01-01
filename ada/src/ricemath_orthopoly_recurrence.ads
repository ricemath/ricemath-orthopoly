with Ricemath_Orthopoly;

--  Monic recurrence (Rust src/recurrence.rs): x p(k) = p(k+1)
--  + alpha(k) p(k) + beta(k) p(k-1). DLMF 3.5.30, Table 18.3.1. No units.
--  Errors: Order_Too_Large ("k"), then Invalid_Input ("alpha", "beta",
--  "lambda"). The table also checks the "alpha" slice, then "beta" length.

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

   --  Validate the family parameters in argument order.
   function Family_Check (Item : Base.Family) return Base.Error;

   --  (alpha(k), beta(k)). Units: none. Errors: "k", family parameter.
   function Recurrence_Coefficients
     (Item : Base.Family; K : Natural) return Pair_Result;
   --  alpha(k) and beta(k) into Alpha (Alpha'First + k) and Beta likewise.
   procedure Recurrence_Table
     (Item        : Base.Family;
      Alpha, Beta : in out Base.Real_Array;
      Result      : out Base.Error);
end Ricemath_Orthopoly_Recurrence;
