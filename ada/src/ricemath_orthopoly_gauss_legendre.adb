with Ricemath_Orthopoly_Checks;
with Ricemath_Orthopoly_Errors;
with Ricemath_Orthopoly_Floats;
with Ricemath_Orthopoly_Legendre;

package body Ricemath_Orthopoly_Gauss_Legendre is
   package Checks is new Ricemath_Orthopoly_Checks (Base);
   package Leg is new Ricemath_Orthopoly_Legendre (Base);
   package F is new Ricemath_Orthopoly_Floats (Base.Real);
   subtype Real is Base.Real;
   use type Real;

   Reason : constant String :=
     "Gauss-Legendre Newton iteration exceeded 100 steps";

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

   --  Newton iteration for one root; Done is False after 100 steps.
   procedure Newton
     (N      : Natural;
      X      : in out Real;
      Done   : out Boolean;
      Result : out Base.Error);
   procedure Newton
     (N      : Natural;
      X      : in out Real;
      Done   : out Boolean;
      Result : out Base.Error)
   is
      P, Dp, Step : Real;
   begin
      Done := False;
      for Count in 1 .. 100 loop
         Leg.Legendre_P_With_Derivative (N, X, P, Dp, Result);
         if not Checks.Is_Ok (Result) then
            return;
         end if;
         Step := P / Dp;
         X := X - Step;
         if abs Step <= Base.Two * Base.Epsilon * abs X then
            Done := True;
            return;
         end if;
      end loop;
   end Newton;

   procedure Gauss_Legendre
     (Nodes, Weights : in out Base.Real_Array; Result : out Base.Error)
   is
      N      : constant Natural := Nodes'Length;
      X, W   : Real;
      P, Dp  : Real;
      Done   : Boolean;
      Middle : Boolean;
   begin
      Result := Check (Nodes, Weights);
      if not Checks.Is_Ok (Result) then
         return;
      end if;
      for I in 0 .. (N + 1) / 2 - 1 loop
         Middle := I = N - 1 - I;
         X :=
           (if Middle
            then Base.Zero
            else F.Cos (Base.Pi * (Real (I) + 0.75) / (Real (N) + Base.Half)));
         Done := Middle;
         if not Middle then
            Newton (N, X, Done, Result);
            if not Checks.Is_Ok (Result) then
               return;
            end if;
         end if;
         if not Done then
            Result :=
              (Ricemath_Orthopoly_Errors.No_Convergence,
               0,
               Reason'Length,
               "",
               Reason);
            return;
         end if;
         Leg.Legendre_P_With_Derivative (N, X, P, Dp, Result);
         if not Checks.Is_Ok (Result) then
            return;
         end if;
         W := Base.Two / ((Base.One - X * X) * Dp * Dp);
         Nodes (I) := -X;
         Nodes (N - 1 - I) := X;
         Weights (I) := W;
         Weights (N - 1 - I) := W;
      end loop;
   end Gauss_Legendre;
end Ricemath_Orthopoly_Gauss_Legendre;
