with AUnit.Test_Fixtures;

--  Float assertions use native arithmetic, outside SPARK.

package Helper_Tests
  with SPARK_Mode => Off
is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Fixtures (T : in out Test);
   procedure Floats (T : in out Test);
   procedure Guards (T : in out Test);
end Helper_Tests;
