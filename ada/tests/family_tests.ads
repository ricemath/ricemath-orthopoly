with AUnit.Test_Fixtures;

--  Floating assertions and text parsing are outside SPARK.

package Family_Tests
  with SPARK_Mode => Off
is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Replay (T : in out Test);
end Family_Tests;
