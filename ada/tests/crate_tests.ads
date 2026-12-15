with AUnit.Test_Fixtures;

package Crate_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Contract (T : in out Test);
end Crate_Tests;
