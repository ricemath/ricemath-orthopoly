with AUnit.Test_Fixtures;

package Contracts
  with SPARK_Mode => Off
is
   --  AUnit owns the test objects and reports failures with exceptions.
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Error_Text (T : in out Test);
   procedure Constants (T : in out Test);
end Contracts;
