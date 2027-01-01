with Ricemath_Orthopoly_Checks;
with Ricemath_Orthopoly_Recurrence;

package body Ricemath_Orthopoly_Family is
   package C is new Ricemath_Orthopoly_Checks (Base);
   package R is new Ricemath_Orthopoly_Recurrence (Base);
   use type Base.Real;

   function Family_Check (Item : Base.Family) return Base.Error is
   begin
      return R.Check_Family (Item);
   end Family_Check;

   procedure Family_Is_Symmetric
     (Item : Base.Family; Symmetric : out Boolean; Result : out Base.Error) is
   begin
      Result := Family_Check (Item);
      Symmetric := False;
      if C.Is_Ok (Result) then
         Symmetric :=
           (case Item.Kind is
              when Base.Laguerre => False,
              when Base.Jacobi   => Item.Alpha = Item.Beta,
              when others        => True);
      end if;
   end Family_Is_Symmetric;

   procedure Family_Support
     (Item         : Base.Family;
      Lower, Upper : out Base.Real;
      Result       : out Base.Error) is
   begin
      Result := Family_Check (Item);
      Lower := 0.0;
      Upper := 0.0;
      if C.Is_Ok (Result) then
         case Item.Kind is
            when Base.Hermite_H | Base.Hermite_He =>
               Lower := -Base.Infinity;
               Upper := Base.Infinity;

            when Base.Laguerre                    =>
               Upper := Base.Infinity;

            when others                           =>
               Lower := -1.0;
               Upper := 1.0;
         end case;
      end if;
   end Family_Support;
end Ricemath_Orthopoly_Family;
