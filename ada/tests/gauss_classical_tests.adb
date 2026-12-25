with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Fixture_Replay;
with Ricemath_Orthopoly;
with Ricemath_Orthopoly_Errors;
with Ricemath_Orthopoly_Floats;
with Ricemath_Orthopoly_Gauss_Classical;
with Ricemath_Orthopoly_Gauss_Lobatto;

package body Gauss_Classical_Tests is
   use type Ricemath_Orthopoly_Errors.Status_Kind;

   generic
      type Real is digits <>;
      Suffix : String;
   procedure Check_Rules;

   procedure Check_Rules is
      package Base is new Ricemath_Orthopoly (Real);
      package C is new Ricemath_Orthopoly_Gauss_Classical (Base);
      package L is new Ricemath_Orthopoly_Gauss_Lobatto (Base);
      package R is new Fixture_Replay (Real);
      package F is new Ricemath_Orthopoly_Floats (Real);
      use type Base.Real_Array;
      Item   : constant Table :=
        Read ("tests/fixtures/gauss" & Suffix & ".tsv");
      Nodes  : Base.Real_Array (0 .. 63);
      Wts    : Base.Real_Array (0 .. 63);
      Work   : Base.Real_Array (0 .. 63);
      Failed : Base.Error;
      Count  : array (1 .. 8) of Natural := [others => 0];

      --  Which of the eight rules a fixture rule name is; 0 for others.
      function Which (Rule : String) return Natural
      is (if Rule = "gauss_hermite"
          then 1
          elsif Rule = "gauss_hermite_e"
          then 2
          elsif Rule = "gauss_laguerre"
          then 3
          elsif Rule = "gauss_gen_laguerre"
          then 4
          elsif Rule = "gauss_gegenbauer"
          then 5
          elsif Rule = "gauss_jacobi"
          then 6
          elsif Rule = "gauss_lobatto_legendre"
          then 7
          elsif Rule = "gauss_radau_legendre"
          then 8
          else 0);

      procedure Run (Kind : Positive; Row : Positive; N : Positive);
      procedure Run (Kind : Positive; Row : Positive; N : Positive) is
         A : Real := 0.0;
         B : Real := 0.0;
      begin
         if Kind in 4 .. 6 then
            A := Real (Numeric_Field (Item, Row, "a"));
         end if;
         if Kind = 6 then
            B := Real (Numeric_Field (Item, Row, "b"));
         end if;
         case Kind is
            when 1      =>
               C.Gauss_Hermite
                 (Nodes (0 .. N - 1),
                  Wts (0 .. N - 1),
                  Work (0 .. N - 1),
                  Failed);

            when 2      =>
               C.Gauss_Hermite_E
                 (Nodes (0 .. N - 1),
                  Wts (0 .. N - 1),
                  Work (0 .. N - 1),
                  Failed);

            when 3      =>
               C.Gauss_Laguerre
                 (Nodes (0 .. N - 1),
                  Wts (0 .. N - 1),
                  Work (0 .. N - 1),
                  Failed);

            when 4      =>
               C.Gauss_Gen_Laguerre
                 (A,
                  Nodes (0 .. N - 1),
                  Wts (0 .. N - 1),
                  Work (0 .. N - 1),
                  Failed);

            when 5      =>
               C.Gauss_Gegenbauer
                 (A,
                  Nodes (0 .. N - 1),
                  Wts (0 .. N - 1),
                  Work (0 .. N - 1),
                  Failed);

            when 6      =>
               C.Gauss_Jacobi
                 (A,
                  B,
                  Nodes (0 .. N - 1),
                  Wts (0 .. N - 1),
                  Work (0 .. N - 1),
                  Failed);

            when 7      =>
               L.Gauss_Lobatto_Legendre
                 (Nodes (0 .. N - 1), Wts (0 .. N - 1), Failed);

            when others =>
               L.Gauss_Radau_Legendre
                 (Nodes (0 .. N - 1), Wts (0 .. N - 1), Failed);
         end case;
      end Run;

      --  An invalid call: the error kind is as given and nothing changes.
      procedure Expect_Invalid (Name : String);
      procedure Expect_Invalid (Name : String) is
      begin
         Assert
           (Failed.Kind = Ricemath_Orthopoly_Errors.Invalid_Input
            and then Nodes (0 .. 1) = [7.0, 7.0]
            and then Wts (0 .. 1) = [8.0, 8.0]
            and then Work (0 .. 1) = [9.0, 9.0],
            "invalid " & Name);
      end Expect_Invalid;

      procedure Reset;
      procedure Reset is
      begin
         Nodes (0 .. 1) := [7.0, 7.0];
         Wts (0 .. 1) := [8.0, 8.0];
         Work (0 .. 1) := [9.0, 9.0];
      end Reset;
   begin
      --  Given the fixture rows of the eight rules, when replayed, then
      --  every node and weight passes.
      for Row in 1 .. Row_Count (Item) loop
         declare
            Kind : constant Natural := Which (Field (Item, Row, "rule"));
         begin
            if Kind /= 0 then
               declare
                  N : constant Positive :=
                    Positive (Numeric_Field (Item, Row, "n"));
                  I : constant Natural :=
                    Natural (Numeric_Field (Item, Row, "i"));
               begin
                  Run (Kind, Row, N);
                  Assert
                    (Failed.Kind = Ricemath_Orthopoly_Errors.Okay,
                     "rule" & Natural'Image (Kind));
                  Assert
                    (R.Check_Row (Item, Row, Nodes (I), "x", "s", "kx"),
                     "node" & Natural'Image (Kind));
                  Assert
                    (R.Check_Row (Item, Row, Wts (I), "w", "w", "kw"),
                     "weight" & Natural'Image (Kind));
                  Count (Kind) := Count (Kind) + 1;
               end;
            end if;
         end;
      end loop;
      for Kind in Count'Range loop
         Assert (Count (Kind) > 50, "row count" & Natural'Image (Kind));
      end loop;
      --  Given a parameter out of its domain, when a rule runs, then it
      --  gives Invalid_Input and changes no array.
      Reset;
      C.Gauss_Gen_Laguerre
        (-1.0, Nodes (0 .. 1), Wts (0 .. 1), Work (0 .. 1), Failed);
      Expect_Invalid ("gen_laguerre");
      C.Gauss_Gen_Laguerre
        (F.NaN, Nodes (0 .. 1), Wts (0 .. 1), Work (0 .. 1), Failed);
      Expect_Invalid ("gen_laguerre nan");
      C.Gauss_Gegenbauer
        (0.0, Nodes (0 .. 1), Wts (0 .. 1), Work (0 .. 1), Failed);
      Expect_Invalid ("gegenbauer zero");
      C.Gauss_Gegenbauer
        (-0.5, Nodes (0 .. 1), Wts (0 .. 1), Work (0 .. 1), Failed);
      Expect_Invalid ("gegenbauer bound");
      C.Gauss_Jacobi
        (0.0, -1.0, Nodes (0 .. 1), Wts (0 .. 1), Work (0 .. 1), Failed);
      Expect_Invalid ("jacobi");
      --  Given one node, when Lobatto runs, then it names the nodes.
      L.Gauss_Lobatto_Legendre (Nodes (0 .. 0), Wts (0 .. 0), Failed);
      Assert
        (Failed.Kind = Ricemath_Orthopoly_Errors.Invalid_Input
         and then Failed.Name = "nodes",
         "lobatto one node");
      --  Given one node, when Radau runs, then it is valid.
      L.Gauss_Radau_Legendre (Nodes (0 .. 0), Wts (0 .. 0), Failed);
      Assert
        (Failed.Kind = Ricemath_Orthopoly_Errors.Okay
         and then Nodes (0) = -1.0
         and then Wts (0) = 2.0,
         "radau one node");
      --  Given short or empty arrays, when run, then the caller gets the
      --  length error in the order of the Rust checks.
      Reset;
      C.Gauss_Hermite (Nodes (0 .. 1), Wts (0 .. 0), Work (0 .. 1), Failed);
      Assert
        (Failed.Kind = Ricemath_Orthopoly_Errors.Length_Mismatch
         and then Failed.Name = "weights",
         "weights length");
      C.Gauss_Hermite_E (Nodes (0 .. 1), Wts (0 .. 1), Work (0 .. 0), Failed);
      Assert
        (Failed.Kind = Ricemath_Orthopoly_Errors.Length_Mismatch
         and then Failed.Name = "work"
         and then Nodes (0 .. 1) = [7.0, 7.0],
         "work length");
      C.Gauss_Laguerre (Nodes (0 .. -1), Wts (0 .. 0), Work (0 .. 0), Failed);
      Assert
        (Failed.Kind = Ricemath_Orthopoly_Errors.Empty_Slice
         and then Failed.Name = "nodes",
         "empty");
      L.Gauss_Lobatto_Legendre (Nodes (0 .. 1), Wts (0 .. 0), Failed);
      Assert
        (Failed.Kind = Ricemath_Orthopoly_Errors.Length_Mismatch
         and then Failed.Name = "weights",
         "lobatto length");
      L.Gauss_Radau_Legendre (Nodes (0 .. -1), Wts (0 .. 0), Failed);
      Assert
        (Failed.Kind = Ricemath_Orthopoly_Errors.Empty_Slice, "radau empty");
   end Check_Rules;

   procedure Rules_F64 is new Check_Rules (Long_Float, "");
   procedure Rules_F32 is new Check_Rules (Float, "_f32");

   procedure Replay (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Rules_F64;
      Rules_F32;
   end Replay;
end Gauss_Classical_Tests;
