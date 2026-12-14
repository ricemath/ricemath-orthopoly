package body Ricemath_Orthopoly
  with SPARK_Mode => On
is
   function Image (Value : Natural) return String
   with Post => Image'Result'Length in 1 .. Natural'Width - 1;

   function Image (Value : Natural) return String is
      Text : constant String := Natural'Image (Value);
   begin
      return Text (Text'First + 1 .. Text'Last);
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
