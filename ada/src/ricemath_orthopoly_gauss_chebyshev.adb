with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Orthopoly_Checks;

package body Ricemath_Orthopoly_Gauss_Chebyshev is
   package Checks is new Ricemath_Orthopoly_Checks (Base);
   package Maths is new Ada.Numerics.Generic_Elementary_Functions (Base.Real);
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

   procedure Gauss_Chebyshev_T
     (Nodes, Weights : in out Base.Real_Array; Result : out Base.Error)
   is
      N : constant Natural := Nodes'Length;
      W : Real;
      X : Real;
   begin
      Result := Check (Nodes, Weights);
      if not Checks.Is_Ok (Result) then
         return;
      end if;
      W := Base.Pi / Real (N);
      for I in 0 .. (N + 1) / 2 - 1 loop
         X :=
           (if I = N - 1 - I
            then Base.Zero
            else Maths.Cos (Base.Pi * (Real (I) + Base.Half) / Real (N)));
         Nodes (I) := -X;
         Nodes (N - 1 - I) := X;
         Weights (I) := W;
         Weights (N - 1 - I) := W;
      end loop;
   end Gauss_Chebyshev_T;

   procedure Gauss_Chebyshev_U
     (Nodes, Weights : in out Base.Real_Array; Result : out Base.Error)
   is
      N     : constant Natural := Nodes'Length;
      Scale : constant Real := Base.Pi / Real (N + 1);
      X, S  : Real;
      Angle : Real;
      W     : Real;
   begin
      Result := Check (Nodes, Weights);
      if not Checks.Is_Ok (Result) then
         return;
      end if;
      for I in 0 .. (N + 1) / 2 - 1 loop
         if I = N - 1 - I then
            X := Base.Zero;
            S := Base.One;
         else
            Angle := Base.Pi * Real (I + 1) / Real (N + 1);
            X := Maths.Cos (Angle);
            S := Maths.Sin (Angle);
         end if;
         W := Scale * S * S;
         Nodes (I) := -X;
         Nodes (N - 1 - I) := X;
         Weights (I) := W;
         Weights (N - 1 - I) := W;
      end loop;
   end Gauss_Chebyshev_U;
end Ricemath_Orthopoly_Gauss_Chebyshev;
