with AUnit.Assertions;        use AUnit.Assertions;
with Ada.Characters.Handling; use Ada.Characters.Handling;
with Fixture_Reader;          use Fixture_Reader;
with Fixture_Replay;
with Ricemath_Orthopoly;
with Ricemath_Orthopoly_Errors;
with Ricemath_Orthopoly_Floats;
with Ricemath_Orthopoly_Laguerre;
with Ricemath_Orthopoly_Legendre;

package body Laguerre_Legendre_Tests is
   use type Ricemath_Orthopoly_Errors.Status_Kind;

   pragma Style_Checks ("-s");  --  Test helpers have no separate spec.
   type Function_Kind is (Laguerre_L, Gen_Laguerre_L, Legendre_P);

   generic
      type Real is digits <>;
      Suffix : String;
   procedure Check_Replay;

   procedure Check_Replay is
      package Base is new Ricemath_Orthopoly (Real);
      package L is new Ricemath_Orthopoly_Laguerre (Base);
      package P is new Ricemath_Orthopoly_Legendre (Base);
      package F is new Ricemath_Orthopoly_Floats (Real);
      package R is new Fixture_Replay (Real);
      use type Base.Real_Array;
      Item   : constant Table :=
        Read ("tests/fixtures/eval" & Suffix & ".tsv");
      Values : Base.Real_Array (0 .. 127);
      Failed : Base.Error;

      function To_Real (Row : Positive; Name : String) return Real is
         X : constant Long_Float := Numeric_Field (Item, Row, Name);
      begin
         return
           (if X /= X
            then F.NaN
            elsif abs X > Long_Float (Real'Last)
            then (if X < 0.0 then -F.Infinity else F.Infinity)
            else Real (X));
      end To_Real;

      function Value
        (Kind : Function_Kind; N : Natural; A, X : Real)
         return Base.Value_Result
      is (case Kind is
            when Laguerre_L     => L.Laguerre_L (N, X),
            when Gen_Laguerre_L => L.Gen_Laguerre_L (N, A, X),
            when Legendre_P     => P.Legendre_P (N, X));

      function Slope
        (Kind : Function_Kind; N : Natural; A, X : Real)
         return Base.Derivative_Result
      is (case Kind is
            when Laguerre_L     => L.Laguerre_L_With_Derivative (N, X),
            when Gen_Laguerre_L => L.Gen_Laguerre_L_With_Derivative (N, A, X),
            when Legendre_P     => P.Legendre_P_With_Derivative (N, X));

      procedure Fill (Kind : Function_Kind; A, X : Real; Last : Natural) is
      begin
         case Kind is
            when Laguerre_L     =>
               L.Laguerre_L_All (X, Values (0 .. Last), Failed);

            when Gen_Laguerre_L =>
               L.Gen_Laguerre_L_All (A, X, Values (0 .. Last), Failed);

            when Legendre_P     =>
               P.Legendre_P_All (X, Values (0 .. Last), Failed);
         end case;
      end Fill;

      procedure Row_Check (Kind : Function_Kind; Row : Positive) is
         N    : constant Natural := Natural (Numeric_Field (Item, Row, "n"));
         A    : constant Real :=
           (if Kind = Gen_Laguerre_L then To_Real (Row, "a") else 0.0);
         X    : constant Real := To_Real (Row, "x");
         V    : constant Base.Value_Result := Value (Kind, N, A, X);
         D    : constant Base.Derivative_Result := Slope (Kind, N, A, X);
         Name : constant String := Field (Item, Row, "error");
      begin
         if Name /= "-" then
            --  An error row names its input.
            Assert (not V.Success and not D.Success, "error " & Name);
            Assert (V.Failure.Name = Name and D.Failure.Name = Name, "name");
            return;
         end if;
         Assert (V.Success and D.Success, "success row");
         Assert
           (R.Check_Row (Item, Row, V.Value, "o", "mag", "k")
            and R.Check_Row (Item, Row, D.Value, "o", "mag", "k"),
            "v");
         Assert (R.Check_Row (Item, Row, D.Derivative, "d", "dmag", "k"), "d");
         if N < Values'Length then
            Fill (Kind, A, X, N);
            Assert (Failed.Kind = Ricemath_Orthopoly_Errors.Okay, "all");
            Assert (R.Check_Row (Item, Row, Values (N), "o", "mag", "k"), "f");
         end if;
      end Row_Check;

      procedure Rust_Tests is
         Big   : constant Natural := Ricemath_Orthopoly_Errors.Max_Order + 1;
         Slice : Base.Real_Array (0 .. 2) := [9.0, 9.0, 9.0];
         Empty : Base.Real_Array (1 .. 0);
      begin
         --  Given the Rust doc examples, when ported, then values agree.
         Assert
           (L.Laguerre_L (2, 1.0).Value = -0.5
            and L.Laguerre_L_With_Derivative (2, 1.0).Derivative = -1.0
            and L.Gen_Laguerre_L (2, 1.0, 1.0).Value = 0.5
            and L.Gen_Laguerre_L_With_Derivative (2, 1.0, 1.0).Derivative
                = -2.0,
            "laguerre values");
         L.Laguerre_L_All (1.0, Slice, Failed);
         Assert (Slice = [1.0, 0.0, -0.5], "laguerre all");
         L.Gen_Laguerre_L_All (1.0, 1.0, Slice, Failed);
         Assert (Slice = [1.0, 1.0, 0.5], "gen laguerre all");
         P.Legendre_P_All (0.5, Slice, Failed);
         Assert (Slice = [1.0, 0.5, -0.125], "legendre all");
         --  Given Rust legendre values_and_errors, when ported, then equal.
         Assert
           (P.Legendre_P (0, 7.0).Value = 1.0
            and P.Legendre_P (1, -0.25).Value = -0.25
            and P.Legendre_P_With_Derivative (0, 0.5).Value = 1.0
            and P.Legendre_P_With_Derivative (0, 0.5).Derivative = 0.0,
            "legendre values");
         Assert
           (P.Legendre_P (Big, 0.5).Failure.Kind
              = Ricemath_Orthopoly_Errors.Order_Too_Large
            and P.Legendre_P (Big, 0.5).Failure.Name = "n"
            and P.Legendre_P_With_Derivative (2, F.NaN).Failure.Name = "x",
            "legendre errors");
         Slice := [9.0, 9.0, 9.0];
         P.Legendre_P_All (F.Infinity, Slice, Failed);
         Assert
           (Failed.Name = "x" and Slice = [9.0, 9.0, 9.0], "legendre keep");
         P.Legendre_P_All (0.5, Empty, Failed);
         Assert
           (Failed.Kind = Ricemath_Orthopoly_Errors.Empty_Slice
            and Failed.Name = "out",
            "empty");
         --  Given bad input, when run, then errors follow the Rust order.
         Assert
           (L.Laguerre_L (Big, F.NaN).Failure.Name = "n"
            and L.Gen_Laguerre_L (Big, -1.0, F.NaN).Failure.Name = "n"
            and L.Gen_Laguerre_L (0, -1.0, F.NaN).Failure.Name = "alpha"
            and L.Laguerre_L (0, F.NaN).Failure.Name = "x",
            "laguerre order");
         L.Gen_Laguerre_L_All (-1.0, F.NaN, Empty, Failed);
         Assert (Failed.Kind = Ricemath_Orthopoly_Errors.Empty_Slice, "e1");
         L.Gen_Laguerre_L_All (-1.0, F.NaN, Slice, Failed);
         Assert (Failed.Name = "alpha" and Slice = [9.0, 9.0, 9.0], "e2");
         L.Gen_Laguerre_L_All (0.0, F.NaN, Slice, Failed);
         Assert (Failed.Name = "x" and Slice = [9.0, 9.0, 9.0], "e3");
         L.Laguerre_L_All (F.NaN, Slice, Failed);
         Assert (Failed.Name = "x" and Slice = [9.0, 9.0, 9.0], "e4");
      end Rust_Tests;

   begin
      --  Given the fixture rows, when replayed, then every row passes.
      for Kind in Function_Kind loop
         for Row in 1 .. Row_Count (Item) loop
            if Field (Item, Row, "function")
              = To_Lower (Function_Kind'Image (Kind))
            then
               Row_Check (Kind, Row);
            end if;
         end loop;
      end loop;
      Assert (Row_Count (Item) > 1000, "row count");
      Rust_Tests;
   end Check_Replay;

   --  Rust test derivative_meets_the_derivative_identity (Long_Float).
   procedure Identity is
      package Base is new Ricemath_Orthopoly (Long_Float);
      package P is new Ricemath_Orthopoly_Legendre (Base);
   begin
      for N in 1 .. 59 loop
         for I in 0 .. 40 loop
            declare
               X   : constant Long_Float := -1.0 + Long_Float (I) / 20.0;
               V   : constant Base.Derivative_Result :=
                 P.Legendre_P_With_Derivative (N, X);
               Q   : constant Long_Float := P.Legendre_P (N - 1, X).Value;
               Lhs : constant Long_Float := (1.0 - X * X) * V.Derivative;
               Rhs : constant Long_Float :=
                 Long_Float (N) * (Q - X * V.Value);
               Tol : constant Long_Float :=
                 64.0
                 * (Long_Float (N) + 1.0)
                 * Long_Float'Model_Epsilon
                 * (1.0 + abs V.Derivative);
            begin
               Assert (abs (Lhs - Rhs) <= Tol, "identity");
            end;
         end loop;
      end loop;
   end Identity;

   procedure Replay_F64 is new Check_Replay (Long_Float, "");
   procedure Replay_F32 is new Check_Replay (Float, "_f32");

   procedure Replay (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Replay_F64;
      Replay_F32;
      Identity;
   end Replay;
end Laguerre_Legendre_Tests;
