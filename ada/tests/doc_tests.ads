with AUnit.Test_Fixtures;

--  Checks of docs/ada.md, ada/alire.toml and the example program.

package Doc_Tests
  with SPARK_Mode => Off
is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Example (T : in out Test);
   procedure Alire (T : in out Test);
   procedure Functions (T : in out Test);
end Doc_Tests;
