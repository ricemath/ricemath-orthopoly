with AUnit.Test_Fixtures;

--  Fixture replay and invalid-input checks of the associated Legendre port.

package Assoc_Legendre_Tests
  with
    SPARK_Mode => Off
    --  Native floating assertions are outside SPARK.
is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Replay (T : in out Test);
end Assoc_Legendre_Tests;
