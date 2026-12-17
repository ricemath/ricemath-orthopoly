with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Fixture_Replay;
with Ricemath_Orthopoly;
with Ricemath_Orthopoly_Errors;
with Ricemath_Orthopoly_Floats;
with Ricemath_Orthopoly_Gegenbauer;
with Ricemath_Orthopoly_Golub_Welsch;

package body Gegenbauer_Golub_Tests is
   use type Ricemath_Orthopoly_Errors.Status_Kind;

   function Cell (Item : Table; Row : Positive; Name : String) return String
   renames Fixture_Reader.Field;

   generic
      type Real is digits <>;
      Suffix : String;
   procedure Check_Gegenbauer;

   procedure Check_Gegenbauer is
      package Base is new Ricemath_Orthopoly (Real);
      package G is new Ricemath_Orthopoly_Gegenbauer (Base);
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

      procedure Row_Check (Row : Positive);
      procedure Row_Check (Row : Positive) is
         N      : constant Natural := Natural (Numeric_Field (Item, Row, "n"));
         Lambda : constant Real := To_Real (Row, "a");
         X      : constant Real := To_Real (Row, "x");
         V      : constant Base.Value_Result := G.Gegenbauer_C (N, Lambda, X);
         D      : constant Base.Derivative_Result :=
           G.Gegenbauer_C_With_Derivative (N, Lambda, X);
         Name   : constant String := Cell (Item, Row, "error");
      begin
         --  Given an error row, when run, then the error names the input.
         if Name /= "-" then
            Assert (not V.Success and not D.Success, "error row " & Name);
            Assert (V.Failure.Name = Name, "error name " & Name);
            return;
         end if;
         Count := Count + 1;
         Assert (V.Success and D.Success, "success row");
         Assert (R.Check_Row (Item, Row, V.Value, "o", "mag", "k"), "value");
         Assert (R.Check_Row (Item, Row, D.Value, "o", "mag", "k"), "pair");
         Assert
           (R.Check_Row (Item, Row, D.Derivative, "d", "dmag", "k"), "slope");
         if N < Values'Length then
            G.Gegenbauer_C_All (Lambda, X, Values (0 .. N), Failed);
            Assert (Failed.Kind = Ricemath_Orthopoly_Errors.Okay, "all");
            Assert
              (R.Check_Row (Item, Row, Values (N), "o", "mag", "k"), "fill");
         end if;
      end Row_Check;
   begin
      --  Given the fixture rows, when replayed, then every row passes.
      for Row in 1 .. Row_Count (Item) loop
         if Cell (Item, Row, "function") = "gegenbauer_c" then
            Row_Check (Row);
         end if;
      end loop;
      Assert (Count > 800, "row count" & Natural'Image (Count));
      --  Given the Rust doc examples, when ported, then values agree.
      Assert (G.Gegenbauer_C (1, 1.0, 1.0).Value = 2.0, "C1");
      Assert
        (G.Gegenbauer_C_With_Derivative (1, 1.0, 1.0).Derivative = 2.0,
         "slope");
      G.Gegenbauer_C_All (1.0, 1.0, Values (0 .. 1), Failed);
      Assert (Values (0 .. 1) = [1.0, 2.0], "all");
      --  Given bad inputs, when run, then errors follow the Rust order.
      Assert
        (G.Gegenbauer_C (Base.Max_Order + 1, 0.0, F.NaN).Failure.Name = "n",
         "order first");
      Assert
        (G.Gegenbauer_C (1, 0.0, F.NaN).Failure.Name = "lambda",
         "lambda before x");
      Assert (G.Gegenbauer_C (1, 1.0, F.NaN).Failure.Name = "x", "x");
      Values (0 .. 1) := [7.0, 7.0];
      G.Gegenbauer_C_All (0.0, 0.5, Values (0 .. 1), Failed);
      Assert (Failed.Name = "lambda" and Values (0 .. 1) = [7.0, 7.0], "all");
      G.Gegenbauer_C_All (1.0, 0.5, Values (1 .. 0), Failed);
      Assert
        (Failed.Kind = Ricemath_Orthopoly_Errors.Empty_Slice
         and then Failed.Name = "out",
         "empty");
   end Check_Gegenbauer;

   generic
      type Real is digits <>;
      Suffix : String;
   procedure Check_Golub;

   procedure Check_Golub is
      package Base is new Ricemath_Orthopoly (Real);
      package W is new Ricemath_Orthopoly_Golub_Welsch (Base);
      package F is new Ricemath_Orthopoly_Floats (Real);
      package R is new Fixture_Replay (Real);
      use type Base.Real_Array;
      Item   : constant Table :=
        Read ("tests/fixtures/gauss" & Suffix & ".tsv");
      Rec    : constant Table :=
        Read ("tests/fixtures/recurrence" & Suffix & ".tsv");
      Nodes  : Base.Real_Array (0 .. 63);
      Wts    : Base.Real_Array (0 .. 63);
      Work   : Base.Real_Array (0 .. 63);
      Alpha  : Base.Real_Array (0 .. 63);
      Beta   : Base.Real_Array (0 .. 63);
      Failed : Base.Error;
      Count  : Natural := 0;

      function Family (Rule : String) return String
      is (if Rule = "gauss_legendre"
          then "legendre"
          elsif Rule = "gauss_chebyshev_t"
          then "chebyshev_t"
          elsif Rule = "gauss_chebyshev_u"
          then "chebyshev_u"
          elsif Rule = "gauss_gegenbauer"
          then "gegenbauer"
          else "");

      procedure Load (Row : Positive; N : Natural);
      procedure Load (Row : Positive; N : Natural) is
         Found : Natural := 0;
         K     : Natural;
      begin
         for J in 1 .. Row_Count (Rec) loop
            K := Natural (Numeric_Field (Rec, J, "k"));
            if Cell (Rec, J, "family") = Family (Cell (Item, Row, "rule"))
              and then Cell (Rec, J, "a") = Cell (Item, Row, "a")
              and then Cell (Rec, J, "error") = "-"
              and then K < N
            then
               Alpha (K) := Real (Numeric_Field (Rec, J, "alpha"));
               Beta (K) := Real (Numeric_Field (Rec, J, "beta"));
               Found := Found + 1;
            end if;
         end loop;
         Assert (Found = N, "recurrence rows" & Natural'Image (Found));
      end Load;

      procedure Bad_Input (Case_Number : Positive);
      procedure Bad_Input (Case_Number : Positive) is
      begin
         Nodes (0 .. 1) := [7.0, 7.0];
         Wts (0 .. 1) := [8.0, 8.0];
         Work (0 .. 1) := [9.0, 9.0];
         Alpha (0 .. 1) :=
           (case Case_Number is
              when 1      => [0.0, F.NaN],
              when 2      => [F.Infinity, 0.0],
              when others => [0.0, 0.0]);
         Beta (0 .. 1) :=
           (case Case_Number is
              when 1 | 2  => [2.0, 1.0],
              when 3      => [0.0, 1.0],
              when 4      => [2.0, -1.0],
              when 5      => [2.0, F.Infinity],
              when others => [2.0, F.NaN]);
         W.Gauss_From_Recurrence
           (Alpha (0 .. 1),
            Beta (0 .. 1),
            Nodes (0 .. 1),
            Wts (0 .. 1),
            Work (0 .. 1),
            Failed);
         Assert
           (Failed.Kind = Ricemath_Orthopoly_Errors.Invalid_Input
            and then Failed.Name
                     = (if Case_Number <= 2 then "alpha" else "beta")
            and then Nodes (0 .. 1) = [7.0, 7.0]
            and then Wts (0 .. 1) = [8.0, 8.0]
            and then Work (0 .. 1) = [9.0, 9.0],
            "invalid" & Integer'Image (Case_Number));
      end Bad_Input;

      procedure Bad_Length (Case_Number : Positive);
      procedure Bad_Length (Case_Number : Positive) is
      begin
         W.Gauss_From_Recurrence
           (Alpha (0 .. (if Case_Number = 3 then 0 else 1)),
            Beta (0 .. (if Case_Number = 4 then 0 else 1)),
            Nodes (0 .. 1),
            Wts (0 .. (if Case_Number = 1 then 0 else 1)),
            Work (0 .. (if Case_Number = 2 then 0 else 1)),
            Failed);
         Assert
           (Failed.Kind = Ricemath_Orthopoly_Errors.Length_Mismatch
            and then Failed.Name
                     = (case Case_Number is
                          when 1      => "weights",
                          when 2      => "work",
                          when 3      => "alpha",
                          when others => "beta"),
            "length" & Integer'Image (Case_Number));
      end Bad_Length;
   begin
      --  Given the fixture rows of four rules, when replayed through the
      --  recurrence, then every node and weight passes.
      for Row in 1 .. Row_Count (Item) loop
         if Family (Cell (Item, Row, "rule")) /= "" then
            declare
               N : constant Natural :=
                 Natural (Numeric_Field (Item, Row, "n"));
               I : constant Natural :=
                 Natural (Numeric_Field (Item, Row, "i"));
            begin
               Load (Row, N);
               W.Gauss_From_Recurrence
                 (Alpha (0 .. N - 1),
                  Beta (0 .. N - 1),
                  Nodes (0 .. N - 1),
                  Wts (0 .. N - 1),
                  Work (0 .. N - 1),
                  Failed);
               Assert (Failed.Kind = Ricemath_Orthopoly_Errors.Okay, "rule");
               Assert
                 (R.Check_Row (Item, Row, Nodes (I), "x", "s", "kx"), "node");
               Assert
                 (R.Check_Row (Item, Row, Wts (I), "w", "w", "kw"), "weight");
               Count := Count + 1;
            end;
         end if;
      end loop;
      Assert (Count > 300, "row count" & Natural'Image (Count));
      --  Given bad coefficients, when run, then the first bad input is named
      --  and no array changes (Rust test of coefficient checks).
      for Case_Number in 1 .. 6 loop
         Bad_Input (Case_Number);
      end loop;
      --  Given short arrays, when run, then lengths are checked in spec order.
      Alpha (0 .. 1) := [0.0, 0.0];
      Beta (0 .. 1) := [1.0, 1.0];
      for Case_Number in 1 .. 4 loop
         Bad_Length (Case_Number);
      end loop;
      W.Gauss_From_Recurrence
        (Alpha (0 .. -1),
         Beta (0 .. -1),
         Nodes (0 .. -1),
         Wts (0 .. -1),
         Work (0 .. -1),
         Failed);
      Assert
        (Failed.Kind = Ricemath_Orthopoly_Errors.Empty_Slice
         and then Failed.Name = "nodes",
         "empty");
   end Check_Golub;

   procedure Gegenbauer_F64 is new Check_Gegenbauer (Long_Float, "");
   procedure Gegenbauer_F32 is new Check_Gegenbauer (Float, "_f32");
   procedure Golub_F64 is new Check_Golub (Long_Float, "");
   procedure Golub_F32 is new Check_Golub (Float, "_f32");

   procedure Replay (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Gegenbauer_F64;
      Gegenbauer_F32;
      Golub_F64;
      Golub_F32;
   end Replay;
end Gegenbauer_Golub_Tests;
