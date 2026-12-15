with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO; use Ada.Text_IO;
with Ricemath_Orthopoly_Floats;

package body Fixture_Reader is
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
            Text : constant String := Get_Line (File);
         begin
            Line := Line + 1;
            if Text'Length = 0 or else Text (Text'First) /= '#' then
               if Result.Is_Empty then
                  Result.Append (Text);
               elsif Ada.Strings.Fixed.Count (Text, "" & ASCII.HT)
                 /= Ada.Strings.Fixed.Count (Result (1), "" & ASCII.HT)
               then
                  raise Data_Error with "line" & Line'Image & ": wrong width";
               else
                  Result.Append (Line'Image & ASCII.HT & Text);
               end if;
            end if;
         end;
      end loop;
      Close (File);
      if Result.Is_Empty then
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
   is (Natural (Item.Length) - 1);
   function Field (Item : Table; Row : Positive; Name : String) return String
   is
      Header : constant Lines.Vector := Split (Item (1), ASCII.HT);
      Cells  : constant Lines.Vector := Split (Item (Row + 1), ASCII.HT);
   begin
      for I in Header.First_Index .. Header.Last_Index loop
         if Header (I) = Name then
            return Cells (I + 1);
         end if;
      end loop;
      raise Data_Error
        with
          "line" & Split (Item (Row + 1), ASCII.HT) (1) & ": missing " & Name;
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
             & Split (Item (Row + 1), ASCII.HT) (1)
             & ": "
             & Ada.Exceptions.Exception_Message (E);
   end Numeric_Field;
   function Numbers (Text : String) return Values is
      Cells : constant Lines.Vector := Split (Text, ',');
   begin
      return [for I in 1 .. Natural (Cells.Length) => Number (Cells (I))];
   end Numbers;
end Fixture_Reader;
