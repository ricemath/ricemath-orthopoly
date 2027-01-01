with AUnit.Test_Fixtures;

--  Native floating assertions are outside SPARK.

package Zernike_Tests
  with SPARK_Mode => Off
is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Replay (T : in out Test);
end Zernike_Tests;
