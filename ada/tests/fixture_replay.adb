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
     (Item                  : Fixture_Reader.Table;
      Row                   : Positive;
      Actual                : Real;
      Oracle, Scale, Factor : String;
      Route_X               : String := "") return Boolean
   is
      use Fixture_Reader;
      function Get (Name : String) return Long_Float
      is (Numeric_Field (Item, Row, Name));
      Target : constant Long_Float := Get (Oracle);
      Bound  : constant Long_Float :=
        Get (Factor) * Long_Float (Real'Model_Epsilon) * Get (Scale);

   begin
      if not Matches (Long_Float (Actual), Target, Bound) then
         return False;
      elsif Route_X /= "" then
         declare
            Text : constant String := Field (Item, Row, Route_X);
         begin
            return
              Text = "-"
              or else Matches
                        (Long_Float (Actual),
                         Number (Text),
                         Bound + abs (Number (Text) - Target));
         end;
      end if;
      return True;
   end Check_Row;
end Fixture_Replay;
