with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Orthopoly;
with Ricemath_Orthopoly_Zernike;

package body Zernike_Tests is
   procedure Replay (T : in out Test) is
      pragma Unreferenced (T);
      package Base is new Ricemath_Orthopoly (Long_Float);
      package Z is new Ricemath_Orthopoly_Zernike (Base);
   begin
      Assert (Z.Zernike_Radial (0, 0, 0.0).Value = 1.0, "piston");
   end Replay;
end Zernike_Tests;
