with Ada.Directories;  use Ada.Directories;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;      use Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Fixture_Replay;
with Ricemath_Orthopoly_Floats;

package body Helper_Tests is
   procedure Fixtures (T : in out Test) is
      pragma Unreferenced (T);
      Search     : Search_Type;
      Entry_Item : Directory_Entry_Type;
      File       : File_Type;
      Count      : Natural;
   begin
      --  Given each TSV, when read, then its row count matches Go input.
      Start_Search (Search, "tests/fixtures", "*.tsv");
      while More_Entries (Search) loop
         Get_Next_Entry (Search, Entry_Item);
         Open
           (File, In_File, "go/testdata/fixtures/" & Simple_Name (Entry_Item));
         Count := 0;
         while not End_Of_File (File) loop
            declare
               Line : constant String := Get_Line (File);
            begin
               if Line'Length = 0 or else Line (Line'First) /= '#' then
                  Count := Count + 1;
               end if;
            end;
         end loop;
         Close (File);
         Assert
           (Row_Count (Read (Full_Name (Entry_Item))) = Count - 1,
            Simple_Name (Entry_Item));
      end loop;
      End_Search (Search);
   end Fixtures;
   generic
      type Real is digits <>;
   procedure Check_Floats;
   procedure Check_Floats is
      package F is new Ricemath_Orthopoly_Floats (Real);
      package R is new Fixture_Replay (Real);
      procedure Check (Actual, Expected : Real);
      procedure Check (Actual, Expected : Real) is
      begin
         Assert
           (R.Matches
              (Long_Float (Actual),
               Long_Float (Expected),
               32.0 * Long_Float (Real'Model_Epsilon)),
            "float helper");
      end Check;
      Suffix : constant String :=
        (if Real'Machine_Mantissa = 24 then "_f32" else "");
      Item   : constant Table :=
        Read ("tests/fixtures/recurrence" & Suffix & ".tsv");
      Actual : Real;
   begin
      --  Given Go helper inputs, when evaluated, then tolerance holds.
      Check (F.Sqrt (9.0), 3.0);
      Check (F.Absolute (-2.0), 2.0);
      Check (F.Copy_Sign (3.0, -1.0), -3.0);
      Check (F.Maximum (1.0, F.NaN), 1.0);
      Check (F.Minimum (F.NaN, 2.0), 2.0);
      Check (F.From_F64 (0.5), 0.5);
      Check (F.From_Natural (8), 8.0);
      Check (F.Hypot (3.0, 4.0), 5.0);
      Check (F.Pow (2.0, 10.0), 1024.0);
      Check (F.Pow (-2.0, 3.0), -8.0);
      Check (F.Ln (1.0), 0.0);
      Check (F.Exp (0.0), 1.0);
      Check (F.Sin (0.0), 0.0);
      Check (F.Cos (0.0), 1.0);
      Check (F.Ln_Gamma (1.0), 0.0);
      Assert
        (F.To_F64 (0.5) = 0.5 and F.Is_Sign_Negative (-0.0),
         "conversion/sign");
      Assert
        (F.Is_Nan (F.Sqrt (-1.0)) and not F.Is_Finite (F.Infinity), "domain");
      Assert
        (F.Ln (0.0) = -F.Infinity and F.Ln_Gamma (0.0) = F.Infinity, "poles");
      Assert (F.Hypot (F.NaN, F.Infinity) = F.Infinity, "hypot infinity");
      --  Given gamma fixture rows, when replayed, then row bounds hold.
      for I in 1 .. Row_Count (Item) loop
         if Fixture_Reader.Field (Item, I, "family") = "laguerre"
           and then Fixture_Reader.Field (Item, I, "k") = "0"
           and then Fixture_Reader.Field (Item, I, "error") = "-"
         then
            Actual :=
              F.Exp (F.Ln_Gamma (Real (Numeric_Fixture_Reader.Field (Item, I, "a")) + 1.0));
            Assert
              (R.Check_Row (Item, I, Actual, "beta", "beta", "k_tol"),
               "gamma");
            Assert
              (not R.Check_Row (Item, I, -Actual, "beta", "beta", "k_tol"),
               "bad gamma");
         end if;
      end loop;
   end Check_Floats;
   procedure Check_32 is new Check_Floats (Float);
   procedure Check_64 is new Check_Floats (Long_Float);
   procedure Floats (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Check_32;
      Check_64;
   end Floats;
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
               Assert (Fixture_Reader.Field (Item, 1, "b") = "", "empty field");
               Assert (Numeric_Fixture_Reader.Field (Item, 1, "a") = 0.0, "bad number");
            end;
            Assert (False, "bad row accepted");
         exception
            when E : Fixture_Reader.Data_Error =>
               Assert
                 (Ada.Strings.Fixed.Index
                    (Ada.Exceptions.Exception_Message (E), "line 3")
                  > 0,
                  "missing line");
         end;
      end loop;
      Assert (not R.Matches (1.0, 0.0, 0.0), "wrong result");
      Assert (not R.Matches (Number ("NaN"), 0.0, 1.0), "NaN");
      Assert (R.Matches (Number ("inf"), Number ("inf"), 0.0), "infinity");
      Assert (not Optional_Number ("-").Present, "absent");
      Assert (Numbers ("1,2,3")'Length = 3, "list");
   end Guards;
end Helper_Tests;
