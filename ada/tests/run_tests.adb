with AUnit.Test_Fixtures;

--  Native floating assertions are outside SPARK.

package Crate_Tests
  with SPARK_Mode => Off
is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Contract (T : in out Test);
   procedure Fixtures (T : in out Test);
   procedure Guards (T : in out Test);
   procedure Decimal_Formatting (T : in out Test);
end Crate_Tests;

with Ada.Directories;  use Ada.Directories;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;      use Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Fixture_Replay;
with Ricemath_Orthopoly_Floats;
with Ricemath_Orthopoly;
with Ricemath_Orthopoly_Errors;
with Ricemath_Orthopoly_F32;
with Ricemath_Orthopoly_F64;

package body Crate_Tests is
   function Cell (Item : Table; Row : Positive; Name : String) return String
   renames Fixture_Reader.Field;
   procedure Fixtures (T : in out Test) is
      pragma Unreferenced (T);
      Search     : Search_Type;
      Entry_Item : Directory_Entry_Type;
      File       : File_Type;
      Count      : Natural;
      First      : Character;
      At_End     : Boolean;
   begin
      --  Given each TSV, when read, then its row count matches Go input.
      Start_Search (Search, "tests/fixtures", "*.tsv");
      while More_Entries (Search) loop
         Get_Next_Entry (Search, Entry_Item);
         Open
           (File, In_File, "go/testdata/fixtures/" & Simple_Name (Entry_Item));
         Count := 0;
         while not End_Of_File (File) loop
            Look_Ahead (File, First, At_End);
            if At_End or else First /= '#' then
               Count := Count + 1;
            end if;
            Skip_Line (File);
         end loop;
         Close (File);
         Assert
           (Row_Count (Read (Full_Name (Entry_Item))) = Count - 1,
            Simple_Name (Entry_Item));
      end loop;
      End_Search (Search);
   end Fixtures;
   procedure Guards (T : in out Test) is
      pragma Unreferenced (T);
      File : File_Type;
      package R is new Fixture_Replay (Long_Float);
   begin
      --  Given bad rows, when parsed, then physical line numbers are named.
      for Bad_Width in Boolean loop
         Create (File, Out_File, "target/ada/bad.tsv");
         Put_Line (File, "# comment");
         Put_Line (File, "a" & ASCII.HT & "b");
         Put_Line (File, (if Bad_Width then "bad" else "bad" & ASCII.HT));
         Close (File);
         begin
            declare
               Item : constant Table := Read ("target/ada/bad.tsv");
            begin
               Assert (Cell (Item, 1, "b") = "", "empty");
               Assert (Numeric_Field (Item, 1, "a") = 0.0, "bad number");
            end;
            Assert (False, "bad row accepted");
         exception
            when E : Fixture_Reader.Data_Error =>
               Assert
                 (Ada.Strings.Fixed.Index
                    (Ada.Exceptions.Exception_Message (E), "line 3")
                  > 0,
                  "line");
         end;
      end loop;
      Assert (not R.Matches (1.0, 0.0, 0.0), "wrong result");
      Assert (not R.Matches (Number ("NaN"), 0.0, 1.0), "NaN");
      Assert (R.Matches (Number ("inf"), Number ("inf"), 0.0), "infinity");
   end Guards;
   generic
      type Real is digits <>;
      Mantissa, Minimum_Exponent, Maximum_Exponent : Integer;
   procedure Check_Constants;

   procedure Check_Constants is
      package Values is new Ricemath_Orthopoly (Real);
      package F is new Ricemath_Orthopoly_Floats (Real);
      package R is new Fixture_Replay (Real);
      Suffix : constant String :=
        (if Real'Machine_Mantissa = 24 then "_f32" else "");
      Item   : constant Table :=
        Read ("tests/fixtures/recurrence" & Suffix & ".tsv");
      Actual : Real;
      procedure Check (Actual, Expected : Real);
      procedure Check (Actual, Expected : Real) is
      begin
         Assert (Actual = Expected, "float constant");
      end Check;
   begin
      Check (Real (Values.Max_Order), 2.0**20);
      Check (Real (Values.Batch_Chunk), 64.0);
      Check (Values.Zero, 0.0);
      Check (Values.One, 1.0);
      Check (Values.Two, 2.0);
      Check (Values.Half, 0.5);
      Check (Values.Pi, Real (Long_Float'(3.141592653589793)));
      Check (Values.Epsilon, 2.0**(1 - Mantissa));
      Check (Values.Max, (2.0 - 2.0**(1 - Mantissa)) * 2.0**Maximum_Exponent);
      Check (Values.Min_Positive, 2.0**Minimum_Exponent);
      Assert (Values.Infinity > Values.Max, "infinity");
      Check (Real (Values.Mantissa_Digits), Real (Mantissa));
      Check (F.Sqrt (9.0), 3.0);
      Check (F.Maximum (1.0, F.NaN), 1.0);
      Check (F.Minimum (F.NaN, 2.0), 2.0);
      Check (F.Hypot (3.0, 4.0), 5.0);
      Check (F.Pow (2.0, 10.0), 1024.0);
      Check (F.Ln (1.0), 0.0);
      Check (F.Exp (0.0), 1.0);
      Check (F.Sin (0.0), 0.0);
      Check (F.Cos (0.0), 1.0);
      Assert (abs F.Ln_Gamma (1.0) <= 32.0 * Real'Model_Epsilon, "gamma");
      Assert
        (F.Is_Nan (F.Sqrt (-1.0)) and not F.Is_Finite (F.Infinity), "domain");
      Assert
        (F.Ln (0.0) = -F.Infinity and F.Ln_Gamma (0.0) = F.Infinity, "poles");
      Assert (F.Hypot (F.NaN, F.Infinity) = F.Infinity, "hypot infinity");
      --  Given fixture rows, when replayed, then bounds reject wrong signs.
      for I in 1 .. Row_Count (Item) loop
         if Cell (Item, I, "error") = "-" then
            Actual := Real (Numeric_Field (Item, I, "beta"));
            Assert
              (R.Check_Row (Item, I, Actual, "beta", "beta", "k_tol"), "row");
            Assert
              (not R.Check_Row (Item, I, -Actual, "beta", "beta", "k_tol"),
               "sign");
            exit;
         end if;
      end loop;
   end Check_Constants;

   procedure Check_F32 is new Check_Constants (Float, 24, -126, 127);
   procedure Check_F64 is new Check_Constants (Long_Float, 53, -1022, 1023);

   procedure Check_Error
     (Item : Ricemath_Orthopoly_Errors.Error; Expected : String);
   procedure Check_Error
     (Item : Ricemath_Orthopoly_Errors.Error; Expected : String) is
   begin
      Assert (Ricemath_Orthopoly_Errors.Text (Item) = Expected, Expected);
   end Check_Error;

   procedure Decimal_Formatting (T : in out Test) is
      pragma Unreferenced (T);
      use type Ricemath_Orthopoly_Errors.Count;
      Power : Ricemath_Orthopoly_Errors.Count := 1;
      procedure Check (Value : Ricemath_Orthopoly_Errors.Count);
      procedure Check (Value : Ricemath_Orthopoly_Errors.Count) is
         With_Space : constant String :=
           Ricemath_Orthopoly_Errors.Count'Image (Value);
         Expected   : constant String :=
           With_Space (With_Space'First + 1 .. With_Space'Last);
      begin
         Check_Error
           ((Ricemath_Orthopoly_Errors.Order_Too_Large,
             1,
             0,
             "n",
             "",
             Value,
             Value),
            "n = " & Expected & " is above the limit " & Expected);
         Check_Error
           ((Ricemath_Orthopoly_Errors.Length_Mismatch,
             3,
             0,
             "out",
             "",
             Value,
             Value),
            "slice out has length "
            & Expected
            & ", it must have length "
            & Expected);
      end Check;
   begin
      --  Given counts, when formatted, then all digits and boundaries agree.
      for Value in Ricemath_Orthopoly_Errors.Count range 0 .. 99 loop
         Check (Value);
      end loop;
      for Exponent in 1 .. 19 loop
         Power := Power * 10;
         Check (Power - 1);
         Check (Power);
         Check (Power + 1);
      end loop;
      Check (Ricemath_Orthopoly_Errors.Count'Last);
   end Decimal_Formatting;

   procedure Contract (T : in out Test) is
      pragma Unreferenced (T);
      package F32 renames Ricemath_Orthopoly_F32;
      package F64 renames Ricemath_Orthopoly_F64;
      use Ricemath_Orthopoly_Errors;
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      --  Given Cargo.toml, when Version is read, then both instances agree.
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line = "version = """ & F32.Version & """" then
               Assert (Line = "version = """ & F64.Version & """", "version");
               Found := True;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "Cargo version");
      --  Given each Error, when formatted, then Rust Display agrees.
      Check_Error
        ((Invalid_Input, 1, 14, "x", "must be finite"),
         "invalid input x: must be finite");
      Check_Error
        ((Order_Too_Large, 1, 0, "n", "", 9, 8), "n = 9 is above the limit 8");
      --  Given decimal boundaries, when formatted, then no zero is lost.
      Check_Error
        ((Order_Too_Large, 1, 0, "n", "", 10, 100),
         "n = 10 is above the limit 100");
      Check_Error
        ((Length_Mismatch,
          1,
          0,
          "x",
          "",
          Ricemath_Orthopoly_Errors.Count'Last,
          Ricemath_Orthopoly_Errors.Count'Last),
         "slice x has length 18446744073709551615, it must have length "
         & "18446744073709551615");
      Check_Error
        ((Length_Mismatch, 7, 0, "weights", "", 4, 3),
         "slice weights has length 3, it must have length 4");
      Check_Error ((Empty_Slice, 3, 0, "out", ""), "slice out is empty");
      Check_Error
        ((No_Convergence, 0, 9, "", "iteration"), "no convergence: iteration");
      Check_Error
        ((Order_Too_Large,
          0,
          0,
          "",
          "",
          0,
          Ricemath_Orthopoly_Errors.Count'Last),
         " = 0 is above the limit 18446744073709551615");
      --  Given both float types, when constants are read, then Rust agrees.
      Check_F32;
      Check_F64;
   end Contract;
end Crate_Tests;

with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites; use AUnit.Test_Suites;
with Chebyshev_Discrete_Tests;
with Crate_Tests;
with Doc_Tests;
with Gauss_Chebyshev_Tests;
with Assoc_Legendre_Tests;
with Zernike_Tests;
with Family_Tests;
with Gauss_Classical_Tests;
with Gauss_Legendre_Tests;
with Gegenbauer_Golub_Tests;
with Hermite_Jacobi_Tests;
with Laguerre_Legendre_Tests;
with Recurrence_Series_Tests;
with Uncertain_Tests;

procedure Run_Tests is
   use type AUnit.Status;
   package Caller is new AUnit.Test_Caller (Crate_Tests.Test);
   package Uncertain_Caller is new AUnit.Test_Caller (Uncertain_Tests.Test);
   package Gauss_Caller is new AUnit.Test_Caller (Gauss_Chebyshev_Tests.Test);
   package Classical_Caller is new
     AUnit.Test_Caller (Gauss_Classical_Tests.Test);
   package Legendre_Caller is new
     AUnit.Test_Caller (Gauss_Legendre_Tests.Test);
   package Chebyshev_Caller is new
     AUnit.Test_Caller (Chebyshev_Discrete_Tests.Test);
   package Golub_Caller is new AUnit.Test_Caller (Gegenbauer_Golub_Tests.Test);
   package Hermite_Caller is new AUnit.Test_Caller (Hermite_Jacobi_Tests.Test);
   package Family_Caller is new AUnit.Test_Caller (Family_Tests.Test);
   package Zernike_Caller is new AUnit.Test_Caller (Zernike_Tests.Test);
   package Assoc_Caller is new AUnit.Test_Caller (Assoc_Legendre_Tests.Test);
   package Laguerre_Caller is new
     AUnit.Test_Caller (Laguerre_Legendre_Tests.Test);
   package Series_Caller is new
     AUnit.Test_Caller (Recurrence_Series_Tests.Test);
   package Doc_Caller is new AUnit.Test_Caller (Doc_Tests.Test);
   function Suite return Access_Test_Suite;
   function Suite return Access_Test_Suite is
      Result : constant Access_Test_Suite := new Test_Suite;
   begin
      Result.Add_Test
        (Zernike_Caller.Create
           ("Zernike replay", Zernike_Tests.Replay'Access));
      Result.Add_Test
        (Family_Caller.Create ("family replay", Family_Tests.Replay'Access));
      Result.Add_Test
        (Caller.Create ("crate contract", Crate_Tests.Contract'Access));
      Result.Add_Test
        (Caller.Create ("fixture reader", Crate_Tests.Fixtures'Access));
      Result.Add_Test
        (Caller.Create ("replay guards", Crate_Tests.Guards'Access));
      Result.Add_Test
        (Caller.Create
           ("decimal formatting", Crate_Tests.Decimal_Formatting'Access));
      Result.Add_Test
        (Chebyshev_Caller.Create
           ("chebyshev replay", Chebyshev_Discrete_Tests.Chebyshev'Access));
      Result.Add_Test
        (Chebyshev_Caller.Create
           ("discrete replay", Chebyshev_Discrete_Tests.Discrete'Access));
      Result.Add_Test
        (Gauss_Caller.Create
           ("gauss chebyshev replay", Gauss_Chebyshev_Tests.Replay'Access));
      Result.Add_Test
        (Classical_Caller.Create
           ("gauss classical replay", Gauss_Classical_Tests.Replay'Access));
      Result.Add_Test
        (Legendre_Caller.Create
           ("gauss legendre replay", Gauss_Legendre_Tests.Replay'Access));
      Result.Add_Test
        (Golub_Caller.Create
           ("gegenbauer golub replay", Gegenbauer_Golub_Tests.Replay'Access));
      Result.Add_Test
        (Hermite_Caller.Create
           ("hermite jacobi replay", Hermite_Jacobi_Tests.Replay'Access));
      Result.Add_Test
        (Assoc_Caller.Create
           ("assoc legendre replay", Assoc_Legendre_Tests.Replay'Access));
      Result.Add_Test
        (Laguerre_Caller.Create
           ("laguerre legendre replay",
            Laguerre_Legendre_Tests.Replay'Access));
      Result.Add_Test
        (Series_Caller.Create
           ("recurrence series replay",
            Recurrence_Series_Tests.Replay'Access));
      Result.Add_Test
        (Doc_Caller.Create ("document example", Doc_Tests.Example'Access));
      Result.Add_Test
        (Doc_Caller.Create ("alire fields", Doc_Tests.Alire'Access));
      Result.Add_Test
        (Doc_Caller.Create ("document functions", Doc_Tests.Functions'Access));
      Result.Add_Test
        (Uncertain_Caller.Create
           ("uncertain reference", Uncertain_Tests.Reference'Access));
      Result.Add_Test
        (Uncertain_Caller.Create
           ("uncertain correlation",
            Uncertain_Tests.Correlated_And_Exact'Access));
      Result.Add_Test
        (Uncertain_Caller.Create
           ("uncertain invalid inputs",
            Uncertain_Tests.Invalid_Inputs'Access));
      Result.Add_Test
        (Uncertain_Caller.Create
           ("uncertain range warning", Uncertain_Tests.Range_Warning'Access));
      Result.Add_Test
        (Uncertain_Caller.Create
           ("uncertain unavailable", Uncertain_Tests.Unavailable'Access));
      Result.Add_Test
        (Uncertain_Caller.Create
           ("uncertain recurrence gradient",
            Uncertain_Tests.Recurrence_Gradient'Access));
      Result.Add_Test
        (Uncertain_Caller.Create
           ("uncertain recurrence invalid inputs",
            Uncertain_Tests.Recurrence_Invalid'Access));
      return Result;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Status   : AUnit.Status;
begin
   Status := Run (Reporter);
   Ada.Command_Line.Set_Exit_Status
     (if Status = AUnit.Success
      then Ada.Command_Line.Success
      else Ada.Command_Line.Failure);
end Run_Tests;
