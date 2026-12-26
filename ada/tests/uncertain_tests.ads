with AUnit.Test_Fixtures;

--  Checks of Ricemath_Orthopoly_Uncertain (measured overloads).

package Uncertain_Tests
  with SPARK_Mode => Off
is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Reference (T : in out Test);
   procedure Correlated_And_Exact (T : in out Test);
   procedure Invalid_Inputs (T : in out Test);
   procedure Range_Warning (T : in out Test);
   procedure Unavailable (T : in out Test);
   procedure Recurrence_Gradient (T : in out Test);
   procedure Recurrence_Invalid (T : in out Test);
end Uncertain_Tests;
