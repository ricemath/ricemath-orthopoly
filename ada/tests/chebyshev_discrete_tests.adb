with Ada.Containers.Indefinite_Hashed_Maps;
with Ada.Strings.Hash;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Fixture_Replay;
with Ricemath_Orthopoly;
with Ricemath_Orthopoly_Chebyshev;
with Ricemath_Orthopoly_Discrete;
with Ricemath_Orthopoly_Errors;
with Ricemath_Orthopoly_Floats;

package body Chebyshev_Discrete_Tests is
   use type Ricemath_Orthopoly_Errors.Status_Kind;

   function Cell (Item : Table; Row : Positive; Name : String) return String
   renames Fixture_Reader.Field;

   generic
      type Real is digits <>;
      Suffix : String;
   procedure Check_Chebyshev;

   procedure Check_Chebyshev is
      package Base is new Ricemath_Orthopoly (Real);
      package C is new Ricemath_Orthopoly_Chebyshev (Base);
      package F is new Ricemath_Orthopoly_Floats (Real);
      package R is new Fixture_Replay (Real);
      Item   : constant Table := Read ("tests/fixtures/eval" & Suffix & ".tsv");
      Eps    : constant Long_Float := Long_Float (Real'Model_Epsilon);
      Values : Base.Real_Array (0 .. 1023);
      Failed : Base.Error;
      Count  : Natural := 0;

      function Num (Row : Positive; Name : String) return Long_Float
      is (Numeric_Field (Item, Row, Name));

      function To_Real (X : Long_Float) return Real
      is (if X /= X
          then F.NaN
          elsif abs X > Long_Float (Real'Last)
          then (if X < 0.0 then -F.Infinity else F.Infinity)
          else Real (X));

      procedure Row_Check (Row : Positive; U : Boolean);
      procedure Row_Check (Row : Positive; U : Boolean) is
         N      : constant Natural := Natural (Num (Row, "n"));
         X      : constant Real := To_Real (Num (Row, "x"));
         Bound  : constant Long_Float := Num (Row, "k") * Eps * Num (Row, "mag");
         V      : constant Base.Value_Result :=
           (if U then C.Chebyshev_U (N, X) else C.Chebyshev_T (N, X));
         D      : constant Base.Derivative_Result :=
           (if U
            then C.Chebyshev_U_With_Derivative (N, X)
            else C.Chebyshev_T_With_Derivative (N, X));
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
            if U then
               C.Chebyshev_U_All (X, Values (0 .. N), Failed);
            else
               C.Chebyshev_T_All (X, Values (0 .. N), Failed);
            end if;
            Assert (Failed.Kind = Ricemath_Orthopoly_Errors.Okay, "all");
            Assert
              (R.Check_Row (Item, Row, Values (N), "o", "mag", "k"), "fill");
         end if;
         if Cell (Item, Row, "parity") = "sym" and then abs Num (Row, "o") <= 1.0E300 then
            declare
               P : constant Base.Value_Result :=
                 (if U then C.Chebyshev_U (N, -X) else C.Chebyshev_T (N, -X));
               Sign : constant Long_Float := (if N mod 2 = 0 then 1.0 else -1.0);
            begin
               Assert
                 (R.Matches
                    (Long_Float (P.Value), Sign * Num (Row, "o"), 2.0 * Bound),
                  "parity");
            end;
         end if;
      end Row_Check;
   begin
      --  Given the fixture rows, when replayed, then every row passes.
      for Row in 1 .. Row_Count (Item) loop
         if Cell (Item, Row, "function") = "chebyshev_t" then
            Row_Check (Row, False);
         elsif Cell (Item, Row, "function") = "chebyshev_u" then
            Row_Check (Row, True);
         end if;
      end loop;
      Assert (Count = 432, "row count" & Natural'Image (Count));
      --  Given the Rust unit test, when ported, then values and errors agree.
      Assert (C.Chebyshev_T (0, 3.0).Value = 1.0, "T0");
      Assert (C.Chebyshev_U (1, 3.0).Value = 6.0, "U1");
      Assert
        (C.Chebyshev_U (Base.Max_Order + 1, 0.0).Failure.Kind
         = Ricemath_Orthopoly_Errors.Order_Too_Large,
         "order");
      Assert (C.Chebyshev_T (1, -F.Infinity).Failure.Name = "x", "infinite x");
      C.Chebyshev_U_All (0.5, Values (1 .. 0), Failed);
      Assert (Failed.Kind = Ricemath_Orthopoly_Errors.Empty_Slice, "empty");
      Assert (Text (Failed) = "slice out is empty", "text");
      C.Chebyshev_T_All (0.5, Values (0 .. 3), Failed);
      Assert (Values (0 .. 3) = [1.0, 0.5, -0.5, -1.0], "doc example");
      Assert (C.Chebyshev_T_With_Derivative (3, 1.0).Derivative = 9.0, "T'");
      Assert (C.Chebyshev_T (2000, 3.0).Value = F.Infinity, "overflow");
      Assert (C.Chebyshev_T (2001, -3.0).Value = -F.Infinity, "sign");
   end Check_Chebyshev;
end Chebyshev_Discrete_Tests;
