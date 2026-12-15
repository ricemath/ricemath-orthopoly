with Ricemath_Orthopoly_Checks;
with Ricemath_Orthopoly_Errors;
with Ricemath_Orthopoly_Floats;

package body Ricemath_Orthopoly_Golub_Welsch is
   package Checks is new Ricemath_Orthopoly_Checks (Base);
   package Fl is new Ricemath_Orthopoly_Floats (Base.Real);
   subtype Real is Base.Real;
   use type Real;

   function Failure (Reason : String) return Base.Error
   is (Ricemath_Orthopoly_Errors.No_Convergence,
       0,
       Reason'Length,
       "",
       Reason);

   --  Rust gauss_from_recurrence checks, in spec order.
   function Check
     (Alpha, Beta, Nodes, Weights, Work : Base.Real_Array) return Base.Error;
   function Check
     (Alpha, Beta, Nodes, Weights, Work : Base.Real_Array) return Base.Error
   is
      N    : constant Natural := Nodes'Length;
      Item : Base.Error := Checks.Check_Slice ("nodes", N, 0);
   begin
      if Checks.Is_Ok (Item) then
         Item := Checks.Check_Len ("weights", Weights'Length, N);
      end if;
      if Checks.Is_Ok (Item) then
         Item := Checks.Check_Len ("work", Work'Length, N);
      end if;
      if Checks.Is_Ok (Item) then
         Item := Checks.Check_Len ("alpha", Alpha'Length, N);
      end if;
      if Checks.Is_Ok (Item) then
         Item := Checks.Check_Len ("beta", Beta'Length, N);
      end if;
      for A of Alpha loop
         exit when not Checks.Is_Ok (Item);
         Item := Checks.Check_Finite ("alpha", A);
      end loop;
      for B of Beta loop
         exit when not Checks.Is_Ok (Item);
         if not (Fl.Is_Finite (B) and then B > Base.Zero) then
            Item := Checks.Invalid ("beta", "must be finite and positive");
         end if;
      end loop;
      return Item;
   end Check;

   --  One implicit QL sweep for rows L .. M; the first eigenvector row is
   --  carried in Weights. Rotates the bulge towards the leading end.
   procedure Sweep
     (Nodes, Weights, Work : in out Base.Real_Array; L, M : Natural);
   procedure Sweep
     (Nodes, Weights, Work : in out Base.Real_Array; L, M : Natural)
   is
      Gap    : constant Real := (Nodes (L + 1) - Nodes (L)) * Base.Half;
      Radius : Real := Fl.Hypot (Gap, Work (L));
      --  The eigenvalue of the leading 2 by 2 block nearest Nodes (L).
      Shift  : constant Real :=
        Work (L) * (Work (L) / (Gap + Real'Copy_Sign (Radius, Gap)));
      G      : Real := (Nodes (M) - Nodes (L)) + Shift;
      S      : Real := Base.One;
      C      : Real := Base.One;
      P      : Real := Base.Zero;
      Sine   : Real;
      Cosine : Real;
      R, Z   : Real;
   begin
      for I in reverse L .. M - 1 loop
         Sine := S * Work (I);
         Cosine := C * Work (I);
         Radius := Fl.Hypot (Sine, G);
         Work (I + 1) := Radius;
         if Radius = Base.Zero then
            C := Base.One;
            S := Base.Zero;
         else
            S := Sine / Radius;
            C := G / Radius;
         end if;
         G := Nodes (I + 1) - P;
         R := (Nodes (I) - G) * S + Base.Two * C * Cosine;
         P := S * R;
         Nodes (I + 1) := G + P;
         G := C * R - Cosine;
         Z := Weights (I + 1);
         Weights (I + 1) := S * Weights (I) + C * Z;
         Weights (I) := C * Weights (I) - S * Z;
      end loop;
      Nodes (L) := Nodes (L) - P;
      Work (L) := G;
      Work (M) := Base.Zero;
   end Sweep;

   --  Rust implicit_ql: eigenvalues into Nodes, first row into Weights.
   procedure Implicit_Ql
     (Nodes, Weights, Work : in out Base.Real_Array; Result : out Base.Error);
   procedure Implicit_Ql
     (Nodes, Weights, Work : in out Base.Real_Array; Result : out Base.Error)
   is
      N      : constant Natural := Nodes'Length;
      Sweeps : Natural := 0;
      M      : Natural;
      Scale  : Real;
   begin
      Result := Checks.No_Error;
      Weights := [others => Base.Zero];
      Weights (0) := Base.One;
      Work (N - 1) := Base.Zero;
      for L in 0 .. N - 1 loop
         loop
            M := L;
            while M + 1 < N loop
               Scale := Fl.Maximum (abs Nodes (M), abs Nodes (M + 1));
               exit when abs Work (M) <= Base.Epsilon * Scale;
               M := M + 1;
            end loop;
            exit when M = L;
            if Sweeps = 30 * N then
               Result := Failure ("implicit QL sweep limit");
               return;
            end if;
            Sweeps := Sweeps + 1;
            Sweep (Nodes, Weights, Work, L, M);
            if not (Fl.Is_Finite (Nodes (L)) and then Fl.Is_Finite (Work (L)))
            then
               Result := Failure ("implicit QL overflow");
               return;
            end if;
         end loop;
      end loop;
   end Implicit_Ql;

   --  Rust christoffel: value and slope of the last polynomial, and the sum
   --  of q(k)**2; Work (k) holds sqrt (Beta (k)) for k >= 1.
   procedure Christoffel
     (Alpha, Work : Base.Real_Array; X : Real; P, Dp, Sum : out Real);
   procedure Christoffel
     (Alpha, Work : Base.Real_Array; X : Real; P, Dp, Sum : out Real)
   is
      Prev   : Real := Base.Zero;
      Q      : Real := Base.One;
      Dprev  : Real := Base.Zero;
      Dq     : Real := Base.Zero;
      B      : Real;
      Pk, Dk : Real;
   begin
      Sum := Base.One;
      for K in 0 .. Work'Length - 1 loop
         B := (if K = 0 then Base.Zero else Work (K));
         Pk := (X - Alpha (K)) * Q - B * Prev;
         Dk := Q + (X - Alpha (K)) * Dq - B * Dprev;
         if K + 1 = Work'Length then
            P := Pk;
            Dp := Dk;
            return;
         end if;
         Prev := Q;
         Dprev := Dq;
         Q := Pk / Work (K + 1);
         Dq := Dk / Work (K + 1);
         Sum := Sum + Q * Q;
      end loop;
      P := Q;
      Dp := Dq;
   end Christoffel;

   --  Two Newton steps and the Christoffel weight for each node.
   procedure Refine
     (Alpha, Work    : Base.Real_Array;
      Nodes, Weights : in out Base.Real_Array;
      Mass           : Real;
      Result         : out Base.Error);
   procedure Refine
     (Alpha, Work    : Base.Real_Array;
      Nodes, Weights : in out Base.Real_Array;
      Mass           : Real;
      Result         : out Base.Error)
   is
      P, Dp, Sum, Step : Real;
   begin
      Result := Checks.No_Error;
      for I in Nodes'Range loop
         for Count in 1 .. 2 loop
            Christoffel (Alpha, Work, Nodes (I), P, Dp, Sum);
            Step := P / Dp;
            if not Fl.Is_Finite (Step) then
               Result := Failure ("Newton refinement overflow");
               return;
            end if;
            Nodes (I) := Nodes (I) - Step;
         end loop;
         Christoffel (Alpha, Work, Nodes (I), P, Dp, Sum);
         Weights (I) := Mass / Sum;
         if not Fl.Is_Finite (Nodes (I))
           or else not Fl.Is_Finite (Weights (I))
           or else Weights (I) <= Base.Zero
         then
            Result := Failure ("Christoffel weight overflow or underflow");
            return;
         end if;
      end loop;
   end Refine;

   procedure Gauss_From_Recurrence
     (Alpha, Beta         : Base.Real_Array;
      Nodes, Weights, Work : in out Base.Real_Array;
      Result              : out Base.Error)
   is
      N    : constant Natural := Nodes'Length;
      X, W : Real;
      J    : Integer;
   begin
      Result := Check (Alpha, Beta, Nodes, Weights, Work);
      if not Checks.Is_Ok (Result) then
         return;
      end if;
      Nodes := Alpha;
      for K in 1 .. N - 1 loop
         Work (K - 1) := Fl.Sqrt (Beta (K));
      end loop;
      Implicit_Ql (Nodes, Weights, Work, Result);
      if not Checks.Is_Ok (Result) then
         return;
      end if;
      for Z of Weights loop
         Z := Beta (0) * Z * Z;
      end loop;
      --  Work now holds the recurrence denominators, not QL off-diagonals.
      for K in 1 .. N - 1 loop
         Work (K) := Fl.Sqrt (Beta (K));
      end loop;
      Refine (Alpha, Work, Nodes, Weights, Beta (0), Result);
      if not Checks.Is_Ok (Result) then
         return;
      end if;
      for I in 1 .. N - 1 loop
         X := Nodes (I);
         W := Weights (I);
         J := I;
         while J > 0 and then Nodes (J - 1) > X loop
            Nodes (J) := Nodes (J - 1);
            Weights (J) := Weights (J - 1);
            J := J - 1;
         end loop;
         Nodes (J) := X;
         Weights (J) := W;
      end loop;
   end Gauss_From_Recurrence;
end Ricemath_Orthopoly_Golub_Welsch;
