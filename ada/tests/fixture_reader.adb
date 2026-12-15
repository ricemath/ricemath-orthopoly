with Ada.Exceptions;
with Ada.Text_IO; use Ada.Text_IO;
with Ricemath_Orthopoly_Floats;

package body Fixture_Reader is
   use type Ada.Containers.Count_Type;
   package F is new Ricemath_Orthopoly_Floats (Long_Float);
   function Split (Text : String; Separator : Character) return Lines.Vector;
   function Split (Text : String; Separator : Character) return Lines.Vector is
      Result : Lines.Vector;
      Start  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Separator then
            Result.Append (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Text (Start .. Text'Last));
      return Result;
   end Split;
   function Read (Path : String) return Table is
      File   : File_Type;
      Result : Table;
      Line   : Natural := 0;
   begin
      Open (File, In_File, Path);
      while not End_Of_File (File) loop
         declare
            Text  : constant String := Get_Line (File);
            Cells : constant Lines.Vector := Split (Text, ASCII.HT);
         begin
            Line := Line + 1;
            if Text'Length = 0 or else Text (Text'First) /= '#' then
               if Result.Columns.Is_Empty then
                  Result.Columns := Cells;
               elsif Cells.Length /= Result.Columns.Length then
                  raise Data_Error with "line" & Line'Image & ": wrong width";
               else
                  Result.Rows.Append (Text);
                  Result.Line_Numbers.Append (Line'Image);
               end if;
            end if;
         end;
      end loop;
      Close (File);
      if Result.Columns.Is_Empty then
         raise Data_Error with "line" & Line'Image & ": missing columns";
      end if;
      return Result;
   exception
      when others =>
         if Is_Open (File) then
            Close (File);
         end if;
         raise;
   end Read;
   function Row_Count (Item : Table) return Natural
   is (Natural (Item.Rows.Length));
   function Field (Item : Table; Row : Positive; Name : String) return String
   is
      Cells : constant Lines.Vector := Split (Item.Rows (Row), ASCII.HT);
   begin
      for I in Item.Columns.First_Index .. Item.Columns.Last_Index loop
         if Item.Columns (I) = Name then
            return Cells (I);
         end if;
      end loop;
      raise Data_Error
        with "line" & Item.Line_Numbers (Row) & ": missing " & Name;
   end Field;
   function Number (Text : String) return Long_Float is
   begin
      return
        (if Text = "inf" or Text = "+inf"
         then F.Infinity
         elsif Text = "-inf"
         then -F.Infinity
         elsif Text = "NaN" or Text = "nan"
         then F.NaN
         else Long_Float'Value (Text));
   exception
      when Constraint_Error =>
         raise Data_Error with "bad number: " & Text;
   end Number;
   function Numeric_Field
     (Item : Table; Row : Positive; Name : String) return Long_Float is
   begin
      return Number (Field (Item, Row, Name));
   exception
      when E : Data_Error =>
         raise Data_Error
           with
             "line"
             & Item.Line_Numbers (Row)
             & ": "
             & Ada.Exceptions.Exception_Message (E);
   end Numeric_Field;
   function Numbers (Text : String) return Values is
      Cells : constant Lines.Vector := Split (Text, ',');
   begin
      return (for I in 1 .. Natural (Cells.Length) => Number (Cells (I)));
   end Numbers;
end Fixture_Reader;
