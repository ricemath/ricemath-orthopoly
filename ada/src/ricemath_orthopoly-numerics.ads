generic
   type Real is digits <>;
package Ricemath_Orthopoly.Numerics with SPARK_Mode => Off is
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
end Ricemath_Orthopoly.Numerics;
