with AUnit.Test_Fixtures;

--  Fixture replay and ports of the Rust tests of gauss_classical.rs and
--  gauss_lobatto.rs.

package Gauss_Classical_Tests
  with
    SPARK_Mode => Off
    --  Native floating assertions are outside SPARK.
is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Replay (T : in out Test);
end Gauss_Classical_Tests;
