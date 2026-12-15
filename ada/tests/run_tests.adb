with AUnit.Test_Fixtures;

package Crate_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Contract (T : in out Test);
   procedure Decimal_Formatting (T : in out Test);
end Crate_Tests;

with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Orthopoly;
with Ricemath_Orthopoly_Errors;
with Ricemath_Orthopoly_F32;
with Ricemath_Orthopoly_F64;

package body Crate_Tests is
   generic
      type Real is digits <>;
      Mantissa, Minimum_Exponent, Maximum_Exponent : Integer;
   procedure Check_Constants;

   procedure Check_Constants is
      package Values is new Ricemath_Orthopoly (Real);
      procedure Check (Actual, Expected : Real);
      procedure Check (Actual, Expected : Real) is
      begin
         Assert (Actual = Expected, "float constant");
      end Check;
   begin
      Check (Real (Values.Max_Order), 2.0**20);
      Check (Real (Values.Batch_Chunk), 64.0);
      Check (Values.Zero, 0.0);
      Check (Values.One, 1.0);
      Check (Values.Two, 2.0);
      Check (Values.Half, 0.5);
      Check (Values.Pi, Real (Long_Float'(3.141592653589793)));
      Check (Values.Epsilon, 2.0**(1 - Mantissa));
      Check (Values.Max, (2.0 - 2.0**(1 - Mantissa)) * 2.0**Maximum_Exponent);
      Check (Values.Min_Positive, 2.0**Minimum_Exponent);
      Assert (Values.Infinity > Values.Max, "infinity");
      Check (Real (Values.Mantissa_Digits), Real (Mantissa));
   end Check_Constants;

   procedure Check_F32 is new Check_Constants (Float, 24, -126, 127);
   procedure Check_F64 is new Check_Constants (Long_Float, 53, -1022, 1023);

   procedure Check_Error
     (Item : Ricemath_Orthopoly_Errors.Error; Expected : String);
   procedure Check_Error
     (Item : Ricemath_Orthopoly_Errors.Error; Expected : String) is
   begin
      Assert (Ricemath_Orthopoly_Errors.Text (Item) = Expected, Expected);
   end Check_Error;

   procedure Decimal_Formatting (T : in out Test) is
      pragma Unreferenced (T);
      use Ricemath_Orthopoly_Errors;
      Power : Count := 1;
      procedure Check (Value : Count);
      procedure Check (Value : Count) is
         With_Space : constant String := Count'Image (Value);
         Expected   : constant String :=
           With_Space (With_Space'First + 1 .. With_Space'Last);
      begin
         Check_Error
           ((Order_Too_Large, 1, 0, "n", "", Value, Value),
            "n = " & Expected & " is above the limit " & Expected);
         Check_Error
           ((Length_Mismatch, 3, 0, "out", "", Value, Value),
            "slice out has length "
            & Expected
            & ", it must have length "
            & Expected);
      end Check;
   begin
      --  Given counts, when formatted, then all digits and boundaries agree.
      for Value in Count range 0 .. 99 loop
         Check (Value);
      end loop;
      for Exponent in 1 .. 19 loop
         Power := Power * 10;
         Check (Power - 1);
         Check (Power);
         Check (Power + 1);
      end loop;
      Check (Count'Last);
   end Decimal_Formatting;

   procedure Contract (T : in out Test) is
      pragma Unreferenced (T);
      package F32 renames Ricemath_Orthopoly_F32;
      package F64 renames Ricemath_Orthopoly_F64;
      use Ricemath_Orthopoly_Errors;
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      --  Given Cargo.toml, when Version is read, then both instances agree.
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line = "version = """ & F32.Version & """" then
               Assert (Line = "version = """ & F64.Version & """", "version");
               Found := True;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "Cargo version");
      --  Given each Error, when formatted, then Rust Display agrees.
      Check_Error
        ((Invalid_Input, 1, 14, "x", "must be finite"),
         "invalid input x: must be finite");
      Check_Error
        ((Order_Too_Large, 1, 0, "n", "", 9, 8), "n = 9 is above the limit 8");
      Check_Error
        ((Length_Mismatch, 7, 0, "weights", "", 4, 3),
         "slice weights has length 3, it must have length 4");
      Check_Error ((Empty_Slice, 3, 0, "out", ""), "slice out is empty");
      Check_Error
        ((No_Convergence, 0, 9, "", "iteration"), "no convergence: iteration");
      Check_Error
        ((Order_Too_Large, 0, 0, "", "", 0, Count'Last),
         " = 0 is above the limit 18446744073709551615");
      --  Given both float types, when constants are read, then Rust agrees.
      Check_F32;
      Check_F64;
   end Contract;
end Crate_Tests;

with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites; use AUnit.Test_Suites;
with Crate_Tests;

procedure Run_Tests is
   use type AUnit.Status;
   package Caller is new AUnit.Test_Caller (Crate_Tests.Test);
   function Suite return Access_Test_Suite;
   function Suite return Access_Test_Suite is
      Result : constant Access_Test_Suite := new Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create ("crate contract", Crate_Tests.Contract'Access));
      Result.Add_Test
        (Caller.Create
           ("decimal formatting", Crate_Tests.Decimal_Formatting'Access));
      return Result;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Status   : AUnit.Status;
begin
   Status := Run (Reporter);
   Ada.Command_Line.Set_Exit_Status
     (if Status = AUnit.Success
      then Ada.Command_Line.Success
      else Ada.Command_Line.Failure);
end Run_Tests;
