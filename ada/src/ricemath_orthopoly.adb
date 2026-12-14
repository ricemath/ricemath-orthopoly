package body Ricemath_Orthopoly
  with SPARK_Mode => On
is
   function Image (Value : Natural) return String
   with Post => Image'Result'Length in 1 .. Natural'Width - 1;

   function Image (Value : Natural) return String is
      Buffer : String (1 .. Natural'Width - 1) := (others => '0');
      Cursor : Positive := Buffer'Last;
      Rest   : Natural := Value;
   begin
      while Rest >= 10 loop
         pragma Loop_Invariant (Cursor in Buffer'Range);
         pragma Loop_Invariant (Long_Long_Integer (Rest) < 10**Cursor);
         Buffer (Cursor) := Character'Val (Character'Pos ('0') + Rest mod 10);
         Rest := Rest / 10;
         Cursor := Cursor - 1;
      end loop;
      Buffer (Cursor) := Character'Val (Character'Pos ('0') + Rest);
      return Buffer (Cursor .. Buffer'Last);
   end Image;

   function Display (Item : Error) return String is
   begin
      case Item.Kind is
         when Success         =>
            return "";

         when Invalid_Input   =>
            return "invalid input " & Item.Name & ": " & Item.Reason;

         when Order_Too_Large =>
            return
              Item.Name
              & " = "
              & Image (Item.Value)
              & " is above the limit "
              & Image (Item.Max);

         when Length_Mismatch =>
            return
              "slice "
              & Item.Name
              & " has length "
              & Image (Item.Found)
              & ", it must have length "
              & Image (Item.Expected);

         when Empty_Slice     =>
            return "slice " & Item.Name & " is empty";

         when No_Convergence  =>
            return "no convergence: " & Item.Reason;
      end case;
   end Display;
end Ricemath_Orthopoly;
