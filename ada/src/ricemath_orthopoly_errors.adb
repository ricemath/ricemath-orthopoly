package body Ricemath_Orthopoly_Errors
  with SPARK_Mode => On
is
   function Image (Value : Count) return String
   with Post => Image'Result'Length in 1 .. 20;
   function Image (Value : Count) return String is
      Full : constant String := Count'Image (Value);
   begin
      return Full (Full'First + 1 .. Full'Last);
   end Image;

   function Text (Item : Error) return String is
   begin
      case Item.Kind is
         when Okay            =>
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
   end Text;
end Ricemath_Orthopoly_Errors;
