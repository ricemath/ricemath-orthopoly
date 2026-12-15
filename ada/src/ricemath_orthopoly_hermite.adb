with Ricemath_Orthopoly_Checks;
with Ricemath_Orthopoly_Recur;

package body Ricemath_Orthopoly_Hermite is
   package Checks is new Ricemath_Orthopoly_Checks (Base);
   package Recur is new Ricemath_Orthopoly_Recur (Base);
   subtype Real is Base.Real;

   --  Rust coef_h: A = 2, B = 0, C = 2 k.
   function Coef_H (K : Natural) return Recur.Coefficients
   is ((Base.Two, Base.Zero, Real (2 * K)));

   --  Rust coef_he: A = 1, B = 0, C = k.
   function Coef_He (K : Natural) return Recur.Coefficients
   is ((Base.One, Base.Zero, Real (K)));

   --  Rust check_order, then check_finite.
   function Check (N : Natural; X : Real) return Base.Error;
   function Check (N : Natural; X : Real) return Base.Error is
      Item : constant Base.Error := Checks.Check_Order ("n", Checks.Count (N));
   begin
      return
        (if Checks.Is_Ok (Item) then Checks.Check_Finite ("x", X) else Item);
   end Check;

   --  Rust slice check, then check_finite; fills when both pass.
   procedure Fill_All
     (X      : Real;
      Values : in out Base.Real_Array;
      Coef   :
        not null access function (K : Natural) return Recur.Coefficients;
      Result : out Base.Error);
   procedure Fill_All
     (X      : Real;
      Values : in out Base.Real_Array;
      Coef   :
        not null access function (K : Natural) return Recur.Coefficients;
      Result : out Base.Error) is
   begin
      Result := Checks.Check_Slice ("out", Values'Length, 1);
      if Checks.Is_Ok (Result) then
         Result := Checks.Check_Finite ("x", X);
      end if;
      if Checks.Is_Ok (Result) then
         Recur.Fill (X, Values, Coef);
      end if;
   end Fill_All;

   function Value_Of
     (N    : Natural;
      X    : Real;
      Coef : not null access function (K : Natural) return Recur.Coefficients)
      return Base.Value_Result;
   function Value_Of
     (N    : Natural;
      X    : Real;
      Coef : not null access function (K : Natural) return Recur.Coefficients)
      return Base.Value_Result
   is
      Item : constant Base.Error := Check (N, X);
   begin
      if Checks.Is_Ok (Item) then
         return (Success => True, Value => Recur.Value (N, X, Coef));
      end if;
      return (Success => False, Failure => Item);
   end Value_Of;

   function Slope_Of
     (N    : Natural;
      X    : Real;
      Coef : not null access function (K : Natural) return Recur.Coefficients)
      return Base.Derivative_Result;
   function Slope_Of
     (N    : Natural;
      X    : Real;
      Coef : not null access function (K : Natural) return Recur.Coefficients)
      return Base.Derivative_Result
   is
      Item         : constant Base.Error := Check (N, X);
      Value, Slope : Real;
   begin
      if not Checks.Is_Ok (Item) then
         return (Success => False, Failure => Item);
      end if;
      Recur.Value_And_Derivative (N, X, Coef, Value, Slope);
      return (Success => True, Value => Value, Derivative => Slope);
   end Slope_Of;

   function Hermite_H (N : Natural; X : Real) return Base.Value_Result
   is (Value_Of (N, X, Coef_H'Access));

   function Hermite_H_With_Derivative
     (N : Natural; X : Real) return Base.Derivative_Result
   is (Slope_Of (N, X, Coef_H'Access));

   procedure Hermite_H_All
     (X      : Real;
      Values : in out Base.Real_Array;
      Result : out Base.Error) is
   begin
      Fill_All (X, Values, Coef_H'Access, Result);
   end Hermite_H_All;

   function Hermite_He (N : Natural; X : Real) return Base.Value_Result
   is (Value_Of (N, X, Coef_He'Access));

   function Hermite_He_With_Derivative
     (N : Natural; X : Real) return Base.Derivative_Result
   is (Slope_Of (N, X, Coef_He'Access));

   procedure Hermite_He_All
     (X      : Real;
      Values : in out Base.Real_Array;
      Result : out Base.Error) is
   begin
      Fill_All (X, Values, Coef_He'Access, Result);
   end Hermite_He_All;
end Ricemath_Orthopoly_Hermite;
