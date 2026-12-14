package Ricemath_Orthopoly
  with SPARK_Mode => On
is
   Version     : constant String := "0.1.1";
   Max_Order   : constant := 2**20;
   Batch_Chunk : constant := 64;

   type Status_Kind is
     (Success,
      Invalid_Input,
      Order_Too_Large,
      Length_Mismatch,
      Empty_Slice,
      No_Convergence);

   --  Strings are owned by the value. No allocation or exception is needed.
   --  Rust uses static names and reasons; each current text fits this bound.
   subtype Text_Length is Natural range 0 .. 128;

   type Error
     (Kind          : Status_Kind := Success;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      Name   : String (1 .. Name_Length);
      Reason : String (1 .. Reason_Length);
      case Kind is
         when Order_Too_Large =>
            Value : Natural;
            Max   : Natural;

         when Length_Mismatch =>
            Expected : Natural;
            Found    : Natural;

         when others =>
            null;
      end case;
   end record;

   function Display (Item : Error) return String;

   type Batch_Status is (Batch_Length_Mismatch, Batch_Input);
   type Batch_Error
     (Kind          : Batch_Status := Batch_Input;
      Input_Kind    : Status_Kind := Success;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      case Kind is
         when Batch_Length_Mismatch =>
            Xs         : Natural;
            Out_Length : Natural;

         when Batch_Input =>
            Has_Lane : Boolean;
            Lane     : Natural;
            Detail   : Error (Input_Kind, Name_Length, Reason_Length);
      end case;
   end record;
end Ricemath_Orthopoly;
