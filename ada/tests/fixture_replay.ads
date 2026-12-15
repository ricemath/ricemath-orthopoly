with Fixture_Reader;

generic
   type Real is digits <>;
   --  Fixture bounds use binary64 floating arithmetic, outside SPARK.
package Fixture_Replay with SPARK_Mode => Off is
   function Matches (Actual, Oracle, Bound : Long_Float) return Boolean;
   function Check_Row
     (Item                                       : Fixture_Reader.Table;
      Row                                        : Positive;
      Actual                                     : Real;
      Oracle, Scale, Factor : String;
      Route_X                             : String := "")
      return Boolean;
end Fixture_Replay;
