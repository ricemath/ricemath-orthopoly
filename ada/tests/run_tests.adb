with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Fixtures;
with Ricemath_Orthopoly;

procedure Run_Tests with SPARK_Mode => Off is
   --  The AUnit harness allocates test cases and reports through exceptions.
   package Contracts
     with SPARK_Mode => Off
   is
      --  AUnit owns the test objects and reports failures with exceptions.
      type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
      procedure Error_Text (T : in out Test);
      procedure Constants (T : in out Test);
   end Contracts;

   package body Contracts is
      use AUnit.Assertions;
      use Ricemath_Orthopoly;

      procedure Check (Actual, Expected : Natural; Message : String);
      procedure Check (Actual, Expected : Natural; Message : String) is
      begin
         Assert (Actual = Expected, Message);
      end Check;
      generic
         type Real is digits <>;
         with package N is new Numerics (Real);
         Bits, Min_Exponent : Integer;
      procedure Float_Constants;
      procedure Float_Constants is
         procedure Check (Actual, Expected : Real; Message : String);
         procedure Check (Actual, Expected : Real; Message : String) is
         begin
            Assert (Actual = Expected, Message);
         end Check;
      begin
         Check (N.Zero, 0.0, "zero");
         Check (N.One, 1.0, "one");
         Check (N.Two, 2.0, "two");
         Check (N.Half, 0.5, "half");
         Check (N.Pi, Real (3.141592653589793), "pi");
         Check (N.Epsilon, 2.0**(1 - Bits), "epsilon");
         Check (N.Max, Real'Last, "max");
         Check (N.Min_Positive, 2.0**Min_Exponent, "min normal");
         Assert (N.Mantissa_Digits = Bits, "significand");
         Assert (N.Infinity > N.Max, "infinity");
      end Float_Constants;
      procedure Single_Constants is new
        Float_Constants (Float, Single, 24, -126);
      procedure Double_Constants is new
        Float_Constants (Long_Float, Double, 53, -1022);

      procedure Error_Text (T : in out Test) is
         pragma Unreferenced (T);
      begin
         --  Given each Rust error, when displayed, then its text agrees.
         Assert
           (Display ((Invalid_Input, 1, 14, "x", "must be finite"))
            = "invalid input x: must be finite",
            "invalid input");
         Assert
           (Display ((Order_Too_Large, 1, 0, "n", "", 9, 8))
            = "n = 9 is above the limit 8",
            "order limit");
         Assert
           (Display ((Length_Mismatch, 7, 0, "weights", "", 4, 3))
            = "slice weights has length 3, it must have length 4",
            "length");
         Assert
           (Display ((Empty_Slice, 3, 0, "out", "")) = "slice out is empty",
            "empty slice");
         Assert
           (Display ((No_Convergence, 0, 2, "", "QL")) = "no convergence: QL",
            "iteration");
         Assert
           (Display ((Order_Too_Large, 0, 0, "", "", 0, 0))
            = " = 0 is above the limit 0",
            "zero has no leading blank");
         Assert
           (Display ((Invalid_Input, 0, 0, "", "")) = "invalid input : ",
            "empty fields");
         Assert
           (Display ((Order_Too_Large, 1, 0, "n", "", 2147483647, 10))
            = "n = 2147483647 is above the limit 10",
            "ten decimal digits");
         Assert (Display ((Success, 0, 0, "", "")) = "", "success");
         Assert
           (Display ((Empty_Slice, 128, 0, [1 .. 128 => 'x'], ""))
            = "slice " & [1 .. 128 => 'x'] & " is empty",
            "full text capacity");
      end Error_Text;

      procedure Constants (T : in out Test) is
         pragma Unreferenced (T);
         File  : Ada.Text_IO.File_Type;
         Found : Boolean := False;
      begin
         --  Given Cargo.toml, when Version is read, then it equals Cargo.
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Line = "version = """ & Version & """" then
                  Found := True;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Found, "Cargo version");
         Check (Max_Order, 2**20, "max order");
         Check (Batch_Chunk, 64, "batch chunk");
         Single_Constants;
         Double_Constants;
      end Constants;
   end Contracts;

   package Caller is new AUnit.Test_Caller (Contracts.Test);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create ("Rust error text", Contracts.Error_Text'Access));
      Result.Add_Test
        (Caller.Create
           ("Rust constants and version", Contracts.Constants'Access));
      return Result;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
