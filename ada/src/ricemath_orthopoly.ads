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

   generic
      type Real is digits <>;
   package Numerics with SPARK_Mode => Off is
      --  Floating arithmetic follows Rust rounding, outside SPARK proof.
      Zero            : constant Real := 0.0;
      One             : constant Real := 1.0;
      Two             : constant Real := 2.0;
      Half            : constant Real := 0.5;
      Pi_64           : constant Long_Float := 3.141592653589793;
      Pi              : constant Real := Real (Pi_64);
      Epsilon         : constant Real := Real'Model_Epsilon;
      Max             : constant Real := Real'Last;
      Min_Positive    : constant Real := Real'Model_Small;
      function Infinity_Value (Largest : Real'Base) return Real'Base
      is (Largest * 2.0);
      Infinity        : constant Real'Base := Infinity_Value (Real'Last);
      Mantissa_Digits : constant Natural := Real'Machine_Mantissa;

      type Family_Kind is
        (Legendre,
         Chebyshev_T,
         Chebyshev_U,
         Hermite_H,
         Hermite_He,
         Laguerre,
         Gegenbauer,
         Jacobi);
      type Family (Kind : Family_Kind := Legendre) is record
         case Kind is
            when Laguerre | Jacobi =>
               Alpha : Real;
               case Kind is
                  when Jacobi =>
                     Beta : Real;

                  when others =>
                     null;
               end case;

            when Gegenbauer =>
               Lambda : Real;

            when others =>
               null;
         end case;
      end record;

      --  Scalar, derivative and recurrence results share the Rust error value.
      type Result
        (Kind          : Status_Kind := Success;
         Name_Length   : Text_Length := 0;
         Reason_Length : Text_Length := 0)
      is record
         case Kind is
            when Success =>
               Value : Real;

            when others =>
               Detail : Error (Kind, Name_Length, Reason_Length);
         end case;
      end record;
   end Numerics;

   package Single is new Numerics (Float);
   package Double is new Numerics (Long_Float);
end Ricemath_Orthopoly;
