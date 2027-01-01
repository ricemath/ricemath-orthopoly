with Ada.Text_IO;
with Ada.Strings.Fixed;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Interfaces;
with Ricemath_Orthopoly;
with Ricemath_Orthopoly_Family;
with Ricemath_Orthopoly_Errors;

package body Family_Tests is
   package Base is new Ricemath_Orthopoly (Long_Float);
   package Fam is new Ricemath_Orthopoly_Family (Base);
   use type Ricemath_Orthopoly_Errors.Status_Kind;
   use type Interfaces.Unsigned_64;

   function Decode (Hex : String) return Long_Float;
   function Decode (Hex : String) return Long_Float is
      Bits     : constant Interfaces.Unsigned_64 :=
        Interfaces.Unsigned_64'Value ("16#" & Hex & "#");
      Fraction : constant Interfaces.Unsigned_64 := Bits mod 2**52;
      Exponent : constant Integer := Integer (Bits / 2**52 mod 2**11);
      Sign     : constant Long_Float :=
        (if Bits / 2**63 = 0 then 1.0 else -1.0);
   begin
      if Exponent = 2047 then
         return Sign * Base.Infinity;
      elsif Exponent = 0 then
         return Sign * Long_Float (Fraction) * 2.0**(-1074);
      end if;
      return
        Sign
        * (1.0 + Long_Float (Fraction) / 2.0**52)
        * 2.0**(Exponent - 1023);
   end Decode;

   function Family_Of (Name : String) return Base.Family;
   function Family_Of (Name : String) return Base.Family is
   begin
      return
        (if Name = "legendre"
         then (Kind => Base.Legendre)
         elsif Name = "chebyshev_t"
         then (Kind => Base.Chebyshev_T)
         elsif Name = "chebyshev_u"
         then (Kind => Base.Chebyshev_U)
         elsif Name = "hermite_h"
         then (Kind => Base.Hermite_H)
         elsif Name = "hermite_he"
         then (Kind => Base.Hermite_He)
         elsif Name = "laguerre"
         then (Base.Laguerre, 0.25)
         elsif Name = "gegenbauer"
         then (Base.Gegenbauer, 0.25)
         else (Base.Jacobi, 0.25, -0.25));
   end Family_Of;

   procedure Guards;
   procedure Guards is
      Lo, Hi    : Long_Float;
      E         : Base.Error;
      Symmetric : Boolean;
   begin
      Assert
        (Fam.Family_Check ((Base.Laguerre, -1.0)).Name = "alpha",
         "excluded alpha");
      Assert
        (Fam.Family_Check ((Base.Gegenbauer, 0.0)).Name = "lambda",
         "excluded lambda");
      Assert
        (Fam.Family_Check ((Base.Jacobi, 0.0, -1.0)).Name = "beta",
         "excluded beta");
      Assert
        (Fam.Family_Check ((Base.Laguerre, Fixture_Reader.Number ("NaN"))).Kind
         = Ricemath_Orthopoly_Errors.Invalid_Input,
         "NaN");
      Fam.Family_Is_Symmetric ((Base.Jacobi, 0.5, 0.5), Symmetric, E);
      Assert (Symmetric, "equal Jacobi parameters");
      Fam.Family_Support ((Base.Laguerre, -1.0), Lo, Hi, E);
      Assert (Lo = 0.0 and Hi = Base.Infinity, "support does not validate");
   end Guards;

   procedure Replay (T : in out Test) is
      pragma Unreferenced (T);
      File      : Ada.Text_IO.File_Type;
      Prefix    : constant String := "bits|Family::support/";
      Count     : Natural := 0;
      Lo, Hi    : Long_Float;
      E         : Base.Error;
      Symmetric : Boolean;
   begin
      --  Given the generated plain API pins, when Ada reports support,
      --  then both endpoints equal the decoded Rust binary64 values.
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/data/plain_api.txt");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line  : constant String := Ada.Text_IO.Get_Line (File);
            use Ada.Strings.Fixed;
            Slash : constant Natural := Index (Line, "/f64");
            Tab   : constant Natural := Index (Line, "" & ASCII.HT);
            Comma : constant Natural := Index (Line, ",");
         begin
            if Index (Line, Prefix) = 1 and Slash /= 0 then
               declare
                  Item : constant Base.Family :=
                    Family_Of (Line (Prefix'Length + 1 .. Slash - 1));
               begin
                  Assert
                    (Fam.Family_Check (Item).Kind
                     = Ricemath_Orthopoly_Errors.Okay,
                     "family check");
                  Fam.Family_Support (Item, Lo, Hi, E);
                  Assert (E.Kind = Ricemath_Orthopoly_Errors.Okay, "support");
                  Assert
                    (Lo = Decode (Line (Tab + 1 .. Comma - 1))
                     and Hi = Decode (Line (Comma + 1 .. Line'Last)),
                     "support pins");
                  Fam.Family_Is_Symmetric (Item, Symmetric, E);
                  Assert
                    (Symmetric
                     = (Item.Kind not in Base.Laguerre | Base.Jacobi),
                     "symmetry");
                  Count := Count + 1;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Count = 24, "all family support pins");
      Guards;
   end Replay;
end Family_Tests;
