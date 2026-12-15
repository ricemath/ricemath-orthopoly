with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Fixture_Replay;
with Ricemath_Orthopoly;
with Ricemath_Orthopoly_Errors;
with Ricemath_Orthopoly_Floats;
with Ricemath_Orthopoly_Gauss_Legendre;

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
      package R is new Fixture_Replay (Real);
      package F is new Ricemath_Orthopoly_Floats (Real);
      use type Base.Real_Array;
      Item   : constant Table :=
        Read ("tests/fixtures/gauss" & Suffix & ".tsv");
      Nodes  : Base.Real_Array (0 .. 63);
      Wts    : Base.Real_Array (0 .. 63);
      Failed : Base.Error;
      Count  : Natural := 0;
      Root   : Real;
   begin
      --  Given the fixture rows, when replayed, then every row passes.
      for Row in 1 .. Row_Count (Item) loop
         if Field (Item, Row, "rule") = "gauss_legendre" then
            declare
               N : constant Natural :=
                 Natural (Numeric_Field (Item, Row, "n"));
               I : constant Natural :=
                 Natural (Numeric_Field (Item, Row, "i"));
            begin
               G.Gauss_Legendre (Nodes (0 .. N - 1), Wts (0 .. N - 1), Failed);
               Assert (Failed.Kind = Ricemath_Orthopoly_Errors.Okay, "rule");
               Assert
                 (R.Check_Row (Item, Row, Nodes (I), "x", "s", "kx"), "node");
               Assert
                 (R.Check_Row (Item, Row, Wts (I), "w", "w", "kw"), "weight");
               Count := Count + 1;
            end;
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
      G.Gauss_Legendre (Nodes (0 .. 0), Wts (0 .. 0), Failed);
      Assert (Nodes (0) = 0.0 and Wts (0) = 2.0, "one node");
      --  Given bad slices, when run, then errors name the input and the
      --  slices stay unchanged.
      Nodes (0 .. 1) := [9.0, 9.0];
      Wts (0 .. 0) := [7.0];
      G.Gauss_Legendre (Nodes (0 .. 1), Wts (0 .. 0), Failed);
      Assert
        (Failed.Kind = Ricemath_Orthopoly_Errors.Length_Mismatch
         and then Failed.Name = "weights"
         and then Failed.Expected = 2
         and then Failed.Found = 1
         and then Nodes (0 .. 1) = [9.0, 9.0]
         and then Wts (0 .. 0) = [7.0],
         "mismatch");
      G.Gauss_Legendre (Nodes (0 .. -1), Wts (0 .. 0), Failed);
      Assert
        (Failed.Kind = Ricemath_Orthopoly_Errors.Empty_Slice
         and then Failed.Name = "nodes"
         and then Wts (0) = 7.0,
         "empty");
   end Check_Rules;

   procedure Rules_F64 is new Check_Rules (Long_Float, "", 157);
   procedure Rules_F32 is new Check_Rules (Float, "_f32", 75);

   procedure Replay (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Rules_F64;
      Rules_F32;
   end Replay;
end Gauss_Legendre_Tests;
