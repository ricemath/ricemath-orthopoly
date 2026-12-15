with Ada.Directories;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Orthopoly_Floats;

package body Helper_Tests is
   procedure Fixtures (T : in out Test) is
      pragma Unreferenced (T);
      use Ada.Directories;
      Search     : Search_Type;
      Entry_Item : Directory_Entry_Type;
      File       : Ada.Text_IO.File_Type;
      Count      : Natural;
   begin
      --  Given each TSV, when read, then its row count matches Go input.
      Start_Search
        (Search,
         "tests/fixtures",
         "*.tsv",
         [Ordinary_File => True, others => False]);
      while More_Entries (Search) loop
         Get_Next_Entry (Search, Entry_Item);
         declare
            Table : constant Fixture_Reader.Table :=
              Fixture_Reader.Read (Full_Name (Entry_Item));
         begin
            Count := 0;
            Ada.Text_IO.Open
              (File,
               Ada.Text_IO.In_File,
               "go/testdata/fixtures/" & Simple_Name (Entry_Item));
            while not Ada.Text_IO.End_Of_File (File) loop
               declare
                  Line : constant String := Ada.Text_IO.Get_Line (File);
               begin
                  if Line'Length = 0 or else Line (Line'First) /= '#' then
                     Count := Count + 1;
                  end if;
               end;
            end loop;
            Ada.Text_IO.Close (File);
            Assert
              (Fixture_Reader.Row_Count (Table) = Count - 1,
               Simple_Name (Entry_Item));
         end;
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
   begin
      Check (F.Sqrt (4.0), 2.0);
      Check (F.Sqrt (9.0), 3.0);
      Check (F.Absolute (-2.0), 2.0);
      Check (F.Copy_Sign (3.0, -1.0), -3.0);
      Check (F.Maximum (2.0, 1.0), 2.0);
      Check (F.Minimum (2.0, 1.0), 1.0);
      Check (F.From_F64 (0.5), 0.5);
      if Real'Machine_Mantissa = 24 then
         Assert
           (F.From_F64
              (Long_Float (Real'Last) * (1.0 + Long_Float'Model_Epsilon))
            = Real'Last,
            "finite rounding at overflow boundary");
         Assert (F.From_F64 (2.0**128) = F.Infinity, "conversion overflow");
      end if;
      Check (F.From_Natural (8), 8.0);
      Assert (F.To_F64 (0.5) = 0.5, "conversion");
      Check (F.Hypot (3.0, 4.0), 5.0);
      Check (F.Pow (2.0, 10.0), 1024.0);
      Check (F.Ln (1.0), 0.0);
      Check (F.Exp (0.0), 1.0);
      Check (F.Sin (0.0), 0.0);
      Check (F.Cos (0.0), 1.0);
      Check (F.Ln_Gamma (1.0), 0.0);
      Check (F.Ln_Gamma (2.0), 0.0);
      Check (F.Copy_Sign (2.0, -0.0), -2.0);
      Check (F.Pow (-2.0, 3.0), -8.0);
      Check (F.Pow (-1.0, F.Infinity), 1.0);
      Assert (F.Pow (-F.Infinity, 0.5) = F.Infinity, "infinite base");
      Assert (F.Is_Nan (F.Exp (F.NaN)), "exp NaN");
      Assert (F.From_F64 (Long_Float'Last) > 0.0, "large conversion");
      Check (F.Hypot (0.0, -0.0), 0.0);
      Assert (F.Hypot (F.NaN, F.Infinity) = F.Infinity, "hypot infinity");
      Assert (F.Is_Nan (F.Pow (-2.0, 0.5)), "power domain");
      Assert (F.Is_Nan (F.Sqrt (-1.0)), "sqrt domain");
      Assert (F.Ln (0.0) = -F.Infinity, "log pole");
      Assert (F.Ln_Gamma (0.0) = F.Infinity, "gamma pole");
      Assert (F.Is_Nan (F.Sin (F.Infinity)), "sin domain");
      Check (F.Maximum (1.0, F.NaN), 1.0);
      Check (F.Minimum (F.NaN, 2.0), 2.0);
      Assert (F.Is_Sign_Negative (-0.0), "negative zero");
      Assert (F.Is_Nan (F.NaN) and not F.Is_Finite (F.Infinity), "flags");
   end Check_Floats;
   procedure Check_32 is new Check_Floats (Float);
   procedure Check_64 is new Check_Floats (Long_Float);

   generic
      type Real is digits <>;
   procedure Replay_Gamma;
   procedure Replay_Gamma is
      use Fixture_Reader;
      package F is new Ricemath_Orthopoly_Floats (Real);
      package R is new Fixture_Replay (Real);
      Suffix  : constant String :=
        (if Real'Machine_Mantissa = 24 then "_f32" else "");
      Item    : constant Table :=
        Read ("tests/fixtures/recurrence" & Suffix & ".tsv");
      Actual  : Real;
      Checked : Natural := 0;
   begin
      --  Given gamma normalizations, when replayed, then row bounds hold.
      for I in 1 .. Row_Count (Item) loop
         if Field (Item, I, "family") = "laguerre"
           and then Field (Item, I, "k") = "0"
           and then Field (Item, I, "error") = "-"
         then
            Actual :=
              F.Exp (F.Ln_Gamma (Real (Number (Field (Item, I, "a"))) + 1.0));
            Assert
              (R.Check_Row (Item, I, Actual, "beta", "beta", "k_tol"),
               "gamma normalization row" & I'Image);
            Assert
              (not R.Check_Row (Item, I, -Actual, "beta", "beta", "k_tol"),
               "wrong normalization accepted");
            Checked := Checked + 1;
         end if;
      end loop;
      Assert (Checked > 0, "no normalizations replayed");
   end Replay_Gamma;
   procedure Replay_32 is new Replay_Gamma (Float);
   procedure Replay_64 is new Replay_Gamma (Long_Float);

   procedure Floats (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Check_32;
      Check_64;
      Replay_32;
      Replay_64;
   end Floats;

   procedure Check_Fields;
   procedure Check_Fields is
      use Fixture_Reader;
      File : Ada.Text_IO.File_Type;
      package R is new Fixture_Replay (Long_Float);
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, "target/ada/fields.tsv");
      Ada.Text_IO.Put_Line
        (File,
         "o"
         & ASCII.HT
         & "mag"
         & ASCII.HT
         & "k"
         & ASCII.HT
         & "ref"
         & ASCII.HT
         & "empty");
      Ada.Text_IO.Put_Line
        (File,
         "2"
         & ASCII.HT
         & "4"
         & ASCII.HT
         & "16"
         & ASCII.HT
         & "2.000000000000001"
         & ASCII.HT);
      Ada.Text_IO.Close (File);
      declare
         Item  : constant Table := Read ("target/ada/fields.tsv");
         Bound : constant Long_Float := 16.0 * Long_Float'Model_Epsilon * 4.0;
      begin
         Assert (Field (Item, 1, "empty") = "", "trailing empty field");
         Assert
           (R.Check_Row (Item, 1, 2.0 + Bound, "o", "mag", "k", "ref"),
            "bound endpoint or route X");
         Assert
           (not R.Check_Row (Item, 1, 2.0 + 2.0 * Bound, "o", "mag", "k"),
            "bound exceeded");
         begin
            declare
               Bad : constant Long_Float := Numeric_Field (Item, 1, "empty");
            begin
               Assert (Bad = 0.0, "empty number accepted");
            end;
            Assert (False, "empty number accepted");
         exception
            when E : Data_Error =>
               Assert
                 (Ada.Strings.Fixed.Index
                    (Ada.Exceptions.Exception_Message (E), "line 2")
                  > 0,
                  "bad numeric line missing");
         end;
      end;
   end Check_Fields;

   procedure Guards (T : in out Test) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      use Fixture_Reader;
      package R is new Fixture_Replay (Long_Float);
   begin
      Check_Fields;
      --  Given a malformed row, when read, then its physical line is named.
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, "target/ada/bad.tsv");
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "wrong width");
      Ada.Text_IO.Close (File);
      begin
         declare
            Item : constant Table := Read ("target/ada/bad.tsv");
         begin
            Assert (Row_Count (Item) = 0, "bad row accepted");
         end;
         Assert (False, "bad row accepted");
      exception
         when E : Data_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "line 3")
               > 0,
               "missing line number");
      end;
      Assert (not R.Matches (1.0, 0.0, 0.0), "wrong result accepted");
      Assert (not R.Matches (Number ("NaN"), 0.0, 1.0), "NaN accepted");
      Assert (R.Matches (Number ("inf"), Number ("inf"), 0.0), "infinity");
      Assert (not Optional_Number ("-").Present, "optional reference");
      Assert (Numbers ("1,2,3")'Length = 3, "list");
   end Guards;
end Helper_Tests;
