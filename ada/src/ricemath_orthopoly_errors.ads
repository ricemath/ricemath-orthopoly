--  Error values contain their text without heap storage.

package Ricemath_Orthopoly_Errors
  with SPARK_Mode => On
is
   type Count is mod 2**64;
   subtype Text_Length is Natural range 0 .. 128;
   type Status_Kind is
     (Okay,
      Invalid_Input,
      Order_Too_Large,
      Length_Mismatch,
      Empty_Slice,
      No_Convergence);
   type Error
     (Kind          : Status_Kind := Okay;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      Name   : String (1 .. Name_Length);
      Reason : String (1 .. Reason_Length);
      case Kind is
         when Order_Too_Large =>
            Value, Max : Count := 0;

         when Length_Mismatch =>
            Expected, Found : Count := 0;

         when others =>
            null;
      end case;
   end record;
   function Text (Item : Error) return String;
   type Batch_Status is (Batch_Length_Mismatch, Batch_Input);
   type Batch_Error (Kind : Batch_Status := Batch_Input) is record
      case Kind is
         when Batch_Length_Mismatch =>
            Xs, Out_Length : Count := 0;

         when Batch_Input =>
            Has_Lane : Boolean := False;
            Lane     : Count := 0;
            Cause    : Error;
      end case;
   end record;
end Ricemath_Orthopoly_Errors;
