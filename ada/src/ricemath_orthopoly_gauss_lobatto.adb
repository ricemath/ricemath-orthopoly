with Ricemath_Orthopoly_Checks;
with Ricemath_Orthopoly_Errors;
with Ricemath_Orthopoly_Floats;
with Ricemath_Orthopoly_Legendre;

package body Ricemath_Orthopoly_Gauss_Lobatto is
   package Checks is new Ricemath_Orthopoly_Checks (Base);
   package Leg is new Ricemath_Orthopoly_Legendre (Base);
   package F is new Ricemath_Orthopoly_Floats (Base.Real);
   subtype Real is Base.Real;
   use type Real;

   --  Rust check_slice then check_len.
   function Check (Nodes, Weights : Base.Real_Array) return Base.Error;
   function Check (Nodes, Weights : Base.Real_Array) return Base.Error is
      Item : constant Base.Error :=
        Checks.Check_Slice ("nodes", Nodes'Length, 0);
   begin
      return
        (if Checks.Is_Ok (Item)
         then Checks.Check_Len ("weights", Weights'Length, Nodes'Length)
         else Item);
   end Check;

   function Failure (Reason : String) return Base.Error
   is (Ricemath_Orthopoly_Errors.No_Convergence, 0, Reason'Length, "", Reason);

   type Rule_Kind is (Lobatto, Radau);

   --  The Newton step at X for the rule: the value divided by its slope.
   procedure Step
     (Kind   : Rule_Kind;
      N      : Natural;
      X      : Real;
      Item   : out Real;
      Result : out Base.Error);
   procedure Step
     (Kind   : Rule_Kind;
      N      : Natural;
      X      : Real;
      Item   : out Real;
      Result : out Base.Error)
   is
      P, Dp, Pn, Dpn, Sum : Real;
   begin
      Item := Base.Zero;
      Leg.Legendre_P_With_Derivative (N - 1, X, P, Dp, Result);
      if not Checks.Is_Ok (Result) then
         return;
      end if;
      case Kind is
         when Lobatto =>
            Item :=
              Dp
              / ((Base.Two * X * Dp - Real (N) * Real (N - 1) * P)
                 / (Base.One - X * X));

         when Radau   =>
            Leg.Legendre_P_With_Derivative (N, X, Pn, Dpn, Result);
            if not Checks.Is_Ok (Result) then
               return;
            end if;
            Sum := P + Pn;
            Item := Sum / (Dp + Dpn - Sum / (Base.One + X));
      end case;
   end Step;

   --  Rust interior_newton: at most 64 steps, the iterate stays inside
   --  (-1, 1), stop when the step is at most 4 epsilon.
   procedure Interior_Newton
     (Kind   : Rule_Kind;
      N      : Natural;
      Seed   : Real;
      Reason : String;
      X      : out Real;
      Result : out Base.Error);
   procedure Interior_Newton
     (Kind   : Rule_Kind;
      N      : Natural;
      Seed   : Real;
      Reason : String;
      X      : out Real;
      Result : out Base.Error)
   is
      Delta_X, Next : Real;
   begin
      X := Seed;
      Result := Checks.No_Error;
      if F.Is_Finite (X) and then abs X < Base.One then
         for Count in 1 .. 64 loop
            Step (Kind, N, X, Delta_X, Result);
            if not Checks.Is_Ok (Result) then
               return;
            end if;
            Next := X - Delta_X;
            exit when not F.Is_Finite (Next) or else abs Next >= Base.One;
            X := Next;
            if abs Delta_X <= 4.0 * Base.Epsilon then
               return;
            end if;
         end loop;
      end if;
      Result := Failure (Reason);
   end Interior_Newton;

   procedure Gauss_Lobatto_Legendre
     (Nodes, Weights : in out Base.Real_Array; Result : out Base.Error)
   is
      N     : constant Natural := Nodes'Length;
      Scale : Real;
      X, P  : Real;
      Item  : Real;
      Seed  : Real;
   begin
      Result := Check (Nodes, Weights);
      if not Checks.Is_Ok (Result) then
         return;
      end if;
      if N = 1 then
         Result :=
           Checks.Invalid ("nodes", "Lobatto needs at least two nodes");
         return;
      end if;
      Scale := Real (N) * Real (N - 1);
      Nodes (0) := -Base.One;
      Nodes (N - 1) := Base.One;
      Weights (0) := Base.Two / Scale;
      Weights (N - 1) := Base.Two / Scale;
      for I in 1 .. (N + 1) / 2 - 1 loop
         Seed :=
           (if 2 * I = N - 1
            then Base.Zero
            else -F.Cos (Base.Pi * Real (I) / Real (N - 1)));
         Interior_Newton
           (Lobatto, N, Seed, "Lobatto node Newton iteration", X, Result);
         if not Checks.Is_Ok (Result) then
            return;
         end if;
         Leg.Legendre_P (N - 1, X, P, Result);
         if not Checks.Is_Ok (Result) then
            return;
         end if;
         Item := Base.Two / (Scale * P * P);
         Nodes (I) := X;
         Nodes (N - 1 - I) := -X;
         Weights (I) := Item;
         Weights (N - 1 - I) := Item;
      end loop;
   end Gauss_Lobatto_Legendre;

   procedure Gauss_Radau_Legendre
     (Nodes, Weights : in out Base.Real_Array; Result : out Base.Error)
   is
      N     : constant Natural := Nodes'Length;
      Scale : Real;
      X, P  : Real;
   begin
      Result := Check (Nodes, Weights);
      if not Checks.Is_Ok (Result) then
         return;
      end if;
      Scale := Real (N) * Real (N);
      Nodes (0) := -Base.One;
      Weights (0) := Base.Two / Scale;
      for I in 1 .. N - 1 loop
         Interior_Newton
           (Radau,
            N,
            -F.Cos (Base.Pi * (Real (I) + 0.25) / Real (N)),
            "Radau node Newton iteration",
            X,
            Result);
         if not Checks.Is_Ok (Result) then
            return;
         end if;
         Leg.Legendre_P (N - 1, X, P, Result);
         if not Checks.Is_Ok (Result) then
            return;
         end if;
         Nodes (I) := X;
         Weights (I) := (Base.One - X) / (Scale * P * P);
      end loop;
   end Gauss_Radau_Legendre;
end Ricemath_Orthopoly_Gauss_Lobatto;
