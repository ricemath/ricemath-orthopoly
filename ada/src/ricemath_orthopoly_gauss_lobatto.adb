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

   function Fail (Reason : String) return Base.Error;
   function Fail (Reason : String) return Base.Error
   is (Ricemath_Orthopoly_Errors.No_Convergence,
       0,
       Reason'Length,
       "",
       Reason);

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

   procedure Interior_Newton
     (Seed    : Real;
      Reason  : String;
      Step_At :
        not null access procedure
          (X : Real; Step : out Real; Result : out Base.Error);
      X       : out Real;
      Result  : out Base.Error)
   is
      Step, Next : Real;
   begin
      X := Seed;
      Result := Fail (Reason);
      if F.Is_Finite (X) and then abs X < Base.One then
         for Count in 1 .. 64 loop
            Step_At (X, Step, Result);
            if not Checks.Is_Ok (Result) then
               return;
            end if;
            Next := X - Step;
            if not F.Is_Finite (Next) or else abs Next >= Base.One then
               exit;
            end if;
            X := Next;
            if abs Step <= 4.0 * Base.Epsilon then
               Result := Checks.No_Error;
               return;
            end if;
         end loop;
         Result := Fail (Reason);
      end if;
   end Interior_Newton;

   procedure Gauss_Lobatto_Legendre
     (Nodes, Weights : in out Base.Real_Array; Result : out Base.Error)
   is
      N      : constant Natural := Nodes'Length;
      Scale  : Real;
      Seed   : Real;
      X, W   : Real;
      P      : Real;

      procedure Step_At (X : Real; Step : out Real; Result : out Base.Error);
      procedure Step_At (X : Real; Step : out Real; Result : out Base.Error) is
         Item, Dp, Ddp : Real;
      begin
         Step := Base.Zero;
         Leg.Legendre_P_With_Derivative (N - 1, X, Item, Dp, Result);
         if Checks.Is_Ok (Result) then
            Ddp := (Base.Two * X * Dp - Scale * Item) / (Base.One - X * X);
            Step := Dp / Ddp;
         end if;
      end Step_At;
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
      W := Base.Two / Scale;
      Weights (0) := W;
      Weights (N - 1) := W;
      for I in 1 .. (N + 1) / 2 - 1 loop
         Seed :=
           (if 2 * I = N - 1
            then Base.Zero
            else -F.Cos (Base.Pi * Real (I) / Real (N - 1)));
         Interior_Newton
           (Seed, "Lobatto node Newton iteration", Step_At'Access, X, Result);
         if not Checks.Is_Ok (Result) then
            return;
         end if;
         Leg.Legendre_P (N - 1, X, P, Result);
         if not Checks.Is_Ok (Result) then
            return;
         end if;
         W := Base.Two / (Scale * P * P);
         Nodes (I) := X;
         Nodes (N - 1 - I) := -X;
         Weights (I) := W;
         Weights (N - 1 - I) := W;
      end loop;
   end Gauss_Lobatto_Legendre;

   procedure Gauss_Radau_Legendre
     (Nodes, Weights : in out Base.Real_Array; Result : out Base.Error)
   is
      N     : constant Natural := Nodes'Length;
      Nf    : constant Real := Real (N);
      Scale : constant Real := Nf * Nf;
      X, P  : Real;

      procedure Step_At (X : Real; Step : out Real; Result : out Base.Error);
      procedure Step_At (X : Real; Step : out Real; Result : out Base.Error) is
         Item, Dp, Pn, Dpn, Sum : Real;
      begin
         Step := Base.Zero;
         Leg.Legendre_P_With_Derivative (N - 1, X, Item, Dp, Result);
         if not Checks.Is_Ok (Result) then
            return;
         end if;
         Leg.Legendre_P_With_Derivative (N, X, Pn, Dpn, Result);
         if Checks.Is_Ok (Result) then
            Sum := Item + Pn;
            Step := Sum / (Dp + Dpn - Sum / (Base.One + X));
         end if;
      end Step_At;
   begin
      Result := Check (Nodes, Weights);
      if not Checks.Is_Ok (Result) then
         return;
      end if;
      Nodes (0) := -Base.One;
      Weights (0) := Base.Two / Scale;
      for I in 1 .. N - 1 loop
         Interior_Newton
           (-F.Cos (Base.Pi * (Real (I) + 0.25) / Nf),
            "Radau node Newton iteration",
            Step_At'Access,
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
