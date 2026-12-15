package body Ricemath_Orthopoly_Floats is
   --  Wider intermediates avoid cancellation in the gamma recurrence.
   package Wide_Math is new
     Ada.Numerics.Generic_Elementary_Functions (Long_Long_Float);
   function Positive_Log_Gamma (X : Long_Long_Float) return Long_Long_Float;
   function Sqrt (X : Real) return Real
   is (if X < 0.0 or else Is_Nan (X) then NaN else Math.Sqrt (X));
   function Ln (X : Real) return Real
   is (if X < 0.0 or else Is_Nan (X)
       then NaN
       elsif X = 0.0
       then -Infinity
       else Math.Log (X));
   function Exp (X : Real) return Real is
   begin
      return Math.Exp (X);
   exception
      when Constraint_Error =>
         return Infinity;
   end Exp;
   function Sin (X : Real) return Real
   is (if Is_Finite (X) then Math.Sin (X) else NaN);
   function Cos (X : Real) return Real
   is (if Is_Finite (X) then Math.Cos (X) else NaN);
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
      if (Real'Copy_Sign (1.0, X) < 0.0)
        and then Is_Finite (Y)
        and then abs (Y - 2.0 * Real'Truncation (Y / 2.0)) = 1.0
      then
         return -Result;
      end if;
      return Result;
   end Pow;
   function Hypot (X, Y : Real) return Real is
      A : constant Real := Maximum (abs X, abs Y);
      B : constant Real := Minimum (abs X, abs Y);
   begin
      if abs X = Infinity or else abs Y = Infinity then
         return Infinity;
      elsif Is_Nan (X) or else Is_Nan (Y) then
         return NaN;
      elsif A = 0.0 then
         return 0.0;
      end if;
      return A * Sqrt (1.0 + (B / A) * (B / A));
   end Hypot;
   function Positive_Log_Gamma (X : Long_Long_Float) return Long_Long_Float is
      Z               : Long_Long_Float := X;
      Correction      : Long_Long_Float := 0.0;
      Q, Series       : Long_Long_Float;
      Half_Log_Two_Pi : constant Long_Float := 0.9189385332046727;
   begin
      if X = 1.0 or else X = 2.0 then
         return 0.0;
      end if;
      --  Shift the gamma recurrence before the Stirling expansion.
      while Z < 16.0 loop
         Correction := Correction + Wide_Math.Log (Z);
         Z := Z + 1.0;
      end loop;
      Q := 1.0 / (Z * Z);
      Series :=
        1.0
        / 12.0
        + Q
          * (-1.0 / 360.0
             + Q * (1.0 / 1260.0 + Q * (-1.0 / 1680.0 + Q * (1.0 / 1188.0))));
      return
        ((Z - 0.5) * Wide_Math.Log (Z) - Z)
        + Long_Long_Float (Half_Log_Two_Pi)
        + Series / Z
        - Correction;
   end Positive_Log_Gamma;
   function Ln_Gamma (X : Real) return Real is
      Pi_64 : constant Long_Float := 3.141592653589793;
      Pi    : constant Real := Real (Pi_64);
   begin
      if Is_Nan (X) then
         return NaN;
      elsif not Is_Finite (X) then
         return Infinity;
      elsif X <= 0.0 then
         if X = Real'Truncation (X) then
            return Infinity;
         end if;
         return
           Ln (Pi)
           - Ln (abs Math.Sin (X, 2.0))
           - Real (Positive_Log_Gamma (1.0 - Long_Long_Float (X)));
      end if;
      return Real (Positive_Log_Gamma (Long_Long_Float (X)));
   end Ln_Gamma;
end Ricemath_Orthopoly_Floats;
