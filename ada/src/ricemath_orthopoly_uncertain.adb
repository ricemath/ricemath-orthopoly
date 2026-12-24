with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Orthopoly_Chebyshev;
with Ricemath_Orthopoly_Gegenbauer;
with Ricemath_Orthopoly_Hermite;
with Ricemath_Orthopoly_Jacobi;
with Ricemath_Orthopoly_Laguerre;
with Ricemath_Orthopoly_Legendre;
with Ricemath_Orthopoly_Recurrence;

package body Ricemath_Orthopoly_Uncertain is
   package Cheb is new Ricemath_Orthopoly_Chebyshev (Base);
   package Gegen is new Ricemath_Orthopoly_Gegenbauer (Base);
   package Herm is new Ricemath_Orthopoly_Hermite (Base);
   package Jac is new Ricemath_Orthopoly_Jacobi (Base);
   package Lag is new Ricemath_Orthopoly_Laguerre (Base);
   package Leg is new Ricemath_Orthopoly_Legendre (Base);
   package Recu is new Ricemath_Orthopoly_Recurrence (Base);

   subtype LF is Long_Float;
   use type Real;

   Overflow_Reason : constant String :=
     "the recurrence overflowed, so the derivative is not finite";

   --  A second-order jet in at most three variables.
   type Vector is array (1 .. 3) of LF;
   type Matrix is array (1 .. 3, 1 .. 3) of LF;
   type Jet is record
      V : LF := 0.0;
      G : Vector := [others => 0.0];
      H : Matrix := [others => [others => 0.0]];
   end record;

   function K (Item : LF) return Jet
   is ((V => Item, others => <>));

   function Var (Index : Positive; Item : LF) return Jet;
   function Var (Index : Positive; Item : LF) return Jet is
      Out_Jet : Jet := K (Item);
   begin
      Out_Jet.G (Index) := 1.0;
      return Out_Jet;
   end Var;

   function "+" (A, B : Jet) return Jet;
   function "+" (A, B : Jet) return Jet is
      R : Jet;
   begin
      R.V := A.V + B.V;
      for I in 1 .. 3 loop
         R.G (I) := A.G (I) + B.G (I);
         for J in 1 .. 3 loop
            R.H (I, J) := A.H (I, J) + B.H (I, J);
         end loop;
      end loop;
      return R;
   end "+";

   function "-" (A, B : Jet) return Jet;
   function "-" (A, B : Jet) return Jet is
      R : Jet;
   begin
      R.V := A.V - B.V;
      for I in 1 .. 3 loop
         R.G (I) := A.G (I) - B.G (I);
         for J in 1 .. 3 loop
            R.H (I, J) := A.H (I, J) - B.H (I, J);
         end loop;
      end loop;
      return R;
   end "-";

   function "*" (A, B : Jet) return Jet;
   function "*" (A, B : Jet) return Jet is
      R : Jet;
   begin
      R.V := A.V * B.V;
      for I in 1 .. 3 loop
         R.G (I) := A.G (I) * B.V + A.V * B.G (I);
         for J in 1 .. 3 loop
            R.H (I, J) :=
              A.H (I, J)
              * B.V
              + A.G (I) * B.G (J)
              + A.G (J) * B.G (I)
              + A.V * B.H (I, J);
         end loop;
      end loop;
      return R;
   end "*";

   function "/" (A, B : Jet) return Jet;
   function "/" (A, B : Jet) return Jet is
      Inv : Jet;
      R1  : constant LF := 1.0 / B.V;
   begin
      Inv.V := R1;
      for I in 1 .. 3 loop
         Inv.G (I) := -B.G (I) * R1 * R1;
         for J in 1 .. 3 loop
            Inv.H (I, J) :=
              -B.H (I, J) * R1 * R1 + 2.0 * B.G (I) * B.G (J) * R1**3;
         end loop;
      end loop;
      return A * Inv;
   end "/";

   type Family_Id is
     (Is_Legendre,
      Is_Chebyshev_T,
      Is_Chebyshev_U,
      Is_Hermite_H,
      Is_Hermite_He,
      Is_Laguerre,
      Is_Gen_Laguerre,
      Is_Gegenbauer,
      Is_Jacobi);

   type Measured_Array is array (1 .. 3) of Measured;
   type Name_Array is array (1 .. 3) of Input_Name;
   type Coefficients is record
      A, B, C : Jet;
   end record;

   --  A, B, C of the recurrence p(k+1) = (A x + B) p(k) - C p(k-1): the
   --  formulas of the plain families, on jets. Variables 1 and 2 are the
   --  parameters (alpha, beta or lambda); x is the last variable.
   function Coef
     (F : Family_Id; Step : Natural; P : Measured_Array) return Coefficients;
   function Coef
     (F : Family_Id; Step : Natural; P : Measured_Array) return Coefficients
   is
      Kf   : constant LF := LF (Step);
      K1   : constant LF := LF (Step + 1);
      Zero : constant Jet := K (0.0);
      One  : constant Jet := K (1.0);
      Two  : constant Jet := K (2.0);
      Pa   : constant Jet := Var (1, LF (P (1).Value));
      Pb   : constant Jet := Var (2, LF (P (2).Value));
   begin
      case F is
         when Is_Legendre     =>
            return (K ((2.0 * Kf + 1.0) / K1), Zero, K (Kf / K1));

         when Is_Chebyshev_T  =>
            return ((if Step = 0 then One else Two), Zero, One);

         when Is_Chebyshev_U  =>
            return (Two, Zero, One);

         when Is_Hermite_H    =>
            return (Two, Zero, K (2.0 * Kf));

         when Is_Hermite_He   =>
            return (One, Zero, K (Kf));

         when Is_Laguerre     =>
            return (K (-1.0 / K1), K ((2.0 * Kf + 1.0) / K1), K (Kf / K1));

         when Is_Gen_Laguerre =>
            return
              (K (-1.0 / K1),
               (K (2.0 * Kf + 1.0) + Pa) / K (K1),
               (K (Kf) + Pa) / K (K1));

         when Is_Gegenbauer   =>
            return
              (Two * (K (Kf) + Pa) / K (K1),
               Zero,
               (K (Kf) + Two * Pa - One) / K (K1));

         when Is_Jacobi       =>
            declare
               Sum : constant Jet := Pa + Pb;
            begin
               if Step = 0 then
                  return ((Sum + Two) / Two, (Pa - Pb) / Two, Zero);
               end if;
               declare
                  S   : constant Jet := K (2.0 * Kf) + Sum;
                  Den : constant Jet := K (2.0 * K1) * (K (Kf) + Sum + One);
               begin
                  return
                    ((S + One) * (S + Two) / Den,
                     (S + One) * (Pa * Pa - Pb * Pb) / (Den * S),
                     Two
                     * (K (Kf) + Pa)
                     * (K (Kf) + Pb)
                     * (S + Two)
                     / (Den * S));
               end;
            end;
      end case;
   end Coef;

   --  p(n)(x) as a jet in the Nv inputs; x is the last variable.
   function Poly
     (F : Family_Id; N : Natural; P : Measured_Array; Nv : Positive)
      return Jet;
   function Poly
     (F : Family_Id; N : Natural; P : Measured_Array; Nv : Positive) return Jet
   is
      X    : constant Jet := Var (Nv, LF (P (Nv).Value));
      Prev : Jet := K (0.0);
      Cur  : Jet := K (1.0);
   begin
      for Step in 0 .. N - 1 loop
         declare
            C    : constant Coefficients := Coef (F, Step, P);
            Next : constant Jet := (C.A * X + C.B) * Cur - C.C * Prev;
         begin
            Prev := Cur;
            Cur := Next;
         end;
      end loop;
      return Cur;
   end Poly;

   function Is_Finite (Item : LF) return Boolean
   is (abs Item <= LF'Last);

   function Make (Value, Std_Dev : Real) return Measured is
   begin
      if not (Std_Dev >= 0.0 and then Std_Dev <= Real'Last) then
         raise Bad_Std_Dev with "Std_Dev must be finite and not negative";
      end if;
      return (Value => Value, Std_Dev => Std_Dev);
   end Make;

   function Name_Text (Item : Input_Name) return String
   is (case Item is
         when No_Input => "",
         when Lambda   => "lambda",
         when Alpha    => "alpha",
         when Beta     => "beta",
         when X        => "x");

   function Image (Item : Note) return String
   is (case Item.Kind is
         when No_Note    => "",
         when Near_Limit => "near_limit: " & Name_Text (Item.Input));

   function Available (Item : Result) return Boolean
   is (Item.Ok);

   procedure Require (Item : Result);
   procedure Require (Item : Result) is
   begin
      if not Item.Ok then
         raise Unavailable_Output with Overflow_Reason;
      end if;
   end Require;

   function Value (Item : Result) return Real is
   begin
      Require (Item);
      return Item.Val;
   end Value;

   function Std_Dev (Item : Result) return Real is
   begin
      Require (Item);
      return Item.Dev;
   end Std_Dev;

   function Gradient_Of (Item : Result) return Gradient is
   begin
      Require (Item);
      return Item.Grad (1 .. Item.Count);
   end Gradient_Of;

   function Note_Of (Item : Result) return Note is
   begin
      Require (Item);
      return Item.Warn;
   end Note_Of;

   function Reason (Item : Result) return String
   is (if Item.Ok then "" else Overflow_Reason);

   function Image (Item : Result) return String is
   begin
      if not Item.Ok then
         return "unavailable: " & Overflow_Reason;
      end if;
      return
        Real'Image (Item.Val)
        & " +/-"
        & Real'Image (Item.Dev)
        & (if Item.Warn.Kind = No_Note
           then ""
           else " (note: " & Image (Item.Warn) & ")");
   end Image;

   --  Checks the Std_Dev of each input, then the correlation.
   procedure Check_Inputs
     (Nv    : Positive;
      P     : Measured_Array;
      Names : Name_Array;
      Corr  : Correlation);
   procedure Check_Inputs
     (Nv    : Positive;
      P     : Measured_Array;
      Names : Name_Array;
      Corr  : Correlation)
   is
      Tol : constant LF := 1.0E-10;
      A   : array (1 .. 3, 1 .. 3) of LF;
   begin
      for I in 1 .. Nv loop
         if not (P (I).Std_Dev >= 0.0 and then P (I).Std_Dev <= Real'Last) then
            raise Bad_Std_Dev
              with "Std_Dev of " & Name_Text (Names (I)) & " is not valid";
         end if;
      end loop;
      for I in 1 .. Nv loop
         if not (abs (LF (Corr (I, I)) - 1.0) <= Tol) then
            raise Bad_Correlation with "has a diagonal other than 1";
         end if;
         for J in 1 .. I - 1 loop
            if not (abs (LF (Corr (I, J)) - LF (Corr (J, I))) <= Tol) then
               raise Bad_Correlation with "is not symmetric";
            end if;
         end loop;
      end loop;
      for I in 1 .. Nv loop
         for J in 1 .. Nv loop
            A (I, J) := LF (Corr (I, J));
         end loop;
      end loop;
      --  Positive semidefinite: elimination, pivots not below -Tol.
      for I in 1 .. Nv loop
         if not (A (I, I) >= -Tol) then
            raise Bad_Correlation with "is not positive semidefinite";
         end if;
         if A (I, I) > Tol then
            for J in I + 1 .. Nv loop
               declare
                  Ratio : constant LF := A (J, I) / A (I, I);
               begin
                  for L in I .. Nv loop
                     A (J, L) := A (J, L) - Ratio * A (I, L);
                  end loop;
               end;
            end loop;
         end if;
      end loop;
   end Check_Inputs;

   --  Near_Limit when nominal +/- 2 Std_Dev reaches the edge of the domain
   --  (alpha, beta > -1; lambda > -1/2) or the lambda = 0 hole (a corner:
   --  the step across it is 0, so the deviation and gradient do not change).
   function Note_For
     (Nv : Positive; P : Measured_Array; Names : Name_Array) return Note;
   function Note_For
     (Nv : Positive; P : Measured_Array; Names : Name_Array) return Note is
   begin
      for I in 1 .. Nv loop
         declare
            U : constant LF := LF (P (I).Std_Dev);
            V : constant LF := LF (P (I).Value);
            W : constant LF := 2.0 * U;
         begin
            if U > 0.0 then
               case Names (I) is
                  when Alpha | Beta =>
                     if V - W <= -1.0 then
                        return (Near_Limit, Names (I));
                     end if;

                  when Lambda       =>
                     if V - W <= -0.5 or else abs V <= W then
                        return (Near_Limit, Lambda);
                     end if;

                  when others       =>
                     null;
               end case;
            end if;
         end;
      end loop;
      return (others => <>);
   end Note_For;

   function Finish
     (Plain : Real;
      G     : Vector;
      Nv    : Positive;
      P     : Measured_Array;
      Names : Name_Array;
      Corr  : Correlation) return Result;
   function Finish
     (Plain : Real;
      G     : Vector;
      Nv    : Positive;
      P     : Measured_Array;
      Names : Name_Array;
      Corr  : Correlation) return Result
   is
      Var_Sum : LF := 0.0;
      Out_R   : Result;
   begin
      if not Is_Finite (LF (Plain)) or else Plain /= Plain then
         return (others => <>);
      end if;
      for I in 1 .. Nv loop
         if not Is_Finite (G (I)) or else abs G (I) > LF (Real'Last) then
            return (others => <>);
         end if;
      end loop;
      for I in 1 .. Nv loop
         for J in 1 .. Nv loop
            Var_Sum :=
              Var_Sum
              + G (I)
                * G (J)
                * LF (P (I).Std_Dev)
                * LF (P (J).Std_Dev)
                * LF (Corr (I, J));
         end loop;
      end loop;
      declare
         Dev : constant LF :=
           (if Var_Sum > 0.0
            then Ada.Numerics.Long_Elementary_Functions.Sqrt (Var_Sum)
            else 0.0);
      begin
         if not Is_Finite (Dev) or else Dev > LF (Real'Last) then
            return (others => <>);
         end if;
         Out_R.Ok := True;
         Out_R.Val := Plain;
         Out_R.Dev := Real (Dev);
         Out_R.Count := Nv;
         for I in 1 .. Nv loop
            Out_R.Grad (I) := Real (G (I));
         end loop;
         Out_R.Warn := Note_For (Nv, P, Names);
         return Out_R;
      end;
   end Finish;

   function Propagate
     (F      : Family_Id;
      N      : Natural;
      Nv     : Positive;
      P      : Measured_Array;
      Names  : Name_Array;
      Corr   : Correlation;
      Plain  : Real;
      Slope  : Real;
      Paired : Boolean) return Pair_Result;
   function Propagate
     (F      : Family_Id;
      N      : Natural;
      Nv     : Positive;
      P      : Measured_Array;
      Names  : Name_Array;
      Corr   : Correlation;
      Plain  : Real;
      Slope  : Real;
      Paired : Boolean) return Pair_Result
   is
      Out_P : Pair_Result;
      Row   : Vector;
   begin
      Check_Inputs (Nv, P, Names, Corr);
      declare
         J : constant Jet := Poly (F, N, P, Nv);
      begin
         Out_P.Value := Finish (Plain, J.G, Nv, P, Names, Corr);
         if Paired then
            for I in 1 .. 3 loop
               Row (I) := J.H (Nv, I);
            end loop;
            Out_P.Derivative := Finish (Slope, Row, Nv, P, Names, Corr);
         end if;
      end;
      if not Out_P.Value.Ok and then not (Paired and then Out_P.Derivative.Ok)
      then
         raise All_Unavailable with Overflow_Reason;
      end if;
      return Out_P;
   end Propagate;

   --  The plain call comes first: its error wins, as in the plain API.
   function Plain_Value (Item : Base.Value_Result) return Real;
   function Plain_Value (Item : Base.Value_Result) return Real is
   begin
      if not Item.Success then
         raise Input_Error with Base.Text (Item.Failure);
      end if;
      return Item.Value;
   end Plain_Value;

   function Plain_Pair (Item : Base.Derivative_Result) return Real;
   function Plain_Pair (Item : Base.Derivative_Result) return Real is
   begin
      if not Item.Success then
         raise Input_Error with Base.Text (Item.Failure);
      end if;
      return Item.Value;
   end Plain_Pair;

   function Plain_Slope (Item : Base.Derivative_Result) return Real
   is (if Item.Success then Item.Derivative else 0.0);

   Names_X   : constant Name_Array := [X, No_Input, No_Input];
   Names_Ax  : constant Name_Array := [Alpha, X, No_Input];
   Names_Lx  : constant Name_Array := [Lambda, X, No_Input];
   Names_Abx : constant Name_Array := [Alpha, Beta, X];

   function One_Value
     (F     : Family_Id;
      N     : Natural;
      Xm    : Measured;
      Corr  : Correlation;
      Plain : Base.Value_Result) return Result
   is (Propagate
         (F,
          N,
          1,
          [Xm, Xm, Xm],
          Names_X,
          Corr,
          Plain_Value (Plain),
          0.0,
          False)
         .Value);

   function One_Pair
     (F     : Family_Id;
      N     : Natural;
      Xm    : Measured;
      Corr  : Correlation;
      Plain : Base.Derivative_Result) return Pair_Result
   is (Propagate
         (F,
          N,
          1,
          [Xm, Xm, Xm],
          Names_X,
          Corr,
          Plain_Pair (Plain),
          Plain_Slope (Plain),
          True));

   function Two_Value
     (F     : Family_Id;
      N     : Natural;
      Ps    : Measured;
      Xm    : Measured;
      Corr  : Correlation;
      Plain : Base.Value_Result) return Result
   is (Propagate
         (F,
          N,
          2,
          [Ps, Xm, Xm],
          (if F = Is_Gegenbauer then Names_Lx else Names_Ax),
          Corr,
          Plain_Value (Plain),
          0.0,
          False)
         .Value);

   function Two_Pair
     (F     : Family_Id;
      N     : Natural;
      Ps    : Measured;
      Xm    : Measured;
      Corr  : Correlation;
      Plain : Base.Derivative_Result) return Pair_Result
   is (Propagate
         (F,
          N,
          2,
          [Ps, Xm, Xm],
          (if F = Is_Gegenbauer then Names_Lx else Names_Ax),
          Corr,
          Plain_Pair (Plain),
          Plain_Slope (Plain),
          True));

   --  psi(x) for x > 0: shift above 10, then the asymptotic series.
   function Digamma (Item : LF) return LF;
   function Digamma (Item : LF) return LF is
      X   : LF := Item;
      Sum : LF := 0.0;
   begin
      while X < 10.0 loop
         Sum := Sum - 1.0 / X;
         X := X + 1.0;
      end loop;
      declare
         R : constant LF := 1.0 / (X * X);
      begin
         return
           Sum
           + Ada.Numerics.Long_Elementary_Functions.Log (X)
           - 0.5 / X
           - R * (1.0 / 12.0 - R * (1.0 / 120.0 - R * (1.0 / 252.0)));
      end;
   end Digamma;

   --  alpha(k) and beta(k) as jets in the parameters (variables 1 and 2),
   --  the formulas of Ricemath_Orthopoly_Recurrence. At k = 0 the beta
   --  derivative uses psi, the derivative of ln Gamma.
   type Jet_Pair is record
      A, B : Jet;
   end record;

   function Coef_Jets
     (Kind : Base.Family_Kind; Step : Natural; P1, P2 : LF; Plain_Beta : LF)
      return Jet_Pair;
   function Coef_Jets
     (Kind : Base.Family_Kind; Step : Natural; P1, P2 : LF; Plain_Beta : LF)
      return Jet_Pair
   is
      N    : constant LF := LF (Step);
      Zero : constant Jet := K (0.0);
      One  : constant Jet := K (1.0);
      Two  : constant Jet := K (2.0);
      Pa   : constant Jet := Var (1, P1);
      Pb   : constant Jet := Var (2, P2);
      Ln2  : constant LF := Ada.Numerics.Long_Elementary_Functions.Log (2.0);
      function Seed (G1, G2 : LF) return Jet
      is (V => Plain_Beta,
          G => [G1 * Plain_Beta, G2 * Plain_Beta, 0.0],
          H => [others => [others => 0.0]]);
   begin
      case Kind is
         when Base.Laguerre   =>
            return
              (K (2.0 * N + 1.0) + Pa,
               (if Step = 0
                then Seed (Digamma (P1 + 1.0), 0.0)
                else K (N) * (K (N) + Pa)));

         when Base.Gegenbauer =>
            return
              (Zero,
               (if Step = 0
                then Seed (Digamma (P1 + 0.5) - Digamma (P1 + 1.0), 0.0)
                elsif Step = 1
                then One / (Two * (Pa + One))
                else
                  K (N)
                  * (K (N) + Two * Pa - One)
                  / (K (4.0) * (K (N) + Pa) * (K (N) + Pa - One))));

         when Base.Jacobi     =>
            declare
               S : constant Jet := Pa + Pb;
               T : constant Jet := K (2.0 * N) + S;
            begin
               return
                 (A =>
                    (if Step = 0
                     then (Pb - Pa) / (S + Two)
                     else (Pb - Pa) * S / (T * (T + Two))),
                  B =>
                    (if Step = 0
                     then
                       Seed
                         (Ln2 + Digamma (P1 + 1.0) - Digamma (P1 + P2 + 2.0),
                          Ln2 + Digamma (P2 + 1.0) - Digamma (P1 + P2 + 2.0))
                     elsif Step = 1
                     then
                       K (4.0)
                       * (One + Pa)
                       * (One + Pb)
                       / ((Two + S) * (Two + S) * (K (3.0) + S))
                     else
                       K (4.0)
                       * K (N)
                       * (K (N) + Pa)
                       * (K (N) + Pb)
                       * (K (N) + S)
                       / (T * T * (T + One) * (T - One))));
            end;

         when others          =>
            return (Zero, Zero);
      end case;
   end Coef_Jets;

   function Recurrence_Coefficients
     (Kind : Base.Family_Kind;
      K    : Natural;
      P1   : Measured := (0.0, 0.0);
      P2   : Measured := (0.0, 0.0);
      Corr : Correlation := Independent) return Coefficient_Pair
   is
      Item  : constant Base.Family :=
        (case Kind is
           when Base.Laguerre   => (Base.Laguerre, P1.Value),
           when Base.Gegenbauer => (Base.Gegenbauer, P1.Value),
           when Base.Jacobi     => (Base.Jacobi, P1.Value, P2.Value),
           when others          => (Kind => Base.Legendre));
      Plain : constant Recu.Pair_Result :=
        Recu.Recurrence_Coefficients (Item, K);
      Nv    : constant Natural :=
        (case Kind is
           when Base.Laguerre | Base.Gegenbauer => 1,
           when Base.Jacobi                     => 2,
           when others                          => 0);
      Names : constant Name_Array :=
        (case Kind is
           when Base.Laguerre   => [Alpha, No_Input, No_Input],
           when Base.Gegenbauer => [Lambda, No_Input, No_Input],
           when Base.Jacobi     => [Alpha, Beta, No_Input],
           when others          => [others => No_Input]);
      P     : constant Measured_Array := [P1, P2, P2];
      Out_P : Coefficient_Pair;
   begin
      if not Plain.Success then
         raise Input_Error with Base.Text (Plain.Failure);
      end if;
      if Nv = 0 then
         Out_P.Alpha := (Ok => True, Val => Plain.Alpha, others => <>);
         Out_P.Beta := (Ok => True, Val => Plain.Beta, others => <>);
         return Out_P;
      end if;
      Check_Inputs (Nv, P, Names, Corr);
      declare
         J : constant Jet_Pair :=
           Coef_Jets (Kind, K, LF (P1.Value), LF (P2.Value), LF (Plain.Beta));
      begin
         Out_P.Alpha := Finish (Plain.Alpha, J.A.G, Nv, P, Names, Corr);
         Out_P.Beta := Finish (Plain.Beta, J.B.G, Nv, P, Names, Corr);
      end;
      if not Out_P.Alpha.Ok and then not Out_P.Beta.Ok then
         raise All_Unavailable with Overflow_Reason;
      end if;
      return Out_P;
   end Recurrence_Coefficients;

   function Legendre_P
     (N : Natural; X : Measured; Corr : Correlation := Independent)
      return Result
   is (One_Value (Is_Legendre, N, X, Corr, Leg.Legendre_P (N, X.Value)));

   function Legendre_P_With_Derivative
     (N : Natural; X : Measured; Corr : Correlation := Independent)
      return Pair_Result
   is (One_Pair
         (Is_Legendre,
          N,
          X,
          Corr,
          Leg.Legendre_P_With_Derivative (N, X.Value)));

   function Chebyshev_T
     (N : Natural; X : Measured; Corr : Correlation := Independent)
      return Result
   is (One_Value (Is_Chebyshev_T, N, X, Corr, Cheb.Chebyshev_T (N, X.Value)));

   function Chebyshev_T_With_Derivative
     (N : Natural; X : Measured; Corr : Correlation := Independent)
      return Pair_Result
   is (One_Pair
         (Is_Chebyshev_T,
          N,
          X,
          Corr,
          Cheb.Chebyshev_T_With_Derivative (N, X.Value)));

   function Chebyshev_U
     (N : Natural; X : Measured; Corr : Correlation := Independent)
      return Result
   is (One_Value (Is_Chebyshev_U, N, X, Corr, Cheb.Chebyshev_U (N, X.Value)));

   function Chebyshev_U_With_Derivative
     (N : Natural; X : Measured; Corr : Correlation := Independent)
      return Pair_Result
   is (One_Pair
         (Is_Chebyshev_U,
          N,
          X,
          Corr,
          Cheb.Chebyshev_U_With_Derivative (N, X.Value)));

   function Hermite_H
     (N : Natural; X : Measured; Corr : Correlation := Independent)
      return Result
   is (One_Value (Is_Hermite_H, N, X, Corr, Herm.Hermite_H (N, X.Value)));

   function Hermite_H_With_Derivative
     (N : Natural; X : Measured; Corr : Correlation := Independent)
      return Pair_Result
   is (One_Pair
         (Is_Hermite_H,
          N,
          X,
          Corr,
          Herm.Hermite_H_With_Derivative (N, X.Value)));

   function Hermite_He
     (N : Natural; X : Measured; Corr : Correlation := Independent)
      return Result
   is (One_Value (Is_Hermite_He, N, X, Corr, Herm.Hermite_He (N, X.Value)));

   function Hermite_He_With_Derivative
     (N : Natural; X : Measured; Corr : Correlation := Independent)
      return Pair_Result
   is (One_Pair
         (Is_Hermite_He,
          N,
          X,
          Corr,
          Herm.Hermite_He_With_Derivative (N, X.Value)));

   function Laguerre_L
     (N : Natural; X : Measured; Corr : Correlation := Independent)
      return Result
   is (One_Value (Is_Laguerre, N, X, Corr, Lag.Laguerre_L (N, X.Value)));

   function Laguerre_L_With_Derivative
     (N : Natural; X : Measured; Corr : Correlation := Independent)
      return Pair_Result
   is (One_Pair
         (Is_Laguerre,
          N,
          X,
          Corr,
          Lag.Laguerre_L_With_Derivative (N, X.Value)));

   function Gen_Laguerre_L
     (N     : Natural;
      Alpha : Measured;
      X     : Measured;
      Corr  : Correlation := Independent) return Result
   is (Two_Value
         (Is_Gen_Laguerre,
          N,
          Alpha,
          X,
          Corr,
          Lag.Gen_Laguerre_L (N, Alpha.Value, X.Value)));

   function Gen_Laguerre_L_With_Derivative
     (N     : Natural;
      Alpha : Measured;
      X     : Measured;
      Corr  : Correlation := Independent) return Pair_Result
   is (Two_Pair
         (Is_Gen_Laguerre,
          N,
          Alpha,
          X,
          Corr,
          Lag.Gen_Laguerre_L_With_Derivative (N, Alpha.Value, X.Value)));

   function Gegenbauer_C
     (N      : Natural;
      Lambda : Measured;
      X      : Measured;
      Corr   : Correlation := Independent) return Result
   is (Two_Value
         (Is_Gegenbauer,
          N,
          Lambda,
          X,
          Corr,
          Gegen.Gegenbauer_C (N, Lambda.Value, X.Value)));

   function Gegenbauer_C_With_Derivative
     (N      : Natural;
      Lambda : Measured;
      X      : Measured;
      Corr   : Correlation := Independent) return Pair_Result
   is (Two_Pair
         (Is_Gegenbauer,
          N,
          Lambda,
          X,
          Corr,
          Gegen.Gegenbauer_C_With_Derivative (N, Lambda.Value, X.Value)));

   function Jacobi_P
     (N           : Natural;
      Alpha, Beta : Measured;
      X           : Measured;
      Corr        : Correlation := Independent) return Result
   is (Propagate
         (Is_Jacobi,
          N,
          3,
          [Alpha, Beta, X],
          Names_Abx,
          Corr,
          Plain_Value (Jac.Jacobi_P (N, Alpha.Value, Beta.Value, X.Value)),
          0.0,
          False)
         .Value);

   function Jacobi_P_With_Derivative
     (N           : Natural;
      Alpha, Beta : Measured;
      X           : Measured;
      Corr        : Correlation := Independent) return Pair_Result
   is
      Plain : constant Base.Derivative_Result :=
        Jac.Jacobi_P_With_Derivative (N, Alpha.Value, Beta.Value, X.Value);
   begin
      return
        Propagate
          (Is_Jacobi,
           N,
           3,
           [Alpha, Beta, X],
           Names_Abx,
           Corr,
           Plain_Pair (Plain),
           Plain_Slope (Plain),
           True);
   end Jacobi_P_With_Derivative;
end Ricemath_Orthopoly_Uncertain;
