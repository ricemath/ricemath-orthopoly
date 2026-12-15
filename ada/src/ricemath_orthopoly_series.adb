with Ricemath_Orthopoly_Checks;

package body Ricemath_Orthopoly_Series is
   package Checks is new Ricemath_Orthopoly_Checks (Base);
   subtype Real is Base.Real;
   use type Real;
   pragma Style_Checks ("-s");  --  Private helpers have no separate spec.

   --  Rust check_inputs: slice, each coefficient, then x.
   function Check (Coeffs : Base.Real_Array; X : Real) return Base.Error is
      Slice : constant Base.Error :=
        Checks.Check_Slice ("coeffs", Coeffs'Length, 1);
   begin
      if not Checks.Is_Ok (Slice) then
         return Slice;
      end if;
      for C of Coeffs loop
         if not Checks.Is_Ok (Checks.Check_Finite ("coeffs", C)) then
            return Checks.Check_Finite ("coeffs", C);
         end if;
      end loop;
      return Checks.Check_Finite ("x", X);
   end Check;

   function Chebyshev_Series
     (Coeffs : Base.Real_Array; X : Real) return Base.Value_Result
   is
      Item   : constant Base.Error := Check (Coeffs, X);
      B1, B2 : Real := Base.Zero;
      B      : Real;
   begin
      if not Checks.Is_Ok (Item) then
         return (Success => False, Failure => Item);
      end if;
      for K in reverse Coeffs'First + 1 .. Coeffs'Last loop
         B := Coeffs (K) + Base.Two * (X * B1) - B2;
         B2 := B1;
         B1 := B;
      end loop;
      return (Success => True, Value => Coeffs (Coeffs'First) + X * B1 - B2);
   end Chebyshev_Series;

   function Legendre_Series
     (Coeffs : Base.Real_Array; X : Real) return Base.Value_Result
   is
      Item   : constant Base.Error := Check (Coeffs, X);
      B1, B2 : Real := Base.Zero;
      B      : Real;
   begin
      if not Checks.Is_Ok (Item) then
         return (Success => False, Failure => Item);
      end if;
      for K in reverse 0 .. Coeffs'Length - 1 loop
         declare
            K1     : constant Real := Real (K + 1);
            A      : constant Real := Real (2 * K + 1) / K1;
            C_Next : constant Real := K1 / Real (K + 2);
         begin
            B := Coeffs (Coeffs'First + K) + A * (X * B1) - C_Next * B2;
         end;
         B2 := B1;
         B1 := B;
      end loop;
      return (Success => True, Value => B1);
   end Legendre_Series;
end Ricemath_Orthopoly_Series;
