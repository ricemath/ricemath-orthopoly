with Ricemath_Orthopoly_Checks;
with Ricemath_Orthopoly_Recur;

package body Ricemath_Orthopoly_Gegenbauer is
   package Checks is new Ricemath_Orthopoly_Checks (Base);
   package Recur is new Ricemath_Orthopoly_Recur (Base);
   subtype Real is Base.Real;
   use type Real;

   Lambda_Reason : constant String :=
     "must be finite, greater than -1/2 and not 0";

   --  Rust Family::Gegenbauer check: lambda finite, above -1/2, not zero.
   function Check_Lambda (Lambda : Real) return Base.Error;
   function Check_Lambda (Lambda : Real) return Base.Error
   is (if Checks.Is_Ok (Checks.Check_Finite ("lambda", Lambda))
         and then Lambda > -Base.Half
         and then Lambda /= Base.Zero
       then Checks.No_Error
       else Checks.Invalid ("lambda", Lambda_Reason));

   --  Rust check_order, family check, then check_finite.
   function Check (N : Natural; Lambda, X : Real) return Base.Error;
   function Check (N : Natural; Lambda, X : Real) return Base.Error is
      Item : Base.Error := Checks.Check_Order ("n", Checks.Count (N));
   begin
      if Checks.Is_Ok (Item) then
         Item := Check_Lambda (Lambda);
      end if;
      return
        (if Checks.Is_Ok (Item) then Checks.Check_Finite ("x", X) else Item);
   end Check;

   function Gegenbauer_C
     (N : Natural; Lambda, X : Real) return Base.Value_Result
   is
      Item : constant Base.Error := Check (N, Lambda, X);

      --  Rust gegenbauer::coef: A = 2 (k+lambda) / (k+1), B = 0,
      --  C = (k+2 lambda-1) / (k+1).
      function Coef (K : Natural) return Recur.Coefficients
      is ((Base.Two * (Real (K) + Lambda) / Real (K + 1),
           Base.Zero,
           (Real (K) + Base.Two * Lambda - Base.One) / Real (K + 1)));
   begin
      if Checks.Is_Ok (Item) then
         return (Success => True, Value => Recur.Value (N, X, Coef'Access));
      end if;
      return (Success => False, Failure => Item);
   end Gegenbauer_C;

   function Gegenbauer_C_With_Derivative
     (N : Natural; Lambda, X : Real) return Base.Derivative_Result
   is
      Item         : constant Base.Error := Check (N, Lambda, X);
      Value, Slope : Real;

      function Coef (K : Natural) return Recur.Coefficients
      is ((Base.Two * (Real (K) + Lambda) / Real (K + 1),
           Base.Zero,
           (Real (K) + Base.Two * Lambda - Base.One) / Real (K + 1)));
   begin
      if not Checks.Is_Ok (Item) then
         return (Success => False, Failure => Item);
      end if;
      Recur.Value_And_Derivative (N, X, Coef'Access, Value, Slope);
      return (Success => True, Value => Value, Derivative => Slope);
   end Gegenbauer_C_With_Derivative;

   procedure Gegenbauer_C_All
     (Lambda, X : Real;
      Values    : in out Base.Real_Array;
      Result    : out Base.Error)
   is
      function Coef (K : Natural) return Recur.Coefficients
      is ((Base.Two * (Real (K) + Lambda) / Real (K + 1),
           Base.Zero,
           (Real (K) + Base.Two * Lambda - Base.One) / Real (K + 1)));
   begin
      Result := Checks.Check_Slice ("out", Values'Length, 1);
      if Checks.Is_Ok (Result) then
         Result := Check_Lambda (Lambda);
      end if;
      if Checks.Is_Ok (Result) then
         Result := Checks.Check_Finite ("x", X);
      end if;
      if Checks.Is_Ok (Result) then
         Recur.Fill (X, Values, Coef'Access);
      end if;
   end Gegenbauer_C_All;
end Ricemath_Orthopoly_Gegenbauer;
