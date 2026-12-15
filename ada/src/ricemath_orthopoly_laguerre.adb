with Ricemath_Orthopoly_Checks;
with Ricemath_Orthopoly_Recur;

package body Ricemath_Orthopoly_Laguerre is
   package Checks is new Ricemath_Orthopoly_Checks (Base);
   package Recur is new Ricemath_Orthopoly_Recur (Base);
   subtype Real is Base.Real;
   use type Real;
   pragma Style_Checks ("-s");  --  Private helpers have no separate spec.

   --  Rust Family::Laguerre check: alpha finite and above -1.
   function Check_Alpha (Alpha : Real) return Base.Error
   is (if Checks.Is_Ok (Checks.Check_Finite ("alpha", Alpha))
         and then Alpha > -Base.One
       then Checks.No_Error
       else Checks.Invalid ("alpha", "must be finite and greater than -1"));

   --  Rust check_order, family check, then check_finite.
   function Check (N : Natural; Alpha, X : Real) return Base.Error
   is (if not Checks.Is_Ok (Checks.Check_Order ("n", Checks.Count (N)))
       then Checks.Check_Order ("n", Checks.Count (N))
       elsif not Checks.Is_Ok (Check_Alpha (Alpha))
       then Check_Alpha (Alpha)
       else Checks.Check_Finite ("x", X));

   --  Rust laguerre::coef: A = -1/(k+1), B = (2k+1+alpha)/(k+1),
   --  C = (k+alpha)/(k+1), same order of operations.
   function Coef (K : Natural; Alpha : Real) return Recur.Coefficients is
      K1 : constant Real := Real (K + 1);
   begin
      return
        (-Base.One / K1,
         (Real (2 * K + 1) + Alpha) / K1,
         (Real (K) + Alpha) / K1);
   end Coef;

   function Value_Of (N : Natural; Alpha, X : Real) return Base.Value_Result
   is
      Item : constant Base.Error := Check (N, Alpha, X);

      function Step (K : Natural) return Recur.Coefficients
      is (Coef (K, Alpha));
   begin
      if Checks.Is_Ok (Item) then
         return (Success => True, Value => Recur.Value (N, X, Step'Access));
      end if;
      return (Success => False, Failure => Item);
   end Value_Of;

   function Slope_Of
     (N : Natural; Alpha, X : Real) return Base.Derivative_Result
   is
      Item         : constant Base.Error := Check (N, Alpha, X);
      Value, Slope : Real;

      function Step (K : Natural) return Recur.Coefficients
      is (Coef (K, Alpha));
   begin
      if not Checks.Is_Ok (Item) then
         return (Success => False, Failure => Item);
      end if;
      Recur.Value_And_Derivative (N, X, Step'Access, Value, Slope);
      return (Success => True, Value => Value, Derivative => Slope);
   end Slope_Of;

   procedure Fill_All
     (Alpha, X : Real;
      Values   : in out Base.Real_Array;
      Result   : out Base.Error)
   is
      function Step (K : Natural) return Recur.Coefficients
      is (Coef (K, Alpha));
   begin
      Result := Checks.Check_Slice ("out", Values'Length, 1);
      if Checks.Is_Ok (Result) then
         Result := Check_Alpha (Alpha);
      end if;
      if Checks.Is_Ok (Result) then
         Result := Checks.Check_Finite ("x", X);
      end if;
      if Checks.Is_Ok (Result) then
         Recur.Fill (X, Values, Step'Access);
      end if;
   end Fill_All;

   function Laguerre_L (N : Natural; X : Real) return Base.Value_Result
   is (Value_Of (N, Base.Zero, X));

   function Laguerre_L_With_Derivative
     (N : Natural; X : Real) return Base.Derivative_Result
   is (Slope_Of (N, Base.Zero, X));

   procedure Laguerre_L_All
     (X : Real; Values : in out Base.Real_Array; Result : out Base.Error) is
   begin
      Fill_All (Base.Zero, X, Values, Result);
   end Laguerre_L_All;

   function Gen_Laguerre_L
     (N : Natural; Alpha, X : Real) return Base.Value_Result
   is (Value_Of (N, Alpha, X));

   function Gen_Laguerre_L_With_Derivative
     (N : Natural; Alpha, X : Real) return Base.Derivative_Result
   is (Slope_Of (N, Alpha, X));

   procedure Gen_Laguerre_L_All
     (Alpha, X : Real;
      Values   : in out Base.Real_Array;
      Result   : out Base.Error) is
   begin
      Fill_All (Alpha, X, Values, Result);
   end Gen_Laguerre_L_All;
end Ricemath_Orthopoly_Laguerre;
