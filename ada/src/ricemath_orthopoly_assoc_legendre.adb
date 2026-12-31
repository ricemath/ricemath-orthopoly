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

   type Sink_Access is
     not null access procedure (L : Natural; Q, D : Real);

   --  Runs the recurrence of order M from M to L_End; calls Sink.
   procedure Column
     (Sc           : Scheme;
      Sg           : Phase;
      M, L_End     : Natural;
      X, S         : Real;
      Dg           : Diagonal;
      Sink         : Sink_Access);
   procedure Column
     (Sc           : Scheme;
      Sg           : Phase;
      M, L_End     : Natural;
      X, S         : Real;
      Dg           : Diagonal;
      Sink         : Sink_Access)
   is
      Sgn            : constant Real :=
        (if Sg = Condon_Shortley and then M mod 2 = 1 then -1.0 else 1.0);
      E              : Integer := Dg.E;
      Q0, D0, Q1, D1 : Real;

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
