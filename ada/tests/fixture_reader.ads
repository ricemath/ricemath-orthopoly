with Ada.Containers.Indefinite_Vectors;

--  Text I/O and floating parsing are outside SPARK.

package Fixture_Reader
  with SPARK_Mode => Off
is
   package Lines is new Ada.Containers.Indefinite_Vectors (Positive, String);
   type Table is record
      Columns      : Lines.Vector;
      Rows         : Lines.Vector;
      Line_Numbers : Lines.Vector;
   end record;
   Data_Error : exception;
   function Read (Path : String) return Table;
   function Row_Count (Item : Table) return Natural;
   function Field (Item : Table; Row : Positive; Name : String) return String;
   --  Scalar and list parsing follow the Rust TSV loader. A dash is absent.
   function Number (Text : String) return Long_Float;
   function Numeric_Field
     (Item : Table; Row : Positive; Name : String) return Long_Float;
   type Optional_Value (Present : Boolean := False) is record
      case Present is
         when True =>
            Value : Long_Float;

         when False =>
            null;
      end case;
   end record;
   function Optional_Number (Text : String) return Optional_Value;
   type Values is array (Positive range <>) of Long_Float;
   function Numbers (Text : String) return Values;
end Fixture_Reader;
