with Ricemath_Orthopoly;

--  Native float parameters and infinite support endpoints are outside SPARK.

generic
   with package Base is new Ricemath_Orthopoly (<>);
package Ricemath_Orthopoly_Family with SPARK_Mode => Off is
   function Family_Check (Item : Base.Family) return Base.Error;
   --  Symmetry and support report the family without parameter validation.
   procedure Family_Is_Symmetric
     (Item : Base.Family; Symmetric : out Boolean; Result : out Base.Error);
   procedure Family_Support
     (Item         : Base.Family;
      Lower, Upper : out Base.Real;
      Result       : out Base.Error);
end Ricemath_Orthopoly_Family;
