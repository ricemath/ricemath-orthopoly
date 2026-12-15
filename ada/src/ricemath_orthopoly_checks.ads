with Ricemath_Orthopoly;
with Ricemath_Orthopoly_Errors;

--  Input checks of the crate. Each function returns an error value, which has
--  kind Okay when the input is good. The text of each error is the Rust text.

generic
   with package Base is new Ricemath_Orthopoly (<>);
package Ricemath_Orthopoly_Checks with
    SPARK_Mode => Off
    --  Float values and error records are outside SPARK.
is
   use type Ricemath_Orthopoly_Errors.Status_Kind;
   subtype Error is Base.Error;
   subtype Count is Ricemath_Orthopoly_Errors.Count;
   No_Error : constant Error := (Ricemath_Orthopoly_Errors.Okay, 0, 0, "", "");
   function Is_Ok (Item : Error) return Boolean
   is (Item.Kind = Ricemath_Orthopoly_Errors.Okay);
   function Invalid (Name, Reason : String) return Error
   is (Ricemath_Orthopoly_Errors.Invalid_Input,
       Name'Length,
       Reason'Length,
       Name,
       Reason);
   --  Rust check_order: n above Max_Order gives Order_Too_Large.
   function Check_Order (Name : String; N : Count) return Error;
   --  Rust check_finite: NaN and infinity give Invalid_Input.
   function Check_Finite (Name : String; Value : Base.Real) return Error;
   --  Rust check_slice: empty gives Empty_Slice; Length - Extra is an order.
   function Check_Slice (Name : String; Length, Extra : Natural) return Error;
   --  Rust check_len: a different length gives Length_Mismatch.
   function Check_Len (Name : String; Found, Expected : Natural) return Error;
end Ricemath_Orthopoly_Checks;
