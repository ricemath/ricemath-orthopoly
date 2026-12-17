with Ricemath_Orthopoly_Checks;
with Ricemath_Orthopoly_Errors;
with Ricemath_Orthopoly_Recur;

package body Ricemath_Orthopoly_Legendre is
   package Checks is new Ricemath_Orthopoly_Checks (Base);
   package Recur is new Ricemath_Orthopoly_Recur (Base);
   subtype Real is Base.Real;
   use type Real;

   --  Rust legendre::coef: A = (2k+1)/(k+1), B = 0, C = k/(k+1).
   function Coef (K : Natural) return Recur.Coefficients;
   function Coef (K : Natural) return Recur.Coefficients is
      K1 : constant Real := Real (K + 1);
   begin
      return (Real (2 * K + 1) / K1, Base.Zero, Real (K) / K1);
   end Coef;

   --  Rust check_order, then check_finite.
   function Check (N : Natural; X : Real) return Base.Error;
   function Check (N : Natural; X : Real) return Base.Error is
      Item : constant Base.Error :=
        Checks.Check_Order ("n", Ricemath_Orthopoly_Errors.Count (N));
   begin
      return
        (if Checks.Is_Ok (Item) then Checks.Check_Finite ("x", X) else Item);
   end Check;

   procedure Legendre_P
     (N : Natural; X : Real; Item : out Real; Result : out Base.Error) is
   begin
      Item := Base.Zero;
      Result := Check (N, X);
      if Checks.Is_Ok (Result) then
         Item := Recur.Value (N, X, Coef'Access);
      end if;
   end Legendre_P;

   procedure Legendre_P_With_Derivative
     (N : Natural; X : Real; Item, Slope : out Real; Result : out Base.Error)
   is
   begin
      Item := Base.Zero;
      Slope := Base.Zero;
      Result := Check (N, X);
      if Checks.Is_Ok (Result) then
         Recur.Value_And_Derivative (N, X, Coef'Access, Item, Slope);
      end if;
   end Legendre_P_With_Derivative;

   function Legendre_P (N : Natural; X : Real) return Base.Value_Result is
      Item  : Real;
      Error : Base.Error;
   begin
      Legendre_P (N, X, Item, Error);
      return
        (if Checks.Is_Ok (Error)
         then (Success => True, Value => Item)
         else (Success => False, Failure => Error));
   end Legendre_P;

   function Legendre_P_With_Derivative
     (N : Natural; X : Real) return Base.Derivative_Result
   is
      Item, Slope : Real;
      Error       : Base.Error;
   begin
      Legendre_P_With_Derivative (N, X, Item, Slope, Error);
      return
        (if Checks.Is_Ok (Error)
         then (Success => True, Value => Item, Derivative => Slope)
         else (Success => False, Failure => Error));
   end Legendre_P_With_Derivative;

   procedure Legendre_P_All
     (X : Real; Values : in out Base.Real_Array; Result : out Base.Error) is
   begin
      Result := Checks.Check_Slice ("out", Values'Length, 1);
      if Checks.Is_Ok (Result) then
         Result := Checks.Check_Finite ("x", X);
      end if;
      if Checks.Is_Ok (Result) then
         Recur.Fill (X, Values, Coef'Access);
      end if;
   end Legendre_P_All;
end Ricemath_Orthopoly_Legendre;
