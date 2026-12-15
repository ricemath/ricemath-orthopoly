with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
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
      File        : Ada.Text_IO.File_Type;
      Result      : Table;
      Line_Number : Natural := 0;
      Have_Header : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Text   : constant String := Ada.Text_IO.Get_Line (File);
            Fields : constant Lines.Vector := Split (Text, ASCII.HT);
         begin
            Line_Number := Line_Number + 1;
            if Text'Length = 0 or else Text (Text'First) /= '#' then
               if not Have_Header then
                  Result.Columns := Fields;
                  Have_Header := True;
               elsif Natural (Fields.Length) /= Natural (Result.Columns.Length)
               then
                  raise Data_Error
                    with
                      Path
                      & ": line"
                      & Line_Number'Image
                      & ": wrong field count";
               else
                  Result.Rows.Append (Text);
                  Result.Line_Numbers.Append (Line_Number'Image);
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if not Have_Header then
         raise Data_Error
           with Path & ": line" & Line_Number'Image & ": missing columns";
      end if;
      return Result;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;
   function Row_Count (Item : Table) return Natural
   is (Natural (Item.Rows.Length));
   function Field (Item : Table; Row : Positive; Name : String) return String
   is
      Fields : constant Lines.Vector := Split (Item.Rows (Row), ASCII.HT);
   begin
      for I in Item.Columns.First_Index .. Item.Columns.Last_Index loop
         if Item.Columns (I) = Name then
            return Fields (I);
         end if;
      end loop;
      raise Data_Error
        with "line" & Item.Line_Numbers (Row) & ": missing column " & Name;
   end Field;
   function Number (Text : String) return Long_Float is
      Normal : constant String :=
        Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both);
   begin
      if Normal = "inf" or else Normal = "+inf" then
         return F.Infinity;
      elsif Normal = "-inf" then
         return -F.Infinity;
      elsif Normal = "NaN" or else Normal = "nan" then
         return F.NaN;
      end if;
      return Long_Float'Value (Normal);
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
             & Name
             & ": "
             & Ada.Exceptions.Exception_Message (E);
   end Numeric_Field;
   function Optional_Number (Text : String) return Optional_Value
   is (if Text = "-" then (Present => False) else (True, Number (Text)));
   function Numbers (Text : String) return Values is
      Fields : constant Lines.Vector := Split (Text, ',');
      Result : Values (1 .. Natural (Fields.Length));
   begin
      for I in Result'Range loop
         Result (I) := Number (Fields (I));
      end loop;
      return Result;
   end Numbers;
end Fixture_Reader;
