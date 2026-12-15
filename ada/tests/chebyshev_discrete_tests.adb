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
      use type Base.Real_Array;
      Item   : constant Table :=
        Read ("tests/fixtures/eval" & Suffix & ".tsv");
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
         N     : constant Natural := Natural (Num (Row, "n"));
         X     : constant Real := To_Real (Num (Row, "x"));
         Bound : constant Long_Float :=
           (if Cell (Item, Row, "error") /= "-"
            then 0.0
            else Num (Row, "k") * Eps * Num (Row, "mag"));
         V     : constant Base.Value_Result :=
           (if U then C.Chebyshev_U (N, X) else C.Chebyshev_T (N, X));
         D     : constant Base.Derivative_Result :=
           (if U
            then C.Chebyshev_U_With_Derivative (N, X)
            else C.Chebyshev_T_With_Derivative (N, X));
         Name  : constant String := Cell (Item, Row, "error");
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
         if Cell (Item, Row, "parity") = "sym"
           and then abs Num (Row, "o") <= 1.0E300
         then
            declare
               P    : constant Base.Value_Result :=
                 (if U then C.Chebyshev_U (N, -X) else C.Chebyshev_T (N, -X));
               Sign : constant Long_Float :=
                 (if N mod 2 = 0 then 1.0 else -1.0);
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
      Assert (Count > 400, "row count" & Natural'Image (Count));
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
      Assert (Base.Text (Failed) = "slice out is empty", "text");
      C.Chebyshev_T_All (0.5, Values (0 .. 3), Failed);
      Assert (Values (0 .. 3) = [1.0, 0.5, -0.5, -1.0], "doc example");
      Assert (C.Chebyshev_T_With_Derivative (3, 1.0).Derivative = 9.0, "T'");
      Assert (C.Chebyshev_T (2000, 3.0).Value = F.Infinity, "overflow");
      Assert (C.Chebyshev_T (2001, -3.0).Value = -F.Infinity, "sign");
   end Check_Chebyshev;

   package Row_Maps is new
     Ada.Containers.Indefinite_Hashed_Maps
       (String,
        Positive,
        Ada.Strings.Hash,
        "=");

   generic
      type Real is digits <>;
      Suffix : String;
   procedure Check_Discrete;

   procedure Check_Discrete is
      package Base is new Ricemath_Orthopoly (Real);
      package D is new Ricemath_Orthopoly_Discrete (Base);
      package R is new Fixture_Replay (Real);
      Item   : constant Table :=
        Read ("tests/fixtures/discrete" & Suffix & ".tsv");
      Rules  : constant Table := Read ("tests/fixtures/gauss.tsv");
      Starts : Row_Maps.Map;
      Alpha  : Base.Real_Array (0 .. 31);
      Beta   : Base.Real_Array (0 .. 31);
      Work   : Base.Real_Array (0 .. 63);
      Count  : Natural := 0;
      Failed : Base.Error;

      function Key (T : Table; Row : Positive) return String
      is (Cell (T, Row, "rule")
          & ":"
          & Cell (T, Row, "a")
          & ":"
          & Cell (T, Row, "b")
          & ":"
          & Cell (T, Row, "n"));
   begin
      for Row in 1 .. Row_Count (Rules) loop
         if Cell (Rules, Row, "i") = "0" then
            Starts.Insert (Key (Rules, Row), Row);
         end if;
      end loop;
      --  Given each discrete row, when its method runs on the oracle rule,
      --  then the coefficient is within the tolerance of the row.
      for Method in 1 .. 2 loop
         for Row in 1 .. Row_Count (Item) loop
            if Cell (Item, Row, "method")
              = (if Method = 1 then "stieltjes" else "lanczos")
            then
               Count := Count + 1;
               if Cell (Item, Row, "k") = "0" then
                  declare
                     N     : constant Natural :=
                       Natural (Numeric_Field (Item, Row, "n"));
                     First : constant Positive := Starts (Key (Item, Row));
                     X, W  : Base.Real_Array (0 .. N - 1);
                  begin
                     for I in 0 .. N - 1 loop
                        X (I) := Real (Numeric_Field (Rules, First + I, "x"));
                        W (I) := Real (Numeric_Field (Rules, First + I, "w"));
                     end loop;
                     if Method = 1 then
                        D.Stieltjes
                          (X,
                           W,
                           Alpha (0 .. N - 1),
                           Beta (0 .. N - 1),
                           Work (0 .. 2 * N - 1),
                           Failed);
                     else
                        D.Lanczos
                          (X,
                           W,
                           Alpha (0 .. N - 1),
                           Beta (0 .. N - 1),
                           Work (0 .. 2 * N - 1),
                           Failed);
                     end if;
                     Assert
                       (Failed.Kind = Ricemath_Orthopoly_Errors.Okay,
                        "method failed");
                  end;
               end if;
               declare
                  K : constant Natural :=
                    Natural (Numeric_Field (Item, Row, "k"));
               begin
                  Assert
                    (R.Check_Row
                       (Item, Row, Alpha (K), "alpha", "scale", "k_tol"),
                     "alpha" & Natural'Image (Row));
                  Assert
                    (R.Check_Row
                       (Item, Row, Beta (K), "beta", "beta", "k_tol"),
                     "beta" & Natural'Image (Row));
               end;
            end if;
         end loop;
      end loop;
      Assert (Count = 2600, "row count");
      --  Given faults together, when run, then the first error in order wins.
      declare
         Nodes : constant Base.Real_Array := [-1.0, 1.0];
         Wts   : constant Base.Real_Array := [1.0, 3.0];
         One   : Base.Real_Array (0 .. 0);
         A     : Base.Real_Array (0 .. 1) := [7.0, 7.0];
         B     : Base.Real_Array (0 .. 1) := [7.0, 7.0];
         Short : Base.Real_Array (0 .. 1);
         Four  : Base.Real_Array (0 .. 3) := [others => 7.0];
         Empty : Base.Real_Array (0 .. -1);
      begin
         D.Stieltjes (Empty, Empty, A, B, Four, Failed);
         Assert (Failed.Name = "nodes", "empty nodes");
         D.Lanczos (Nodes, Empty, A, B, Four, Failed);
         Assert (Failed.Name = "weights", "weights length");
         D.Lanczos (Nodes, Wts, A, One, Four, Failed);
         Assert (Failed.Name = "beta", "beta length");
         D.Lanczos (Nodes, Wts, A, B, Short, Failed);
         Assert (Failed.Name = "work", "work length");
         D.Stieltjes ([1.0, 1.0], [0.0, 1.0], A, B, Four, Failed);
         Assert (Failed.Name = "weights", "weights value");
         D.Stieltjes ([Base.Infinity, 1.0], Wts, A, B, Four, Failed);
         Assert (Failed.Name = "nodes", "nodes value");
         Assert
           ((for all V of A => V = 7.0)
            and (for all V of B => V = 7.0)
            and (for all V of Four => V = 7.0),
            "untouched");
         D.Stieltjes ([0.0, 0.0], [1.0, 1.0], A, B, Four, Failed);
         Assert
           (Failed.Kind = Ricemath_Orthopoly_Errors.No_Convergence,
            "breakdown");
      end;
   end Check_Discrete;

   procedure Chebyshev_F32 is new Check_Chebyshev (Float, "_f32");
   procedure Chebyshev_F64 is new Check_Chebyshev (Long_Float, "");
   procedure Discrete_F32 is new Check_Discrete (Float, "_f32");
   procedure Discrete_F64 is new Check_Discrete (Long_Float, "");

   procedure Chebyshev (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Chebyshev_F64;
      Chebyshev_F32;
   end Chebyshev;

   procedure Discrete (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Discrete_F64;
      Discrete_F32;
   end Discrete;
end Chebyshev_Discrete_Tests;
