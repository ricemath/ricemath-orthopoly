with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Fixture_Replay;
with Ricemath_Orthopoly;
with Ricemath_Orthopoly_Errors;
with Ricemath_Orthopoly_Floats;
with Ricemath_Orthopoly_Gauss_Legendre;
with Ricemath_Orthopoly_Gauss_Lobatto;

package body Gauss_Legendre_Tests is
   use type Ricemath_Orthopoly_Errors.Status_Kind;
   use type Ricemath_Orthopoly_Errors.Count;

   generic
      type Real is digits <>;
      Suffix : String;
      Expected : Natural;
   procedure Check_Rules;

   procedure Check_Rules is
      package Base is new Ricemath_Orthopoly (Real);
      package G is new Ricemath_Orthopoly_Gauss_Legendre (Base);
      package L is new Ricemath_Orthopoly_Gauss_Lobatto (Base);
      package R is new Fixture_Replay (Real);
      package F is new Ricemath_Orthopoly_Floats (Real);
      use type Base.Real_Array;
      Item   : constant Table :=
        Read ("tests/fixtures/gauss" & Suffix & ".tsv");
      Nodes  : Base.Real_Array (0 .. 63);
      Wts    : Base.Real_Array (0 .. 63);
      Failed : Base.Error;
      Count  : Natural := 0;
      Calls  : Natural;
      Mode   : Natural;
      Root   : Real;
      Seeds  : Base.Real_Array (0 .. 4);

      --  Rust test helper: a Newton step chosen by Mode.
      procedure Step_At (X : Real; Step : out Real; Result : out Base.Error);
      procedure Step_At (X : Real; Step : out Real; Result : out Base.Error) is
      begin
         Calls := Calls + 1;
         Result := (Ricemath_Orthopoly_Errors.Okay, 0, 0, "", "");
         case Mode is
            when 0      =>
               Step := (if X < 1.0 then -0.5 else 0.0);

            when 1      =>
               Step := -1.0;

            when 2      =>
               Step := 1.0;

            when 3      =>
               Step := F.NaN;

            when 4      =>
               Step := F.Infinity;

            when 5      =>
               Step := 2.0 * X;

            when others =>
               Step := 0.0;
         end case;
      end Step_At;

      procedure Row_Check (Row : Positive; Rule : Natural);
      procedure Row_Check (Row : Positive; Rule : Natural) is
         N : constant Natural := Natural (Numeric_Field (Item, Row, "n"));
         I : constant Natural := Natural (Numeric_Field (Item, Row, "i"));
      begin
         case Rule is
            when 0      =>
               G.Gauss_Legendre (Nodes (0 .. N - 1), Wts (0 .. N - 1), Failed);

            when 1      =>
               L.Gauss_Lobatto_Legendre
                 (Nodes (0 .. N - 1), Wts (0 .. N - 1), Failed);

            when others =>
               L.Gauss_Radau_Legendre
                 (Nodes (0 .. N - 1), Wts (0 .. N - 1), Failed);
         end case;
         Assert (Failed.Kind = Ricemath_Orthopoly_Errors.Okay, "rule");
         Assert (R.Check_Row (Item, Row, Nodes (I), "x", "s", "kx"), "node");
         Assert (R.Check_Row (Item, Row, Wts (I), "w", "w", "kw"), "weight");
         Count := Count + 1;
      end Row_Check;

      procedure Newton_Case (Seed : Real; Ok : Boolean; Name : String);
      procedure Newton_Case (Seed : Real; Ok : Boolean; Name : String) is
      begin
         L.Interior_Newton (Seed, "reason", Step_At'Access, Root, Failed);
         Assert (Ok = (Failed.Kind = Ricemath_Orthopoly_Errors.Okay), Name);
         if not Ok then
            Assert
              (Failed.Kind = Ricemath_Orthopoly_Errors.No_Convergence
               and then Failed.Reason = "reason",
               Name & " reason");
         end if;
      end Newton_Case;

      procedure Bad_Inputs (Which : Natural);
      procedure Bad_Inputs (Which : Natural) is
         procedure Run (Nodes, Weights : in out Base.Real_Array);
         procedure Run (Nodes, Weights : in out Base.Real_Array) is
         begin
            case Which is
               when 0      =>
                  G.Gauss_Legendre (Nodes, Weights, Failed);

               when 1      =>
                  L.Gauss_Lobatto_Legendre (Nodes, Weights, Failed);

               when others =>
                  L.Gauss_Radau_Legendre (Nodes, Weights, Failed);
            end case;
         end Run;
      begin
         Nodes (0 .. 1) := [9.0, 9.0];
         Wts (0 .. 0) := [7.0];
         Run (Nodes (0 .. 1), Wts (0 .. 0));
         Assert
           (Failed.Kind = Ricemath_Orthopoly_Errors.Length_Mismatch
            and then Failed.Name = "weights"
            and then Failed.Expected = 2
            and then Failed.Found = 1,
            "mismatch");
         Assert
           (Nodes (0 .. 1) = [9.0, 9.0] and Wts (0 .. 0) = [7.0], "unchanged");
         Run (Nodes (0 .. -1), Wts (0 .. 0));
         Assert
           (Failed.Kind = Ricemath_Orthopoly_Errors.Empty_Slice
            and then Failed.Name = "nodes"
            and then Wts (0) = 7.0,
            "empty");
      end Bad_Inputs;
   begin
      --  Given the fixture rows, when replayed, then every row passes.
      for Row in 1 .. Row_Count (Item) loop
         if Field (Item, Row, "rule") = "gauss_legendre" then
            Row_Check (Row, 0);
         elsif Field (Item, Row, "rule") = "gauss_lobatto_legendre" then
            Row_Check (Row, 1);
         elsif Field (Item, Row, "rule") = "gauss_radau_legendre" then
            Row_Check (Row, 2);
         end if;
      end loop;
      Assert (Count = Expected, "row count" & Natural'Image (Count));
      --  Given the Rust doc example, when ported, then two nodes are
      --  plus and minus 1 / sqrt (3) with weight 1.
      G.Gauss_Legendre (Nodes (0 .. 1), Wts (0 .. 1), Failed);
      Root := 1.0 / F.Sqrt (3.0);
      Assert (abs (Nodes (0) + Root) <= 32.0 * Base.Epsilon, "root 0");
      Assert (abs (Nodes (1) - Root) <= 32.0 * Base.Epsilon, "root 1");
      Assert (abs (Wts (0) - 1.0) <= 32.0 * Base.Epsilon, "weight 0");
      Assert (abs (Wts (1) - 1.0) <= 32.0 * Base.Epsilon, "weight 1");
      G.Gauss_Legendre (Nodes (0 .. 0), Wts (0 .. 0), Failed);
      Assert (Nodes (0) = 0.0 and Wts (0) = 2.0, "one node");
      --  Given bad slices, when run, then errors name the input and the
      --  slices stay unchanged.
      for Which in 0 .. 2 loop
         Bad_Inputs (Which);
      end loop;
      Nodes (0 .. 0) := [9.0];
      Wts (0 .. 0) := [7.0];
      L.Gauss_Lobatto_Legendre (Nodes (0 .. 0), Wts (0 .. 0), Failed);
      Assert
        (Failed.Kind = Ricemath_Orthopoly_Errors.Invalid_Input
         and then Failed.Name = "nodes"
         and then Nodes (0) = 9.0
         and then Wts (0) = 7.0,
         "one Lobatto node");
      --  Given a step that leaves (-1, 1), when solving, then fail at once.
      Calls := 0;
      Mode := 0;
      Newton_Case (0.75, False, "outside");
      Assert (Calls = 1, "one call");
      --  Given a rounded endpoint or nonfinite seed, then no step is done.
      Calls := 0;
      Seeds := [-1.0, 1.0, F.NaN, -F.Infinity, F.Infinity];
      for Seed of Seeds loop
         Newton_Case (Seed, False, "seed");
      end loop;
      Assert (Calls = 0, "no evaluation");
      --  Given a valid seed, when the next iterate leaves, then fail.
      for M in 1 .. 4 loop
         Mode := M;
         Newton_Case (0.0, False, "invalid step");
      end loop;
      --  Given an oscillating step, when 64 steps pass, then fail.
      Calls := 0;
      Mode := 5;
      Newton_Case (0.25, False, "limit");
      Assert (Calls = 64, "64 steps");
      --  Given a stationary root, when solving, then keep its value.
      Mode := 6;
      Newton_Case (0.0, True, "root");
      Assert (Root = 0.0, "root value");
   end Check_Rules;

   procedure Rules_F64 is new Check_Rules (Long_Float, "", 465);
   procedure Rules_F32 is new Check_Rules (Float, "_f32", 219);

   procedure Replay (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Rules_F64;
      Rules_F32;
   end Replay;
end Gauss_Legendre_Tests;
