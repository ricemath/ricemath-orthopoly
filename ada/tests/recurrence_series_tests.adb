with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Fixture_Replay;
with Ricemath_Orthopoly;
with Ricemath_Orthopoly_Errors;
with Ricemath_Orthopoly_Floats;
with Ricemath_Orthopoly_Recurrence;
with Ricemath_Orthopoly_Series;

package body Recurrence_Series_Tests is
   use type Ricemath_Orthopoly_Errors.Status_Kind;

   pragma Style_Checks ("-s");  --  Test helpers have no separate spec.

   generic
      type Real is digits <>;
      Suffix : String;
   procedure Check_Replay;

   procedure Check_Replay is
      package Base is new Ricemath_Orthopoly (Real);
      package Rec is new Ricemath_Orthopoly_Recurrence (Base);
      package Ser is new Ricemath_Orthopoly_Series (Base);
      package F is new Ricemath_Orthopoly_Floats (Real);
      package R is new Fixture_Replay (Real);
      use type Base.Real_Array;
      Table_Item  : constant Table :=
        Read ("tests/fixtures/recurrence" & Suffix & ".tsv");
      Series_Item : constant Table :=
        Read ("tests/fixtures/series" & Suffix & ".tsv");

      function To_Real
        (Item : Table; Row : Positive; Name : String) return Real is
      begin
         return Real (Numeric_Field (Item, Row, Name));
      end To_Real;

      function Family_Of (Row : Positive) return Base.Family is
         Name : constant String := Field (Table_Item, Row, "family");
      begin
         if Name = "legendre" then
            return (Kind => Base.Legendre);
         elsif Name = "chebyshev_t" then
            return (Kind => Base.Chebyshev_T);
         elsif Name = "chebyshev_u" then
            return (Kind => Base.Chebyshev_U);
         elsif Name = "hermite_h" then
            return (Kind => Base.Hermite_H);
         elsif Name = "hermite_he" then
            return (Kind => Base.Hermite_He);
         elsif Name = "laguerre" then
            return (Base.Laguerre, To_Real (Table_Item, Row, "a"));
         elsif Name = "gegenbauer" then
            return (Base.Gegenbauer, To_Real (Table_Item, Row, "a"));
         end if;
         return
           (Base.Jacobi,
            To_Real (Table_Item, Row, "a"),
            To_Real (Table_Item, Row, "b"));
      end Family_Of;

      --  Given a recurrence row, when replayed, then it passes by bound.
      procedure Recurrence_Row (Row : Positive) is
         K    : constant Natural :=
           Natural (Numeric_Field (Table_Item, Row, "k"));
         Item : constant Base.Family := Family_Of (Row);
         Name : constant String := Field (Table_Item, Row, "error");
         V    : constant Rec.Pair_Result :=
           Rec.Recurrence_Coefficients (Item, K);
      begin
         if Name /= "-" then
            Assert (not V.Success, "error " & Name);
            Assert (V.Failure.Name = Name, "name " & Name);
            return;
         end if;
         Assert (V.Success, "success row");
         Assert
           (R.Check_Row (Table_Item, Row, V.Alpha, "alpha", "scale", "k_tol"),
            "alpha");
         Assert
           (R.Check_Row (Table_Item, Row, V.Beta, "beta", "beta", "k_tol"),
            "beta");
      end Recurrence_Row;

      function Coeffs_Of (Row : Positive) return Base.Real_Array is
         Text  : constant String := Field (Series_Item, Row, "coeffs");
         Count : Natural := 1;
      begin
         for C of Text loop
            if C = ',' then
               Count := Count + 1;
            end if;
         end loop;
         declare
            Result : Base.Real_Array (1 .. Count);
            Start  : Positive := Text'First;
            Index  : Positive := 1;
         begin
            for I in Text'Range loop
               if Text (I) = ',' or else I = Text'Last then
                  Result (Index) :=
                    Real
                      (Number
                         (Text
                            (Start .. (if Text (I) = ',' then I - 1 else I))));
                  Index := Index + 1;
                  Start := I + 1;
               end if;
            end loop;
            return Result;
         end;
      end Coeffs_Of;

      --  Given a series row, when replayed, then it passes by bound.
      procedure Series_Row (Row : Positive) is
         Cheb : constant Boolean :=
           Field (Series_Item, Row, "function") = "chebyshev_series";
         C    : constant Base.Real_Array := Coeffs_Of (Row);
         X    : constant Real := To_Real (Series_Item, Row, "x");
         V    : constant Base.Value_Result :=
           (if Cheb
            then Ser.Chebyshev_Series (C, X)
            else Ser.Legendre_Series (C, X));
      begin
         Assert (V.Success, "series success");
         Assert
           (R.Check_Row (Series_Item, Row, V.Value, "o", "mag", "k"), "o");
      end Series_Row;

      --  Rust test validation_order_preserves_output_on_error and examples.
      procedure Rust_Recurrence is
         Bad   : constant Base.Family := (Base.Laguerre, -1.0);
         Empty : Base.Real_Array (1 .. 0);
         A     : Base.Real_Array (0 .. 2) := [7.0, 7.0, 7.0];
         B2    : Base.Real_Array (0 .. 1) := [9.0, 9.0];
         B3    : Base.Real_Array (0 .. 2) := [9.0, 9.0, 9.0];
         Fail  : Base.Error;
         Pair  : Rec.Pair_Result;
         Big   : constant Rec.Pair_Result :=
           Rec.Recurrence_Coefficients (Bad, Base.Max_Order + 1);
      begin
         Assert
           (not Big.Success
            and then Big.Failure.Kind
                     = Ricemath_Orthopoly_Errors.Order_Too_Large
            and then Big.Failure.Name = "k",
            "order first");
         Rec.Recurrence_Table (Bad, Empty, B3, Fail);
         Assert
           (Fail.Kind = Ricemath_Orthopoly_Errors.Empty_Slice
            and Fail.Name = "alpha",
            "empty");
         Rec.Recurrence_Table (Bad, A, B2, Fail);
         Assert
           (Fail.Kind = Ricemath_Orthopoly_Errors.Length_Mismatch
            and Fail.Name = "beta"
            and A = [7.0, 7.0, 7.0]
            and B2 = [9.0, 9.0],
            "mismatch");
         Rec.Recurrence_Table (Bad, A, B3, Fail);
         Assert
           (Fail.Kind = Ricemath_Orthopoly_Errors.Invalid_Input
            and Fail.Name = "alpha"
            and A = [7.0, 7.0, 7.0]
            and B3 = [9.0, 9.0, 9.0],
            "invalid");
         --  Doc example: Laguerre alpha 0, k 2 gives (5, 4).
         Pair := Rec.Recurrence_Coefficients ((Base.Laguerre, 0.0), 2);
         Assert (Pair.Alpha = 5.0 and Pair.Beta = 4.0, "laguerre");
         --  Doc example: Hermite H table of 3.
         Rec.Recurrence_Table ((Kind => Base.Hermite_H), A, B3, Fail);
         Assert (A = [0.0, 0.0, 0.0] and B3 (2) = 1.0, "hermite");
      end Rust_Recurrence;

      --  Rust test series_accept_finite_inputs_and_check_boundaries.
      procedure Rust_Series is
         type Real_Array_Access is access Base.Real_Array;
         Big   : constant Real_Array_Access :=
           new Base.Real_Array'(0 .. Base.Max_Order => 0.0);
         Huge  : constant Real_Array_Access :=
           new Base.Real_Array'(0 .. Base.Max_Order + 1 => 0.0);
         Empty : Base.Real_Array (1 .. 0);
         Bad   : constant Base.Real_Array := [F.Infinity, -F.Infinity, F.NaN];
      begin
         Big (0) := 1.0;
         Huge (0) := 1.0;
         for Cheb in Boolean loop
            declare
               function S
                 (C : Base.Real_Array; X : Real) return Base.Value_Result
               is (if Cheb
                   then Ser.Chebyshev_Series (C, X)
                   else Ser.Legendre_Series (C, X));
            begin
               Assert (S ([1.0], Base.Max).Value = 1.0, "max x");
               Assert (S ([1.0, 1.0], 2.0).Value = 3.0, "two");
               Assert (S ([1.0, 1.0], -2.0).Value = -1.0, "minus two");
               Assert
                 (S (Empty, 0.0).Failure.Kind
                  = Ricemath_Orthopoly_Errors.Empty_Slice
                  and S (Empty, 0.0).Failure.Name = "coeffs",
                  "empty");
               for B of Bad loop
                  Assert (S ([1.0, B], 0.0).Failure.Name = "coeffs", "c");
                  Assert (S ([1.0], B).Failure.Name = "x", "x");
               end loop;
               Assert (S (Big.all, 0.0).Value = 1.0, "max order");
               Assert
                 (S (Huge.all, 0.0).Failure.Kind
                  = Ricemath_Orthopoly_Errors.Order_Too_Large
                  and S (Huge.all, 0.0).Failure.Name = "coeffs",
                  "too large");
            end;
         end loop;
         --  Doc examples: Chebyshev 0.5 and Legendre 1.625 at x = 0.5.
         Assert (Ser.Chebyshev_Series ([1.0, 2.0, 3.0], 0.5).Value = 0.5, "T");
         Assert
           (Ser.Legendre_Series ([1.0, 2.0, 3.0], 0.5).Value = 1.625, "P");
      end Rust_Series;

   begin
      for Row in 1 .. Row_Count (Table_Item) loop
         Recurrence_Row (Row);
      end loop;
      Assert (Row_Count (Table_Item) > 1000, "recurrence rows");
      for Row in 1 .. Row_Count (Series_Item) loop
         Series_Row (Row);
      end loop;
      Assert (Row_Count (Series_Item) = 280, "series rows");
      Rust_Recurrence;
      Rust_Series;
   end Check_Replay;

   procedure Replay_F64 is new Check_Replay (Long_Float, "");
   procedure Replay_F32 is new Check_Replay (Float, "_f32");

   procedure Replay (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Replay_F64;
      Replay_F32;
   end Replay;
end Recurrence_Series_Tests;
