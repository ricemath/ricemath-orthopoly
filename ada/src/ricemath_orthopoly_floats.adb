package body Ricemath_Orthopoly_Floats is
   --  Wider intermediates avoid cancellation in the gamma recurrence.
   package Wide is new
     Ada.Numerics.Generic_Elementary_Functions (Long_Long_Float);
   function Exp (X : Real) return Real is
   begin
      return Math.Exp (X);
   exception
      when Constraint_Error =>
         return Infinity;
   end Exp;
   function Pow (X, Y : Real) return Real is
      Result : Real;
   begin
      if Y = 0.0 or else X = 1.0 then
         return 1.0;
      elsif Is_Nan (X) or else Is_Nan (Y) then
         return NaN;
      elsif abs X = 1.0 and then not Is_Finite (Y) then
         return 1.0;
      elsif abs X = Infinity then
         Result := (if Y < 0.0 then 0.0 else Infinity);
      elsif X = 0.0 then
         Result := (if Y < 0.0 then Infinity else 0.0);
      elsif X < 0.0 and then Real'Truncation (Y) /= Y then
         return NaN;
      else
         Result := Exp (Y * Ln (abs X));
      end if;
      return
        (if Real'Copy_Sign (1.0, X) < 0.0
           and then Is_Finite (Y)
           and then abs (Y - 2.0 * Real'Truncation (Y / 2.0)) = 1.0
         then -Result
         else Result);
   end Pow;
   function Hypot (X, Y : Real) return Real is
      A : constant Real := Maximum (abs X, abs Y);
      B : constant Real := Minimum (abs X, abs Y);
   begin
      return
        (if abs X = Infinity or else abs Y = Infinity
         then Infinity
         elsif Is_Nan (X) or else Is_Nan (Y)
         then NaN
         elsif A = 0.0
         then 0.0
         elsif Long_Long_Float (A) < 1.0E100
           and then Long_Long_Float (B) > 1.0E-100
         then
           Real
             (Wide.Sqrt
                (Long_Long_Float (A)
                 * Long_Long_Float (A)
                 + Long_Long_Float (B) * Long_Long_Float (B)))
         else A * Sqrt (1.0 + (B / A) * (B / A)));
   end Hypot;
   function Log_Gamma (X : Long_Long_Float) return Long_Long_Float;
   function Log_Gamma (X : Long_Long_Float) return Long_Long_Float is
      Z      : Long_Long_Float := X;
      Shift  : Long_Long_Float := 0.0;
      Q, Sum : Long_Long_Float;
      C64    : constant Long_Float := 0.9189385332046727;
   begin
      --  Shift the gamma recurrence before the Stirling expansion.
      while Z < 16.0 loop
         Shift := Shift + Wide.Log (Z);
         Z := Z + 1.0;
      end loop;
      Q := 1.0 / (Z * Z);
      Sum := 1.0 / 1188.0;
      Sum := Sum * Q - 1.0 / 1680.0;
      Sum := Sum * Q + 1.0 / 1260.0;
      Sum := Sum * Q - 1.0 / 360.0;
      Sum := Sum * Q + 1.0 / 12.0;
      return
        ((Z - 0.5) * Wide.Log (Z) - Z)
        + Long_Long_Float (C64)
        + Sum / Z
        - Shift;
   end Log_Gamma;
   function Ln_Gamma (X : Real) return Real is
      Pi_64 : constant Long_Float := 3.141592653589793;
      Pi    : constant Real := Real (Pi_64);
   begin
      return
        (if Is_Nan (X)
         then NaN
         elsif not Is_Finite (X)
           or else (X <= 0.0 and then X = Real'Truncation (X))
         then Infinity
         elsif X < 0.0
         then
           Ln (Pi)
           - Ln (abs Math.Sin (X, 2.0))
           - Real (Log_Gamma (1.0 - Long_Long_Float (X)))
         else Real (Log_Gamma (Long_Long_Float (X))));
   end Ln_Gamma;
end Ricemath_Orthopoly_Floats;
