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

with Ricemath_Orthopoly_Errors;

generic
   type Real is digits <>;
   --  Float constants and records use native floating point, outside SPARK.
package Ricemath_Orthopoly with SPARK_Mode => Off is
   pragma Elaborate_Body;

   Version     : constant String := "0.1.1";
   Max_Order   : constant := 2**20;
   Batch_Chunk : constant := 64;
   subtype Status_Kind is Ricemath_Orthopoly_Errors.Status_Kind;
   subtype Error is Ricemath_Orthopoly_Errors.Error;
   subtype Batch_Error is Ricemath_Orthopoly_Errors.Batch_Error;
   function Text (Item : Error) return String
   renames Ricemath_Orthopoly_Errors.Text;

   Zero            : constant Real := 0.0;
   One             : constant Real := 1.0;
   Two             : constant Real := 2.0;
   Half            : constant Real := 0.5;
   Pi_64           : constant Long_Float := 3.141592653589793;
   Pi              : constant Real := Real (Pi_64);
   Epsilon         : constant Real := Real'Model_Epsilon;
   Max             : constant Real := Real'Last;
   Min_Positive    : constant Real :=
     Real (Real'Machine_Radix)**(Real'Machine_Emin - 1);
   function Positive_Infinity (Value : Real) return Real
   is (Value * 2.0);
   Infinity        : constant Real := Positive_Infinity (Real'Last);
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;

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
            Alpha : Real := 0.0;
            case Kind is
               when Jacobi =>
                  Beta : Real := 0.0;

               when others =>
                  null;
            end case;

         when Gegenbauer =>
            Lambda : Real := 1.0;

         when others =>
            null;
      end case;
   end record;
   type Real_Array is array (Natural range <>) of Real;
   type Value_Result (Success : Boolean := True) is record
      case Success is
         when True =>
            Value : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;
   type Derivative_Result (Success : Boolean := True) is record
      case Success is
         when True =>
            Value, Derivative : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;
end Ricemath_Orthopoly;

with Ricemath_Orthopoly;

--  This instance uses native floating point, outside SPARK.

package Ricemath_Orthopoly_F32 is new Ricemath_Orthopoly (Float);

with Ricemath_Orthopoly;

--  This instance uses native floating point, outside SPARK.

package Ricemath_Orthopoly_F64 is new Ricemath_Orthopoly (Long_Float);
