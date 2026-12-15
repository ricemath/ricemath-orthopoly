with Ricemath_Orthopoly_Checks;
with Ricemath_Orthopoly_Errors;
with Ricemath_Orthopoly_Floats;

package body Ricemath_Orthopoly_Discrete is
   package Checks is new Ricemath_Orthopoly_Checks (Base);
   package F is new Ricemath_Orthopoly_Floats (Base.Real);
   subtype Real is Base.Real;
   use type Base.Real;

   function Finite (X : Real) return Boolean;
   function Check_Inputs
     (Nodes, Weights, Alpha, Beta, Work : Base.Real_Array) return Base.Error;

   Breakdown : constant String :=
     "discrete Stieltjes residual has no positive finite norm";

   function Finite (X : Real) return Boolean
   is (abs X <= Base.Max);

   function Check_Inputs
     (Nodes, Weights, Alpha, Beta, Work : Base.Real_Array) return Base.Error
   is
      Item : Base.Error := Checks.Check_Slice ("nodes", Nodes'Length, 0);
   begin
      if Checks.Is_Ok (Item) then
         Item := Checks.Check_Len ("weights", Weights'Length, Nodes'Length);
      end if;
      if Checks.Is_Ok (Item) then
         Item := Checks.Check_Len ("beta", Beta'Length, Alpha'Length);
      end if;
      if Checks.Is_Ok (Item)
        and then (Alpha'Length = 0 or else Alpha'Length > Nodes'Length)
      then
         Item :=
           (Ricemath_Orthopoly_Errors.Length_Mismatch,
            5,
            0,
            "alpha",
            "",
            Ricemath_Orthopoly_Errors.Count (Nodes'Length),
            Ricemath_Orthopoly_Errors.Count (Alpha'Length));
      end if;
      if Checks.Is_Ok (Item) then
         Item := Checks.Check_Len ("work", Work'Length, 2 * Nodes'Length);
      end if;
      if Checks.Is_Ok (Item) then
         for W of Weights loop
            if not Finite (W) or else W <= 0.0 then
               return
                 Checks.Invalid ("weights", "must be finite and positive");
            end if;
         end loop;
         for X of Nodes loop
            if not Finite (X) then
               return Checks.Invalid ("nodes", "must be finite");
            end if;
         end loop;
      end if;
      return Item;
   end Check_Inputs;

   procedure Stieltjes
     (Nodes, Weights : Base.Real_Array;
      Alpha, Beta    : in out Base.Real_Array;
      Work           : in out Base.Real_Array;
      Result         : out Base.Error)
   is
      N        : constant Natural := Nodes'Length;
      Mass     : Real := 0.0;
      Mean     : Real;
      Norm     : Real;
      Coupling : Real := 0.0;
      Residual : Real;
      Next     : Real;
   begin
      Result := Check_Inputs (Nodes, Weights, Alpha, Beta, Work);
      if not Checks.Is_Ok (Result) then
         return;
      end if;
      for W of Weights loop
         Mass := Mass + W;
      end loop;
      --  Work (0 .. N - 1) is the previous vector, Work (N .. 2 N - 1) the
      --  current vector.
      Work (0 .. N - 1) := [others => 0.0];
      Work (N .. 2 * N - 1) := [others => 1.0 / F.Sqrt (Mass)];
      Beta (0) := Mass;
      for K in 0 .. Alpha'Length - 1 loop
         Mean := 0.0;
         for I in 0 .. N - 1 loop
            Mean :=
              Mean + Weights (I) * Nodes (I) * Work (N + I) * Work (N + I);
         end loop;
         Alpha (K) := Mean;
         exit when K + 1 = Alpha'Length;
         Norm := 0.0;
         for I in 0 .. N - 1 loop
            Residual :=
              (Nodes (I) - Mean) * Work (N + I) - Coupling * Work (I);
            Work (I) := Residual;
            Norm := Norm + Weights (I) * Residual * Residual;
         end loop;
         if not Finite (Norm) or else Norm <= 0.0 then
            Result :=
              (Ricemath_Orthopoly_Errors.No_Convergence,
               0,
               Breakdown'Length,
               "",
               Breakdown);
            return;
         end if;
         Beta (K + 1) := Norm;
         Coupling := F.Sqrt (Norm);
         for I in 0 .. N - 1 loop
            Next := Work (I) / Coupling;
            Work (I) := Work (N + I);
            Work (N + I) := Next;
         end loop;
      end loop;
   end Stieltjes;

   procedure Lanczos
     (Nodes, Weights : Base.Real_Array;
      Alpha, Beta    : in out Base.Real_Array;
      Work           : in out Base.Real_Array;
      Result         : out Base.Error)
   is
      N              : constant Natural := Nodes'Length;
      Mass           : Real;
      C, S, Root     : Real;
      A, B, T        : Real;
      CC, SS, CS     : Real;
      Bulge, Radius  : Real;
   begin
      Result := Check_Inputs (Nodes, Weights, Alpha, Beta, Work);
      if not Checks.Is_Ok (Result) then
         return;
      end if;
      --  Work (0 .. N - 1) is the diagonal, Work (N .. 2 N - 1) the off part.
      Work (0) := Nodes (0);
      Work (N .. 2 * N - 1) := [others => 0.0];
      Mass := Weights (0);
      for M in 1 .. N - 1 loop
         for J in reverse 0 .. M - 1 loop
            Work (J + 1) := Work (J);
            Work (N + J + 1) := Work (N + J);
         end loop;
         Work (0) := Nodes (M);
         Work (N) := 0.0;
         Root := F.Hypot (F.Sqrt (Weights (M)), F.Sqrt (Mass));
         C := F.Sqrt (Weights (M)) / Root;
         S := F.Sqrt (Mass) / Root;
         Mass := Mass + Weights (M);
         for J in 0 .. M - 1 loop
            A := Work (J);
            B := Work (J + 1);
            T := Work (N + J);
            CC := C * C;
            SS := S * S;
            CS := C * S;
            Work (J) := CC * A + 2.0 * CS * T + SS * B;
            Work (J + 1) := SS * A - 2.0 * CS * T + CC * B;
            Work (N + J) := CS * (B - A) + (CC - SS) * T;
            if J + 1 < M then
               Bulge := S * Work (N + J + 1);
               Work (N + J + 1) := C * Work (N + J + 1);
               Radius := F.Hypot (Work (N + J), Bulge);
               if Radius = 0.0 then
                  C := 1.0;
                  S := 0.0;
               else
                  C := Work (N + J) / Radius;
                  S := Bulge / Radius;
               end if;
               Work (N + J) := Radius;
            end if;
         end loop;
      end loop;
      for K in 0 .. Alpha'Length - 1 loop
         Alpha (K) := Work (K);
      end loop;
      Beta (0) := Mass;
      for K in 1 .. Beta'Length - 1 loop
         Beta (K) := Work (N + K - 1) * Work (N + K - 1);
      end loop;
   end Lanczos;
end Ricemath_Orthopoly_Discrete;
