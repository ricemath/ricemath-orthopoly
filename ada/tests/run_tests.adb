with AUnit.Test_Fixtures;

package Crate_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Contract (T : in out Test);
end Crate_Tests;

with AUnit.Test_Fixtures;
with Ada.Text_IO;
with AUnit.Assertions;  use AUnit.Assertions;
with Ricemath_Orthopoly;
with Ricemath_Orthopoly_Errors;
with Ricemath_Orthopoly_F32;
with Ricemath_Orthopoly_F64;
with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites; use AUnit.Test_Suites;

package body Crate_Tests is
   generic
      type Real is digits <>;
      Mantissa, Minimum_Exponent, Maximum_Exponent : Integer;
   procedure Check_Constants;

   procedure Check_Constants is
      package Values is new Ricemath_Orthopoly (Real);
      function Equal (Left, Right : Real) return Boolean;
      function Equal (Left, Right : Real) return Boolean
      is (Left = Right);
      function Same (Left, Right : Integer) return Boolean;
      function Same (Left, Right : Integer) return Boolean
      is (Left = Right);
   begin
      Assert (Same (Values.Max_Order, 2**20), "order limit");
      Assert (Same (Values.Batch_Chunk, 64), "batch chunk");
      Assert (Equal (Values.Zero, 0.0), "zero");
      Assert (Equal (Values.One, 1.0), "one");
      Assert (Equal (Values.Two, 2.0), "two");
      Assert (Equal (Values.Half, 0.5), "half");
      Assert (Equal (Values.Pi, Real (Long_Float'(3.141592653589793))), "pi");
      Assert (Equal (Values.Epsilon, 2.0**(1 - Mantissa)), "epsilon");
      Assert
        (Equal
           (Values.Max, (2.0 - 2.0**(1 - Mantissa)) * 2.0**Maximum_Exponent),
         "max");
      Assert (Equal (Values.Min_Positive, 2.0**Minimum_Exponent), "min");
      Assert (Values.Infinity > Values.Max, "infinity");
      Assert (Same (Values.Mantissa_Digits, Mantissa), "mantissa");
   end Check_Constants;

   procedure Check_F32 is new Check_Constants (Float, 24, -126, 127);
   procedure Check_F64 is new Check_Constants (Long_Float, 53, -1022, 1023);

   function Same_Text (Left, Right : String) return Boolean;
   function Same_Text (Left, Right : String) return Boolean
   is (Left = Right);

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
               Found := True;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert
        (Found and then Same_Text (F32.Version, F64.Version), "Cargo version");
      --  Given every Error variant, when formatted,
      --  then Rust Display agrees.
      Assert
        (Text ((Invalid_Input, 1, 14, "x", "must be finite"))
         = "invalid input x: must be finite",
         "invalid input");
      Assert
        (Text ((Order_Too_Large, 1, 0, "n", "", 9, 8))
         = "n = 9 is above the limit 8",
         "order");
      Assert
        (Text ((Length_Mismatch, 7, 0, "weights", "", 4, 3))
         = "slice weights has length 3, it must have length 4",
         "length");
      Assert
        (Text ((Empty_Slice, 3, 0, "out", "")) = "slice out is empty",
         "empty");
      Assert
        (Text ((No_Convergence, 0, 9, "", "iteration"))
         = "no convergence: iteration",
         "convergence");
      Assert
        (Text ((Order_Too_Large, 0, 0, "", "", 0, Count'Last))
         = " = 0 is above the limit 18446744073709551615",
         "count bounds");
      --  Given both float types, when constants are read, then Rust agrees.
      Check_F32;
      Check_F64;
   end Contract;
end Crate_Tests;

with AUnit.Test_Fixtures;
with Ada.Text_IO;
with AUnit.Assertions;  use AUnit.Assertions;
with Ricemath_Orthopoly;
with Ricemath_Orthopoly_Errors;
with Ricemath_Orthopoly_F32;
with Ricemath_Orthopoly_F64;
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
