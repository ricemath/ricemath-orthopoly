package body Ricemath_Orthopoly_Checks is
   use Ricemath_Orthopoly_Errors;
   use type Base.Real;

   function Check_Order (Name : String; N : Count) return Error
   is (if N <= Count (Base.Max_Order)
       then No_Error
       else
         (Order_Too_Large,
          Name'Length,
          0,
          Name,
          "",
          N,
          Count (Base.Max_Order)));

   function Check_Finite (Name : String; Value : Base.Real) return Error
   is (if abs Value <= Base.Max
       then No_Error
       else Invalid (Name, "must be finite"));

   function Check_Slice (Name : String; Length, Extra : Natural) return Error
   is (if Length = 0
       then (Empty_Slice, Name'Length, 0, Name, "")
       else Check_Order (Name, Count (Length - Natural'Min (Extra, Length))));

   function Check_Len (Name : String; Found, Expected : Natural) return Error
   is (if Found = Expected
       then No_Error
       else
         (Length_Mismatch,
          Name'Length,
          0,
          Name,
          "",
          Count (Expected),
          Count (Found)));
end Ricemath_Orthopoly_Checks;
