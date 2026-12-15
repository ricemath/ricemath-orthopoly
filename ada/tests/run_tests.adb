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
