with Ricemath_Orthopoly_Checks;
with Ricemath_Orthopoly_Errors;
with Ricemath_Orthopoly_Floats;

package body Ricemath_Orthopoly_Assoc_Legendre is
   package Checks is new Ricemath_Orthopoly_Checks (Base);
   package F is new Ricemath_Orthopoly_Floats (Base.Real);
   subtype Real is Base.Real;
   use type Real;

   --  Method as in Rust src/assoc_legendre.rs: sectorial value, one step in
   --  the degree, then the recurrence in the degree on a copy that is scaled
   --  by powers of two (the exponent is kept next to the value).
   type Scheme is (Plain, Ortho, Schmidt);
   type Pair is record
      Q, D : Real;
   end record;
   type Diagonal is record
      V : Real;
      E : Integer;
   end record;

   Big   : constant Real := 2.0 ** 64;
   Small : constant Real := 1.0 / Big;
   Hi    : constant Real := 2.0 ** 40;
   Lo    : constant Real := 1.0 / Hi;

   function Unscale (V : Real; E : Integer) return Real;
   function Unscale (V : Real; E : Integer) return Real is
      K    : constant Real := (if E > 0 then Small else Big);
      R    : Real := V;
      Left : Natural := Natural'Min (abs E, 40);
   begin
      while Left > 0 loop
         R := R * K;
         Left := Left - 1;
      end loop;
      return R;
   end Unscale;

   procedure Renorm (D : in out Diagonal);
   procedure Renorm (D : in out Diagonal) is
   begin
      if D.V = 0.0 then
         return;
      end if;
      while abs D.V < Lo loop
         D.V := D.V * Big;
         D.E := D.E + 1;
      end loop;
      while abs D.V > Hi loop
         D.V := D.V * Small;
         D.E := D.E - 1;
      end loop;
   end Renorm;

   function Start (Sc : Scheme) return Diagonal;
   function Start (Sc : Scheme) return Diagonal is
   begin
      return
        (V =>
           (case Sc is
              when Ortho   => 1.0 / F.Sqrt (4.0 * Base.Pi),
              when Plain   => 1.0,
              when Schmidt => F.Sqrt (0.5)),
         E => 0);
   end Start;

   procedure Next (D : in out Diagonal; Sc : Scheme; M : Positive; S : Real);
   procedure Next (D : in out Diagonal; Sc : Scheme; M : Positive; S : Real) is
      R : constant Real :=
        (if Sc = Plain
         then Real (2 * M - 1)
         else F.Sqrt (Real (2 * M + 1) / Real (2 * M)));
   begin
      D.V := D.V * R;
      Renorm (D);
      if M >= 2 then
         if S < Lo and then D.V /= 0.0 then
            D.V := D.V * Big;
            D.E := D.E + 1;
         end if;
         D.V := D.V * S;
         Renorm (D);
      end if;
   end Next;

   --  The coefficients (A, B) of the step in the degree (Q, D reused).
   function Coef (Sc : Scheme; L : Positive; M : Natural) return Pair;
   function Coef (Sc : Scheme; L : Positive; M : Natural) return Pair is
      Lf : constant Real := Real (L);
      Mf : constant Real := Real (M);
      L2 : constant Real := Real (2 * L);
      Dn : constant Real := Lf - Mf;
   begin
      if Sc = Plain then
         return ((L2 - 1.0) / Dn, (Lf + Mf - 1.0) / Dn);
      end if;
      return
        (F.Sqrt ((L2 + 1.0) * (L2 - 1.0) / ((Lf + Mf) * Dn)),
         F.Sqrt
           ((L2 + 1.0) * (Lf + Mf - 1.0) * (Dn - 1.0)
            / ((L2 - 3.0) * (Lf + Mf) * Dn)));
   end Coef;

   --  Runs the recurrence of order M from M to L_End; calls Sink.
   procedure Column
     (Sc           : Scheme;
      Sg           : Phase;
      M, L_End     : Natural;
      X, S         : Real;
      Dg           : Diagonal;
      Sink         : not null access procedure (L : Natural; Q, D : Real));
   procedure Column
     (Sc           : Scheme;
      Sg           : Phase;
      M, L_End     : Natural;
      X, S         : Real;
      Dg           : Diagonal;
      Sink         : not null access procedure (L : Natural; Q, D : Real))
   is
      Sgn            : constant Real :=
        (if Sg = Condon_Shortley and then M mod 2 = 1 then -1.0 else 1.0);
      E              : Integer := Dg.E;
      Q0, D0, Q1, D1 : Real;

      procedure Emit (L : Natural; Q, D : Real);
      procedure Emit (L : Natural; Q, D : Real) is
         Fct : constant Real :=
           (if Sc = Schmidt
            then
              Sgn
              * F.Sqrt
                  ((if M = 0 then 2.0 else 4.0) / Real (2 * L + 1))
            else Sgn);
      begin
         Sink (L, Unscale (Q, E) * Fct, Unscale (D, E) * Fct);
      end Emit;
   begin
      if M = 0 then
         Q0 := Dg.V;
         D0 := 0.0;
      else
         Q0 := S * Dg.V;
         D0 := Real (M) * X * Dg.V;
      end if;
      Emit (M, Q0, D0);
      if L_End = M then
         return;
      end if;
      declare
         A : constant Real := Coef (Sc, M + 1, M).Q;
      begin
         Q1 := A * X * Q0;
         D1 := A * (X * D0 - S * Q0);
         Emit (M + 1, Q1, D1);
      end;
      for L in M + 2 .. L_End loop
         declare
            C      : constant Pair := Coef (Sc, L, M);
            Q2     : constant Real := C.Q * X * Q1 - C.D * Q0;
            D2     : constant Real := C.Q * (X * D1 - S * Q1) - C.D * D0;
         begin
            Q0 := Q1;
            D0 := D1;
            Q1 := Q2;
            D1 := D2;
         end;
         if abs Q1 > Hi or else abs D1 > Hi then
            Q0 := Q0 * Small;
            D0 := D0 * Small;
            Q1 := Q1 * Small;
            D1 := D1 * Small;
            E := E - 1;
         end if;
         Emit (L, Q1, D1);
      end loop;
   end Column;

   function Single
     (Sc : Scheme; Sg : Phase; L, M : Natural; X, S : Real) return Pair;
   function Single
     (Sc : Scheme; Sg : Phase; L, M : Natural; X, S : Real) return Pair
   is
      Dg  : Diagonal := Start (Sc);
      Out_Pair : Pair := (0.0, 0.0);

      procedure Pick (K : Natural; Q, D : Real);
      procedure Pick (K : Natural; Q, D : Real) is
      begin
         if K = L then
            Out_Pair := (Q, D);
         end if;
      end Pick;
   begin
      for K in 1 .. M loop
         Next (Dg, Sc, K, S);
      end loop;
      Column (Sc, Sg, M, L, X, S, Dg, Pick'Access);
      return Out_Pair;
   end Single;

   function Check_Lm (L, M : Natural) return Base.Error;
   function Check_Lm (L, M : Natural) return Base.Error is
      Item : constant Base.Error :=
        Checks.Check_Order ("l", Ricemath_Orthopoly_Errors.Count (L));
   begin
      if not Checks.Is_Ok (Item) then
         return Item;
      elsif M > L then
         return
           Checks.Invalid
             ("m", "the order m must not be larger than the degree l");
      end if;
      return Checks.No_Error;
   end Check_Lm;

   function Check_X (X : Real) return Base.Error;
   function Check_X (X : Real) return Base.Error is
      Item : constant Base.Error := Checks.Check_Finite ("x", X);
   begin
      if not Checks.Is_Ok (Item) then
         return Item;
      elsif abs X > 1.0 then
         return Checks.Invalid ("x", "must be in [-1, 1]");
      end if;
      return Checks.No_Error;
   end Check_X;

   function Check_Theta (Theta : Real) return Base.Error;
   function Check_Theta (Theta : Real) return Base.Error is
      Item : constant Base.Error := Checks.Check_Finite ("theta", Theta);
   begin
      if not Checks.Is_Ok (Item) then
         return Item;
      elsif Theta < 0.0 or else Theta > Base.Pi then
         return Checks.Invalid ("theta", "must be in [0, pi]");
      end if;
      return Checks.No_Error;
   end Check_Theta;

   --  (cos (theta), sin (theta)), exact at the poles.
   procedure Cos_Sin (Theta : Real; C, S : out Real);
   procedure Cos_Sin (Theta : Real; C, S : out Real) is
   begin
      if Theta = 0.0 then
         C := 1.0;
         S := 0.0;
      elsif Theta = Base.Pi then
         C := -1.0;
         S := 0.0;
      else
         C := F.Cos (Theta);
         S := F.Sin (Theta);
      end if;
   end Cos_Sin;

   function Value
     (Sc : Scheme; Sg : Phase; L, M : Natural; X : Real)
      return Base.Value_Result;
   function With_Dtheta
     (Sc : Scheme; Sg : Phase; L, M : Natural; Theta : Real)
      return Base.Derivative_Result;
   procedure Fill_All
     (Sc     : Scheme;
      Sg     : Phase;
      Lmax   : Natural;
      X      : Real;
      Values : in out Base.Real_Array;
      Result : out Base.Error);
   procedure Parts
     (L       : Natural;
      M       : Integer;
      Theta   : Real;
      Phi     : Real;
      Sign    : Phase;
      P, C, S : out Real;
      Result  : out Base.Error);

   function Sine_Of (X : Real) return Real;
   function Sine_Of (X : Real) return Real
   is (F.Sqrt ((1.0 - X) * (1.0 + X)));

   function Value
     (Sc : Scheme; Sg : Phase; L, M : Natural; X : Real)
      return Base.Value_Result
   is
      Err : Base.Error := Check_Lm (L, M);
   begin
      if Checks.Is_Ok (Err) then
         Err := Check_X (X);
      end if;
      if not Checks.Is_Ok (Err) then
         return (Success => False, Failure => Err);
      end if;
      return
        (Success => True,
         Value   => Single (Sc, Sg, L, M, X, Sine_Of (X)).Q);
   end Value;

   function With_Dtheta
     (Sc : Scheme; Sg : Phase; L, M : Natural; Theta : Real)
      return Base.Derivative_Result
   is
      Err  : Base.Error := Check_Lm (L, M);
      X, S : Real;
      Item : Pair;
   begin
      if Checks.Is_Ok (Err) then
         Err := Check_Theta (Theta);
      end if;
      if not Checks.Is_Ok (Err) then
         return (Success => False, Failure => Err);
      end if;
      Cos_Sin (Theta, X, S);
      Item := Single (Sc, Sg, L, M, X, S);
      return (Success => True, Value => Item.Q, Derivative => Item.D);
   end With_Dtheta;

   procedure Fill_All
     (Sc     : Scheme;
      Sg     : Phase;
      Lmax   : Natural;
      X      : Real;
      Values : in out Base.Real_Array;
      Result : out Base.Error)
   is
      Want : constant Long_Long_Integer :=
        Long_Long_Integer (Lmax + 1) * Long_Long_Integer (Lmax + 2) / 2;
      Dg   : Diagonal := Start (Sc);
      S    : Real;
      Ord  : Natural := 0;

      procedure Store (L : Natural; Q, D : Real);
      procedure Store (L : Natural; Q, D : Real) is
         pragma Unreferenced (D);
         At_Index : constant Long_Long_Integer :=
           Long_Long_Integer (Values'First)
           + Long_Long_Integer (L) * Long_Long_Integer (L + 1) / 2
           + Long_Long_Integer (Ord);
      begin
         Values (Natural (At_Index)) := Q;
      end Store;
   begin
      Result :=
        Checks.Check_Order
          ("lmax", Ricemath_Orthopoly_Errors.Count (Lmax));
      if Checks.Is_Ok (Result) then
         Result := Check_X (X);
      end if;
      if Checks.Is_Ok (Result) then
         Result :=
           Checks.Check_Len
             ("out",
              Values'Length,
              Natural (Long_Long_Integer'Min
                         (Want, Long_Long_Integer (Natural'Last))));
      end if;
      if not Checks.Is_Ok (Result) then
         return;
      end if;
      S := Sine_Of (X);
      for M in 0 .. Lmax loop
         Ord := M;
         if M > 0 then
            Next (Dg, Sc, M, S);
         end if;
         Column (Sc, Sg, M, Lmax, X, S, Dg, Store'Access);
      end loop;
   end Fill_All;

   function Assoc_Legendre_P
     (L, M : Natural; X : Real; Sign : Phase) return Base.Value_Result
   is (Value (Plain, Sign, L, M, X));

   function Assoc_Legendre_P_Orthonormal
     (L, M : Natural; X : Real; Sign : Phase) return Base.Value_Result
   is (Value (Ortho, Sign, L, M, X));

   function Assoc_Legendre_P_Schmidt
     (L, M : Natural; X : Real; Sign : Phase) return Base.Value_Result
   is (Value (Schmidt, Sign, L, M, X));

   function Assoc_Legendre_P_With_Dtheta
     (L, M : Natural; Theta : Real; Sign : Phase)
      return Base.Derivative_Result
   is (With_Dtheta (Plain, Sign, L, M, Theta));

   function Assoc_Legendre_P_Orthonormal_With_Dtheta
     (L, M : Natural; Theta : Real; Sign : Phase)
      return Base.Derivative_Result
   is (With_Dtheta (Ortho, Sign, L, M, Theta));

   function Assoc_Legendre_P_Schmidt_With_Dtheta
     (L, M : Natural; Theta : Real; Sign : Phase)
      return Base.Derivative_Result
   is (With_Dtheta (Schmidt, Sign, L, M, Theta));

   procedure Assoc_Legendre_P_All
     (Lmax   : Natural;
      X      : Real;
      Sign   : Phase;
      Values : in out Base.Real_Array;
      Result : out Base.Error) is
   begin
      Fill_All (Plain, Sign, Lmax, X, Values, Result);
   end Assoc_Legendre_P_All;

   procedure Assoc_Legendre_P_Orthonormal_All
     (Lmax   : Natural;
      X      : Real;
      Sign   : Phase;
      Values : in out Base.Real_Array;
      Result : out Base.Error) is
   begin
      Fill_All (Ortho, Sign, Lmax, X, Values, Result);
   end Assoc_Legendre_P_Orthonormal_All;

   procedure Assoc_Legendre_P_Schmidt_All
     (Lmax   : Natural;
      X      : Real;
      Sign   : Phase;
      Values : in out Base.Real_Array;
      Result : out Base.Error) is
   begin
      Fill_All (Schmidt, Sign, Lmax, X, Values, Result);
   end Assoc_Legendre_P_Schmidt_All;

   --  P, cos (|m| phi), sin (|m| phi) of a harmonic.
   procedure Parts
     (L      : Natural;
      M      : Integer;
      Theta  : Real;
      Phi    : Real;
      Sign   : Phase;
      P, C, S : out Real;
      Result : out Base.Error)
   is
      Ma   : constant Natural := abs M;
      X, Sn : Real;
   begin
      P := 0.0;
      C := 0.0;
      S := 0.0;
      Result := Check_Lm (L, Ma);
      if Checks.Is_Ok (Result) then
         Result := Check_Theta (Theta);
      end if;
      if Checks.Is_Ok (Result) then
         Result := Checks.Check_Finite ("phi", Phi);
      end if;
      if Checks.Is_Ok (Result) then
         Cos_Sin (Theta, X, Sn);
         P := Single (Ortho, Sign, L, Ma, X, Sn).Q;
         C := F.Cos (Real (Ma) * Phi);
         S := F.Sin (Real (Ma) * Phi);
      end if;
   end Parts;

   procedure Complex_Spherical_Harmonic
     (L      : Natural;
      M      : Integer;
      Theta  : Real;
      Phi    : Real;
      Sign   : Phase;
      Re, Im : out Real;
      Result : out Base.Error)
   is
      P, C, S : Real;
   begin
      Re := 0.0;
      Im := 0.0;
      Parts (L, M, Theta, Phi, Sign, P, C, S, Result);
      if Checks.Is_Ok (Result) then
         if M < 0 and then Sign = Condon_Shortley and then M mod 2 /= 0 then
            P := -P;
         end if;
         if M < 0 then
            S := -S;
         end if;
         Re := P * C;
         Im := P * S;
      end if;
   end Complex_Spherical_Harmonic;

   function Real_Spherical_Harmonic
     (L     : Natural;
      M     : Integer;
      Theta : Real;
      Phi   : Real;
      Sign  : Phase) return Base.Value_Result
   is
      P, C, S : Real;
      Err     : Base.Error;
   begin
      Parts (L, M, Theta, Phi, Sign, P, C, S, Err);
      if not Checks.Is_Ok (Err) then
         return (Success => False, Failure => Err);
      end if;
      return
        (Success => True,
         Value   =>
           (if M = 0
            then P
            elsif M > 0
            then F.Sqrt (2.0) * P * C
            else F.Sqrt (2.0) * P * S));
   end Real_Spherical_Harmonic;
end Ricemath_Orthopoly_Assoc_Legendre;
