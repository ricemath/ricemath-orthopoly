with AUnit.Test_Fixtures;

--  Fixture replay and ports of the Rust tests of chebyshev.rs and discrete.rs.

package Chebyshev_Discrete_Tests
  with
    SPARK_Mode => Off
    --  Native floating assertions are outside SPARK.
is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Chebyshev (T : in out Test);
   procedure Discrete (T : in out Test);
end Chebyshev_Discrete_Tests;
