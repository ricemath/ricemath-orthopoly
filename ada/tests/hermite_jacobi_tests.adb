with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Fixture_Replay;
with Ricemath_Orthopoly;
with Ricemath_Orthopoly_Errors;
with Ricemath_Orthopoly_Floats;
with Ricemath_Orthopoly_Hermite;
with Ricemath_Orthopoly_Jacobi;

package body Hermite_Jacobi_Tests is
   use type Ricemath_Orthopoly_Errors.Status_Kind;

   function Cell (Item : Table; Row : Positive; Name : String) return String
   renames Fixture_Reader.Field;

   type Function_Kind is (Hermite_H, Hermite_He, Jacobi_P);

   function Fixture_Name (Kind : Function_Kind) return String
   is (case Kind is
         when Hermite_H  => "hermite_h",
         when Hermite_He => "hermite_he",
         when Jacobi_P   => "jacobi_p");

   generic
      type Real is digits <>;
      Suffix : String;
   procedure Check_Replay;

   procedure Check_Replay is
      package Base is new Ricemath_Orthopoly (Real);
      package H is new Ricemath_Orthopoly_Hermite (Base);
      package J is new Ricemath_Orthopoly_Jacobi (Base);
      package F is new Ricemath_Orthopoly_Floats (Real);
      package R is new Fixture_Replay (Real);
      use type Base.Real_Array;
      Item   : constant Table :=
        Read ("tests/fixtures/eval" & Suffix & ".tsv");
      Values : Base.Real_Array (0 .. 127);
      Failed : Base.Error;
      Count  : Natural := 0;

      function To_Real (Row : Positive; Name : String) return Real;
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
        (Kind : Function_Kind; N : Natural; A, B, X : Real)
         return Base.Value_Result
      is (case Kind is
            when Hermite_H  => H.Hermite_H (N, X),
            when Hermite_He => H.Hermite_He (N, X),
            when Jacobi_P   => J.Jacobi_P (N, A, B, X));

      function Slope
        (Kind : Function_Kind; N : Natural; A, B, X : Real)
         return Base.Derivative_Result
      is (case Kind is
            when Hermite_H  => H.Hermite_H_With_Derivative (N, X),
            when Hermite_He => H.Hermite_He_With_Derivative (N, X),
            when Jacobi_P   => J.Jacobi_P_With_Derivative (N, A, B, X));

      procedure Fill
        (Kind : Function_Kind;
         A, B, X : Real;
         Last : Natural);
      procedure Fill
        (Kind : Function_Kind;
         A, B, X : Real;
         Last : Natural) is
      begin
         case Kind is
            when Hermite_H  =>
               H.Hermite_H_All (X, Values (0 .. Last), Failed);

            when Hermite_He =>
               H.Hermite_He_All (X, Values (0 .. Last), Failed);

            when Jacobi_P   =>
               J.Jacobi_P_All (A, B, X, Values (0 .. Last), Failed);
         end case;
      end Fill;

      procedure Row_Check (Kind : Function_Kind; Row : Positive);
      procedure Row_Check (Kind : Function_Kind; Row : Positive) is
         N    : constant Natural := Natural (Numeric_Field (Item, Row, "n"));
         A    : constant Real :=
           (if Kind = Jacobi_P then To_Real (Row, "a") else 0.0);
         B    : constant Real :=
           (if Kind = Jacobi_P then To_Real (Row, "b") else 0.0);
         X    : constant Real := To_Real (Row, "x");
         V    : constant Base.Value_Result := Value (Kind, N, A, B, X);
         D    : constant Base.Derivative_Result := Slope (Kind, N, A, B, X);
         Name : constant String := Cell (Item, Row, "error");
      begin
         --  Given an error row, when run, then the error names the input.
         if Name /= "-" then
            Assert (not V.Success and not D.Success, "error row " & Name);
            Assert (V.Failure.Name = Name, "error name " & Name);
            Assert (D.Failure.Name = Name, "error name " & Name);
            return;
         end if;
         Count := Count + 1;
         Assert (V.Success and D.Success, "success row");
         Assert (R.Check_Row (Item, Row, V.Value, "o", "mag", "k"), "value");
         Assert (R.Check_Row (Item, Row, D.Value, "o", "mag", "k"), "pair");
         Assert
           (R.Check_Row (Item, Row, D.Derivative, "d", "dmag", "k"), "slope");
         if N < Values'Length then
            Fill (Kind, A, B, X, N);
            Assert (Failed.Kind = Ricemath_Orthopoly_Errors.Okay, "all");
            Assert
              (R.Check_Row (Item, Row, Values (N), "o", "mag", "k"), "fill");
         end if;
      end Row_Check;

      procedure Check_Order_And_Unchanged (Kind : Function_Kind);
      procedure Check_Order_And_Unchanged (Kind : Function_Kind) is
         Bad_Order : constant Natural := Base.Max_Order + 1;
      begin
         --  Given an order above the limit, when run, then n is named first.
         Assert
           (Value (Kind, Bad_Order, -2.0, F.NaN, F.NaN).Failure.Name = "n",
            "order first");
         Assert
           (Slope (Kind, Bad_Order, -2.0, F.NaN, F.NaN).Failure.Name = "n",
            "order first, slope");
         Values (0 .. 2) := [7.0, 7.0, 7.0];
         case Kind is
            when Hermite_H  =>
               H.Hermite_H_All (F.Infinity, Values (0 .. 2), Failed);

            when Hermite_He =>
               H.Hermite_He_All (F.Infinity, Values (0 .. 2), Failed);

            when Jacobi_P   =>
               J.Jacobi_P_All (0.0, 0.0, F.Infinity, Values (0 .. 2), Failed);
         end case;
         --  Given a bad x, when run, then errors name x and leave out alone.
         Assert (Failed.Name = "x", "bad x");
         Assert (Values (0 .. 2) = [7.0, 7.0, 7.0], "unchanged");
      end Check_Order_And_Unchanged;
   begin
      --  Given the fixture rows, when replayed, then every row passes.
      for Kind in Function_Kind loop
         for Row in 1 .. Row_Count (Item) loop
            if Cell (Item, Row, "function") = Fixture_Name (Kind) then
               Row_Check (Kind, Row);
            end if;
         end loop;
      end loop;
      Assert (Count > 1000, "row count" & Natural'Image (Count));
      for Kind in Function_Kind loop
         Check_Order_And_Unchanged (Kind);
      end loop;
      --  Given an empty slice and a NaN, when run, then the slice is named.
      H.Hermite_H_All (F.NaN, Values (1 .. 0), Failed);
      Assert (Failed.Kind = Ricemath_Orthopoly_Errors.Empty_Slice, "H empty");
      H.Hermite_He_All (F.NaN, Values (1 .. 0), Failed);
      Assert (Failed.Name = "out", "He empty");
      --  Given the Rust doc examples, when ported, then values agree.
      Assert (H.Hermite_H (2, 1.0).Value = 2.0, "H2");
      Assert (H.Hermite_H_With_Derivative (2, 1.0).Derivative = 8.0, "H2'");
      Assert (H.Hermite_He (2, 1.0).Value = 0.0, "He2");
      Assert (H.Hermite_He_With_Derivative (2, 1.0).Derivative = 2.0, "He2'");
      H.Hermite_H_All (1.0, Values (0 .. 2), Failed);
      Assert (Values (0 .. 2) = [1.0, 2.0, 2.0], "H all");
      H.Hermite_He_All (1.0, Values (0 .. 2), Failed);
      Assert (Values (0 .. 2) = [1.0, 1.0, 0.0], "He all");
      Assert (J.Jacobi_P (1, 0.0, 0.0, 1.0).Value = 1.0, "P1");
      Assert
        (J.Jacobi_P_With_Derivative (1, 0.0, 0.0, 1.0).Derivative = 1.0,
         "P1'");
      J.Jacobi_P_All (0.0, 1.0, 0.0, Values (0 .. 1), Failed);
      Assert (Values (0 .. 1) = [1.0, 1.0], "P all");
      --  Given bad parameters, when run, then errors follow the Rust order.
      Assert (J.Jacobi_P (1, -1.0, F.NaN, F.NaN).Failure.Name = "alpha", "a");
      Assert (J.Jacobi_P (1, 0.0, -1.0, F.NaN).Failure.Name = "beta", "b");
      Assert (J.Jacobi_P (1, 0.0, 0.0, F.NaN).Failure.Name = "x", "x");
      Assert
        (not J.Jacobi_P (1, F.Infinity, 0.0, 0.0).Success, "infinite alpha");
      Values (0 .. 1) := [7.0, 7.0];
      J.Jacobi_P_All (0.0, -1.0, 0.5, Values (0 .. 1), Failed);
      Assert (Failed.Name = "beta" and Values (0 .. 1) = [7.0, 7.0], "all");
      J.Jacobi_P_All (0.0, 0.0, 0.5, Values (1 .. 0), Failed);
      Assert
        (Failed.Kind = Ricemath_Orthopoly_Errors.Empty_Slice
         and then Failed.Name = "out",
         "empty");
   end Check_Replay;

   procedure Replay_F64 is new Check_Replay (Long_Float, "");
   procedure Replay_F32 is new Check_Replay (Float, "_f32");

   procedure Replay (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Replay_F64;
      Replay_F32;
   end Replay;
end Hermite_Jacobi_Tests;
