with Ricemath_Orthopoly_Floats;

package body Fixture_Replay is
   package F is new Ricemath_Orthopoly_Floats (Long_Float);
   function Matches (Actual, Oracle, Bound : Long_Float) return Boolean
   is (if F.Is_Nan (Actual)
         or else F.Is_Nan (Oracle)
         or else Bound < 0.0
         or else F.Is_Nan (Bound)
       then False
       elsif not F.Is_Finite (Oracle)
       then Actual = Oracle
       else F.Is_Finite (Actual) and then abs (Actual - Oracle) <= Bound);
   function Check_Row
     (Item                                       : Fixture_Reader.Table;
      Row                                        : Positive;
      Actual                                     : Real;
      Oracle_Column, Scale_Column, Factor_Column : String;
      Route_X_Column                             : String := "") return Boolean
   is
      use Fixture_Reader;
      function Get (Name : String) return Long_Float
      is (Number (Field (Item, Row, Name)));
      Oracle    : constant Long_Float := Get (Oracle_Column);
      Bound     : constant Long_Float :=
        Get (Factor_Column)
        * Long_Float (Real'Model_Epsilon)
        * Get (Scale_Column);
      Reference : Optional_Value;
   begin
      if not Matches (Long_Float (Actual), Oracle, Bound) then
         return False;
      elsif Route_X_Column /= "" then
         Reference := Optional_Number (Field (Item, Row, Route_X_Column));
         if Reference.Present then
            return
              Matches
                (Long_Float (Actual),
                 Reference.Value,
                 Bound + abs (Reference.Value - Oracle));
         end if;
      end if;
      return True;
   end Check_Row;
end Fixture_Replay;
