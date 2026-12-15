with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ricemath_Orthopoly_Errors;
with Ricemath_Orthopoly_F64;
with Ricemath_Orthopoly_Gauss_Legendre;
with Ricemath_Orthopoly_Hermite;

package body Orthopoly_Example is
   use type Ricemath_Orthopoly_Errors.Status_Kind;
   package Base renames Ricemath_Orthopoly_F64;
   package Rule is new Ricemath_Orthopoly_Gauss_Legendre (Base);
   package Hermite is new Ricemath_Orthopoly_Hermite (Base);

   function Image (X : Long_Float) return String;
   function Image (X : Long_Float) return String is
      Buffer : String (1 .. 40);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, X, Aft => 12, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Both);
   end Image;

   --  begin example
   procedure Run (Put : not null access procedure (Line : String)) is
      Nodes, Weights : Base.Real_Array (0 .. 4);
      Failure        : Base.Error;
      Integral       : Long_Float := 0.0;
   begin
      Rule.Gauss_Legendre (Nodes, Weights, Failure);
      if Failure.Kind /= Ricemath_Orthopoly_Errors.Okay then
         Put (Base.Text (Failure));
         return;
      end if;
      for I in Nodes'Range loop
         Put (Image (Nodes (I)) & " " & Image (Weights (I)));
         Integral := Integral + Weights (I) * Nodes (I) ** 8;
      end loop;
      Put ("integral of x^8 on [-1, 1]: " & Image (Integral));
      declare
         Bad : constant Base.Value_Result :=
           Hermite.Hermite_H (Base.Max_Order + 1, 0.5);
      begin
         if not Bad.Success then
            Put (Base.Status_Kind'Image (Bad.Failure.Kind));
            Put (Base.Text (Bad.Failure));
         end if;
      end;
   end Run;
   --  end example
end Orthopoly_Example;
