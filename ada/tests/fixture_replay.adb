package body Fixture_Replay is
   function Matches (Actual, Oracle, Bound : Long_Float) return Boolean
   is (Bound >= 0.0
       and then (Actual = Oracle
                 or else ((abs Actual <= Long_Float'Last)
                          and then (abs Oracle <= Long_Float'Last)
                          and then abs (Actual - Oracle) <= Bound)));
   function Check_Row
     (Item                  : Fixture_Reader.Table;
      Row                   : Positive;
      Actual                : Real;
      Oracle, Scale, Factor : String) return Boolean
   is
      use Fixture_Reader;
      function Get (Name : String) return Long_Float
      is (Numeric_Field (Item, Row, Name));
      Target : constant Long_Float := Get (Oracle);
      Bound  : constant Long_Float :=
        Get (Factor) * Long_Float (Real'Model_Epsilon) * Get (Scale);
   begin
      return Matches (Long_Float (Actual), Target, Bound);
   end Check_Row;
end Fixture_Replay;
