package body Ricemath_Orthopoly_Errors
  with SPARK_Mode => On
is
   function Image (Value : Count) return String
   with Post => Image'Result'Length in 1 .. 20;
   function Image (Value : Count) return String is
      --  Ordinary integer arithmetic makes decimal remainder bounds explicit.
      type Decimal_Count is range 0 .. 2**64 - 1;
      Digits_Text : String (1 .. 20);
      Remaining   : Decimal_Count := Decimal_Count (Value);
      First       : Positive := 1;
   begin
      for Index in reverse Digits_Text'Range loop
         pragma Loop_Invariant (Remaining <= Decimal_Count (Value));
         Digits_Text (Index) :=
           Character'Val (Character'Pos ('0') + Natural (Remaining mod 10));
         Remaining := Remaining / 10;
      end loop;
      while First < Digits_Text'Last and then Digits_Text (First) = '0' loop
         pragma Loop_Invariant (First in Digits_Text'Range);
         pragma Loop_Variant (Increases => First);
         First := First + 1;
      end loop;
      return Digits_Text (First .. Digits_Text'Last);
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
              & (" = " & Image (Item.Value))
              & (" is above the limit " & Image (Item.Max));

         when Length_Mismatch =>
            return
              "slice "
              & Item.Name
              & (" has length " & Image (Item.Found))
              & (", it must have length " & Image (Item.Expected));

         when Empty_Slice     =>
            return "slice " & Item.Name & " is empty";

         when No_Convergence  =>
            return "no convergence: " & Item.Reason;
      end case;
   end Text;
end Ricemath_Orthopoly_Errors;
