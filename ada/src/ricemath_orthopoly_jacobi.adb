with Ricemath_Orthopoly_Checks;
with Ricemath_Orthopoly_Recur;

package body Ricemath_Orthopoly_Jacobi is
   package Checks is new Ricemath_Orthopoly_Checks (Base);
   package Recur is new Ricemath_Orthopoly_Recur (Base);
   subtype Real is Base.Real;
   use type Real;

   Reason : constant String := "must be finite and greater than -1";

   --  Rust check_above: finite and above -1.
   function Check_Above (Name : String; Value : Real) return Base.Error;
   function Check_Above (Name : String; Value : Real) return Base.Error
   is (if Checks.Is_Ok (Checks.Check_Finite (Name, Value))
         and then Value > -Base.One
       then Checks.No_Error
       else Checks.Invalid (Name, Reason));

   --  Rust Family::Jacobi check: alpha, then beta.
   function Check_Family (Alpha, Beta : Real) return Base.Error;
   function Check_Family (Alpha, Beta : Real) return Base.Error is
      Item : constant Base.Error := Check_Above ("alpha", Alpha);
   begin
      return
        (if Checks.Is_Ok (Item) then Check_Above ("beta", Beta) else Item);
   end Check_Family;

   --  Rust check_order, family check, then check_finite.
   function Check (N : Natural; Alpha, Beta, X : Real) return Base.Error;
   function Check (N : Natural; Alpha, Beta, X : Real) return Base.Error is
      Item : Base.Error := Checks.Check_Order ("n", Checks.Count (N));
   begin
      if Checks.Is_Ok (Item) then
         Item := Check_Family (Alpha, Beta);
      end if;
      return
        (if Checks.Is_Ok (Item) then Checks.Check_Finite ("x", X) else Item);
   end Check;

   --  Rust jacobi::coef, same order of operations.
   function Coef (K : Natural; Alpha, Beta : Real) return Recur.Coefficients;
   function Coef (K : Natural; Alpha, Beta : Real) return Recur.Coefficients is
      Sum : constant Real := Alpha + Beta;
   begin
      if K = 0 then
         return
           ((Sum + Base.Two) / Base.Two,
            (Alpha - Beta) / Base.Two,
            Base.Zero);
      end if;
      declare
         J   : constant Real := Real (K);
         S   : constant Real := Base.Two * J + Sum;
         Den : constant Real :=
           Base.Two * Real (K + 1) * (J + Sum + Base.One);
      begin
         return
           ((S + Base.One) * (S + Base.Two) / Den,
            (S + Base.One) * (Alpha * Alpha - Beta * Beta) / (Den * S),
            Base.Two * (J + Alpha) * (J + Beta) * (S + Base.Two) / (Den * S));
      end;
   end Coef;

   function Jacobi_P
     (N : Natural; Alpha, Beta, X : Real) return Base.Value_Result
   is
      Item : constant Base.Error := Check (N, Alpha, Beta, X);

      function Local (K : Natural) return Recur.Coefficients
      is (Coef (K, Alpha, Beta));
   begin
      if Checks.Is_Ok (Item) then
         return (Success => True, Value => Recur.Value (N, X, Local'Access));
      end if;
      return (Success => False, Failure => Item);
   end Jacobi_P;

   function Jacobi_P_With_Derivative
     (N : Natural; Alpha, Beta, X : Real) return Base.Derivative_Result
   is
      Item         : constant Base.Error := Check (N, Alpha, Beta, X);
      Value, Slope : Real;

      function Local (K : Natural) return Recur.Coefficients
      is (Coef (K, Alpha, Beta));
   begin
      if not Checks.Is_Ok (Item) then
         return (Success => False, Failure => Item);
      end if;
      Recur.Value_And_Derivative (N, X, Local'Access, Value, Slope);
      return (Success => True, Value => Value, Derivative => Slope);
   end Jacobi_P_With_Derivative;

   procedure Jacobi_P_All
     (Alpha, Beta, X : Real;
      Values         : in out Base.Real_Array;
      Result         : out Base.Error)
   is
      function Local (K : Natural) return Recur.Coefficients
      is (Coef (K, Alpha, Beta));
   begin
      Result := Checks.Check_Slice ("out", Values'Length, 1);
      if Checks.Is_Ok (Result) then
         Result := Check_Family (Alpha, Beta);
      end if;
      if Checks.Is_Ok (Result) then
         Result := Checks.Check_Finite ("x", X);
      end if;
      if Checks.Is_Ok (Result) then
         Recur.Fill (X, Values, Local'Access);
      end if;
   end Jacobi_P_All;
end Ricemath_Orthopoly_Jacobi;
