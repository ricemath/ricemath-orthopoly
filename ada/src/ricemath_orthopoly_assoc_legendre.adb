with Ricemath_Orthopoly_Checks;
with Ricemath_Orthopoly_Errors;
with Ricemath_Orthopoly_Floats;

package body Ricemath_Orthopoly_Assoc_Legendre is
   package Checks is new Ricemath_Orthopoly_Checks (Base);
   package F is new Ricemath_Orthopoly_Floats (Base.Real);
   subtype Real is Base.Real;
   use type Real;

   Big   : constant Real := 2.0**64;
   Small : constant Real := 2.0**(-64);
   Hi    : constant Real := 2.0**40;
   Lo    : constant Real := 2.0**(-40);

   --  Scaled diagonal value V * 2^(64 * (-E)) of the sectorial column.
   type Diagonal is record
      V : Real;
      E : Integer := 0;
   end record;

   function Unscale (V : Real; E : Integer) return Real;
   function Unscale (V : Real; E : Integer) return Real is
      K      : constant Real := (if E > 0 then Small else Big);
      Result : Real := V;
   begin
      for I in 1 .. Integer'Min (abs E, 40) loop
         Result := Result * K;
      end loop;
      return Result;
   end Unscale;

   function Start (Kind : Scheme) return Diagonal;
   function Start (Kind : Scheme) return Diagonal is
   begin
      case Kind is
         when Plain       =>
            return (1.0, 0);

         when Orthonormal =>
            return (1.0 / F.Sqrt (4.0 * Base.Pi), 0);

         when Schmidt     =>
            return (F.Sqrt (0.5), 0);
      end case;
   end Start;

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

   procedure Next (D : in out Diagonal; Kind : Scheme; M : Positive; S : Real);
   procedure Next (D : in out Diagonal; Kind : Scheme; M : Positive; S : Real)
   is
      R : constant Real :=
        (if Kind = Plain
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

   procedure Coef (Kind : Scheme; L, M : Positive; A, B : out Real);
   procedure Coef (Kind : Scheme; L, M : Positive; A, B : out Real) is
      Lf : constant Real := Real (L);
      Mf : constant Real := Real (M);
      L2 : constant Real := Real (2 * L);
   begin
      if Kind = Plain then
         A := (L2 - 1.0) / (Lf - Mf);
         B := (Lf + Mf - 1.0) / (Lf - Mf);
      else
         A := F.Sqrt ((L2 + 1.0) * (L2 - 1.0) / ((Lf + Mf) * (Lf - Mf)));
         B :=
           F.Sqrt
             ((L2 + 1.0)
              * (Lf + Mf - 1.0)
              * (Lf - Mf - 1.0)
              / ((L2 - 3.0) * (Lf + Mf) * (Lf - Mf)));
      end if;
   end Coef;

   --  Runs the column of order M up to degree L_End. With Only_L >= 0 the
   --  value and derivative of that degree go to Q, Dq; otherwise each value
   --  goes to Table (Table'First + l (l + 1) / 2 + M).
   procedure Column
     (Kind     : Scheme;
      Order    : Phase;
      M, L_End : Natural;
      X, S     : Real;
      Diag     : Diagonal;
      Only_L   : Integer;
      Q, Dq    : in out Real;
      Table    : in out Base.Real_Array);
   procedure Column
     (Kind     : Scheme;
      Order    : Phase;
      M, L_End : Natural;
      X, S     : Real;
      Diag     : Diagonal;
      Only_L   : Integer;
      Q, Dq    : in out Real;
      Table    : in out Base.Real_Array)
   is
      Sign                 : constant Real :=
        (if Order = Condon_Shortley and then M mod 2 = 1 then -1.0 else 1.0);
      E                    : Integer := Diag.E;
      Q0                   : Real := Diag.V;
      D0                   : Real := 0.0;
      Q1, D1, Q2, D2, A, B : Real;

      procedure Emit (L : Natural; Qv, Dv : Real);
      procedure Emit (L : Natural; Qv, Dv : Real) is
         Fac : Real := Sign;
      begin
         if Kind = Schmidt then
            Fac :=
              Sign * F.Sqrt ((if M = 0 then 2.0 else 4.0) / Real (2 * L + 1));
         end if;
         if Only_L < 0 then
            Table (Table'First + L * (L + 1) / 2 + M) := Unscale (Qv, E) * Fac;
         elsif L = Only_L then
            Q := Unscale (Qv, E) * Fac;
            Dq := Unscale (Dv, E) * Fac;
         end if;
      end Emit;
   begin
      if M /= 0 then
         D0 := Real (M) * X * Diag.V;
         Q0 := S * Diag.V;
      end if;
      Emit (M, Q0, D0);
      if L_End = M then
         return;
      end if;
      Coef (Kind, M + 1, M, A, B);
      Q1 := A * X * Q0;
      D1 := A * (X * D0 - S * Q0);
      Emit (M + 1, Q1, D1);
      for L in M + 2 .. L_End loop
         Coef (Kind, L, M, A, B);
         Q2 := A * X * Q1 - B * Q0;
         D2 := A * (X * D1 - S * Q1) - B * D0;
         Q0 := Q1;
         D0 := D1;
         Q1 := Q2;
         D1 := D2;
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

   procedure Single
     (Kind  : Scheme;
      Order : Phase;
      L, M  : Natural;
      X, S  : Real;
      Q, Dq : out Real);
   procedure Single
     (Kind  : Scheme;
      Order : Phase;
      L, M  : Natural;
      X, S  : Real;
      Q, Dq : out Real)
   is
      Diag  : Diagonal := Start (Kind);
      Empty : Base.Real_Array (1 .. 0);
   begin
      Q := 0.0;
      Dq := 0.0;
      for K in 1 .. M loop
         Next (Diag, Kind, K, S);
      end loop;
      Column (Kind, Order, M, L, X, S, Diag, L, Q, Dq, Empty);
   end Single;

   function Check_LM (L, M : Natural) return Base.Error;
   function Check_LM (L, M : Natural) return Base.Error is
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
   end Check_LM;

   procedure Check_X (X : Real; S : out Real; Result : out Base.Error);
   procedure Check_X (X : Real; S : out Real; Result : out Base.Error) is
   begin
      S := 0.0;
      Result := Checks.Check_Finite ("x", X);
      if Checks.Is_Ok (Result) then
         if abs X > 1.0 then
            Result := Checks.Invalid ("x", "must be in [-1, 1]");
         else
            S := F.Sqrt ((1.0 - X) * (1.0 + X));
         end if;
      end if;
   end Check_X;

   procedure Check_Theta
     (Theta : Real; X, S : out Real; Result : out Base.Error);
   procedure Check_Theta
     (Theta : Real; X, S : out Real; Result : out Base.Error) is
   begin
      X := 0.0;
      S := 0.0;
      Result := Checks.Check_Finite ("theta", Theta);
      if not Checks.Is_Ok (Result) then
         return;
      end if;
      if Theta < 0.0 or else Theta > Base.Pi then
         Result := Checks.Invalid ("theta", "must be in [0, pi]");
      elsif Theta = 0.0 then
         X := 1.0;
      elsif Theta = Base.Pi then
         X := -1.0;
      else
         X := F.Cos (Theta);
         S := F.Sin (Theta);
      end if;
   end Check_Theta;

   function Assoc_Legendre_P
     (Kind : Scheme; L, M : Natural; X : Base.Real; Order : Phase)
      return Base.Value_Result
   is
      Failed  : Base.Error := Check_LM (L, M);
      S, Q, D : Real;
   begin
      if not Checks.Is_Ok (Failed) then
         return (Success => False, Failure => Failed);
      end if;
      Check_X (X, S, Failed);
      if not Checks.Is_Ok (Failed) then
         return (Success => False, Failure => Failed);
      end if;
      Single (Kind, Order, L, M, X, S, Q, D);
      return (Success => True, Value => Q);
   end Assoc_Legendre_P;

   function Assoc_Legendre_P_With_Dtheta
     (Kind : Scheme; L, M : Natural; Theta : Base.Real; Order : Phase)
      return Base.Derivative_Result
   is
      Failed     : Base.Error := Check_LM (L, M);
      X, S, Q, D : Real;
   begin
      if not Checks.Is_Ok (Failed) then
         return (Success => False, Failure => Failed);
      end if;
      Check_Theta (Theta, X, S, Failed);
      if not Checks.Is_Ok (Failed) then
         return (Success => False, Failure => Failed);
      end if;
      Single (Kind, Order, L, M, X, S, Q, D);
      return (Success => True, Value => Q, Derivative => D);
   end Assoc_Legendre_P_With_Dtheta;

   procedure Assoc_Legendre_P_All
     (Kind   : Scheme;
      Lmax   : Natural;
      X      : Base.Real;
      Order  : Phase;
      Values : in out Base.Real_Array;
      Result : out Base.Error)
   is
      S, Q, D : Real := 0.0;
      Diag    : Diagonal := Start (Kind);
   begin
      Result :=
        Checks.Check_Order ("lmax", Ricemath_Orthopoly_Errors.Count (Lmax));
      if not Checks.Is_Ok (Result) then
         return;
      end if;
      Check_X (X, S, Result);
      if not Checks.Is_Ok (Result) then
         return;
      end if;
      Result :=
        Checks.Check_Len ("out", Values'Length, (Lmax + 1) * (Lmax + 2) / 2);
      if not Checks.Is_Ok (Result) then
         return;
      end if;
      for M in 0 .. Lmax loop
         if M > 0 then
            Next (Diag, Kind, M, S);
         end if;
         Column (Kind, Order, M, Lmax, X, S, Diag, -1, Q, D, Values);
      end loop;
   end Assoc_Legendre_P_All;

   procedure Parts
     (L       : Natural;
      M       : Integer;
      Theta   : Real;
      Phi     : Real;
      Order   : Phase;
      P, C, S : out Real;
      Result  : out Base.Error);
   procedure Parts
     (L       : Natural;
      M       : Integer;
      Theta   : Real;
      Phi     : Real;
      Order   : Phase;
      P, C, S : out Real;
      Result  : out Base.Error)
   is
      Ma            : constant Natural := abs M;
      X, Sn, D, Arg : Real;
   begin
      P := 0.0;
      C := 0.0;
      S := 0.0;
      Result := Check_LM (L, Ma);
      if not Checks.Is_Ok (Result) then
         return;
      end if;
      Check_Theta (Theta, X, Sn, Result);
      if not Checks.Is_Ok (Result) then
         return;
      end if;
      Result := Checks.Check_Finite ("phi", Phi);
      if not Checks.Is_Ok (Result) then
         return;
      end if;
      Single (Orthonormal, Order, L, Ma, X, Sn, P, D);
      Arg := Real (Ma) * Phi;
      C := F.Cos (Arg);
      S := F.Sin (Arg);
   end Parts;

   function Complex_Spherical_Harmonic
     (L     : Natural;
      M     : Integer;
      Theta : Base.Real;
      Phi   : Base.Real;
      Order : Phase) return Complex_Result
   is
      P, C, S : Real;
      Failed  : Base.Error;
   begin
      Parts (L, M, Theta, Phi, Order, P, C, S, Failed);
      if not Checks.Is_Ok (Failed) then
         return (Success => False, Failure => Failed);
      end if;
      if M < 0 then
         if Order = Condon_Shortley and then M mod 2 /= 0 then
            P := -P;
         end if;
         S := -S;
      end if;
      return (Success => True, Re => P * C, Im => P * S);
   end Complex_Spherical_Harmonic;

   function Real_Spherical_Harmonic
     (L     : Natural;
      M     : Integer;
      Theta : Base.Real;
      Phi   : Base.Real;
      Order : Phase) return Base.Value_Result
   is
      P, C, S : Real;
      Failed  : Base.Error;
   begin
      Parts (L, M, Theta, Phi, Order, P, C, S, Failed);
      if not Checks.Is_Ok (Failed) then
         return (Success => False, Failure => Failed);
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
