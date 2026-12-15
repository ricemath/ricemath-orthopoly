with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Fixture_Replay;
with Ricemath_Orthopoly;
with Ricemath_Orthopoly_Errors;
with Ricemath_Orthopoly_Gauss_Chebyshev;

package body Gauss_Chebyshev_Tests is
   use type Ricemath_Orthopoly_Errors.Status_Kind;

   generic
      type Real is digits <>;
      Suffix : String;
      Expected : Natural;
   procedure Check_Rules;

   procedure Check_Rules is
      package Base is new Ricemath_Orthopoly (Real);
      package G is new Ricemath_Orthopoly_Gauss_Chebyshev (Base);
      package R is new Fixture_Replay (Real);
      use type Base.Real_Array;
      Item   : constant Table :=
        Read ("tests/fixtures/gauss" & Suffix & ".tsv");
      Nodes  : Base.Real_Array (0 .. 63);
      Wts    : Base.Real_Array (0 .. 63);
      Failed : Base.Error;
      Count  : Natural := 0;

      procedure Row_Check (Row : Positive; U : Boolean);
      procedure Row_Check (Row : Positive; U : Boolean) is
         N : constant Natural := Natural (Numeric_Field (Item, Row, "n"));
         I : constant Natural := Natural (Numeric_Field (Item, Row, "i"));
      begin
         if U then
            G.Gauss_Chebyshev_U (Nodes (0 .. N - 1), Wts (0 .. N - 1), Failed);
         else
            G.Gauss_Chebyshev_T (Nodes (0 .. N - 1), Wts (0 .. N - 1), Failed);
         end if;
         Assert (Failed.Kind = Ricemath_Orthopoly_Errors.Okay, "rule");
         Assert (R.Check_Row (Item, Row, Nodes (I), "x", "s", "kx"), "node");
         Assert (R.Check_Row (Item, Row, Wts (I), "w", "w", "kw"), "weight");
         Count := Count + 1;
      end Row_Check;
   begin
      --  Given the fixture rows, when replayed, then every row passes.
      for Row in 1 .. Row_Count (Item) loop
         if Field (Item, Row, "rule") = "gauss_chebyshev_t" then
            Row_Check (Row, False);
         elsif Field (Item, Row, "rule") = "gauss_chebyshev_u" then
            Row_Check (Row, True);
         end if;
      end loop;
      Assert (Count = Expected, "row count" & Natural'Image (Count));
      --  Given the Rust doc examples, when ported, then values agree.
      G.Gauss_Chebyshev_T (Nodes (0 .. 1), Wts (0 .. 1), Failed);
      Assert (Wts (0 .. 1) = [Base.Pi / 2.0, Base.Pi / 2.0], "T weights");
      Assert (Nodes (0) = -Nodes (1), "T symmetric");
      G.Gauss_Chebyshev_U (Nodes (0 .. 1), Wts (0 .. 1), Failed);
      Assert (abs (Nodes (1) - 0.5) <= 32.0 * Base.Epsilon * 0.5, "U node");
      --  Given a bad call, when run, then the error names the input and
      --  the slices stay unchanged.
      Nodes (0 .. 2) := [7.0, 7.0, 7.0];
      Wts (0 .. 1) := [7.0, 7.0];
      G.Gauss_Chebyshev_T (Nodes (0 .. 2), Wts (0 .. 1), Failed);
      Assert
        (Failed.Kind = Ricemath_Orthopoly_Errors.Length_Mismatch
         and then Failed.Name = "weights",
         "mismatch");
      G.Gauss_Chebyshev_U (Nodes (0 .. 2), Wts (0 .. 1), Failed);
      Assert (Failed.Name = "weights", "mismatch u");
      G.Gauss_Chebyshev_U (Nodes (0 .. -1), Wts (0 .. -1), Failed);
      Assert
        (Failed.Kind = Ricemath_Orthopoly_Errors.Empty_Slice
         and then Failed.Name = "nodes",
         "empty");
      Assert
        ((for all V of Nodes (0 .. 2) => V = 7.0)
         and (for all V of Wts (0 .. 1) => V = 7.0),
         "untouched");
   end Check_Rules;

   procedure Rules_F64 is new Check_Rules (Long_Float, "", 302);
   procedure Rules_F32 is new Check_Rules (Float, "_f32", 138);

   procedure Replay (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Rules_F64;
      Rules_F32;
   end Replay;
end Gauss_Chebyshev_Tests;
