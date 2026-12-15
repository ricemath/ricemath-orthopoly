with Ada.Containers.Indefinite_Vectors;
--  Text I/O and floating parsing are outside SPARK.

package Fixture_Reader
  with SPARK_Mode => Off
is
   package Lines is new Ada.Containers.Indefinite_Vectors (Positive, String);
   type Table is record
      Columns, Rows, Line_Numbers : Lines.Vector;
   end record;
   Data_Error : exception;
   function Read (Path : String) return Table;
   function Row_Count (Item : Table) return Natural;
   function Field (Item : Table; Row : Positive; Name : String) return String;
   function Number (Text : String) return Long_Float;
   function Numeric_Field
     (Item : Table; Row : Positive; Name : String) return Long_Float;
   type Values is array (Positive range <>) of Long_Float;
   function Numbers (Text : String) return Values;
end Fixture_Reader;
