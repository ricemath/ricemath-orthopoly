with Ricemath_Orthopoly_Checks;
with Ricemath_Orthopoly_Recur;

package body Ricemath_Orthopoly_Chebyshev is
   package Checks is new Ricemath_Orthopoly_Checks (Base);
   package Recur is new Ricemath_Orthopoly_Recur (Base);
   subtype Real is Base.Real;
   type Coefficient_Function is
     not null access function (K : Natural) return Recur.Coefficients;

   function Coef_T (K : Natural) return Recur.Coefficients;
   function Coef_U (K : Natural) return Recur.Coefficients;
   function Check (N : Natural; X : Real) return Base.Error;
   function Check_All (X : Real; Length : Natural) return Base.Error;
   function Scalar
     (N : Natural; X : Real; Coef : Coefficient_Function)
      return Base.Value_Result;
   function Pair
     (N : Natural; X : Real; Coef : Coefficient_Function)
      return Base.Derivative_Result;
   procedure Fill_All
     (X      : Real;
      Values : in out Base.Real_Array;
      Coef   : Coefficient_Function;
      Result : out Base.Error);

   --  DLMF Table 18.9.1: A(0) = 1 and A(k) = 2 for T; B = 0; C = 1.
   function Coef_T (K : Natural) return Recur.Coefficients
   is ((if K = 0 then Base.One else Base.Two), Base.Zero, Base.One);

   --  DLMF Table 18.9.1: A(k) = 2, B = 0, C = 1 for U.
   function Coef_U (K : Natural) return Recur.Coefficients
   is (Base.Two, Base.Zero, Base.One);

   function Check (N : Natural; X : Real) return Base.Error is
      Item : constant Base.Error := Checks.Check_Order ("n", Checks.Count (N));
   begin
      return
        (if Checks.Is_Ok (Item) then Checks.Check_Finite ("x", X) else Item);
   end Check;

   function Check_All (X : Real; Length : Natural) return Base.Error is
      Item : constant Base.Error := Checks.Check_Slice ("out", Length, 1);
   begin
      return
        (if Checks.Is_Ok (Item) then Checks.Check_Finite ("x", X) else Item);
   end Check_All;

   function Scalar
     (N : Natural; X : Real; Coef : Coefficient_Function)
      return Base.Value_Result
   is
      Item : constant Base.Error := Check (N, X);
   begin
      if Checks.Is_Ok (Item) then
         return (Success => True, Value => Recur.Value (N, X, Coef));
      end if;
      return (Success => False, Failure => Item);
   end Scalar;

   function Pair
     (N : Natural; X : Real; Coef : Coefficient_Function)
      return Base.Derivative_Result
   is
      Item         : constant Base.Error := Check (N, X);
      Value, Slope : Real;
   begin
      if not Checks.Is_Ok (Item) then
         return (Success => False, Failure => Item);
      end if;
      Recur.Value_And_Derivative (N, X, Coef, Value, Slope);
      return (Success => True, Value => Value, Derivative => Slope);
   end Pair;

   procedure Fill_All
     (X      : Real;
      Values : in out Base.Real_Array;
      Coef   : Coefficient_Function;
      Result : out Base.Error) is
   begin
      Result := Check_All (X, Values'Length);
      if Checks.Is_Ok (Result) then
         Recur.Fill (X, Values, Coef);
      end if;
   end Fill_All;

   function Chebyshev_T
     (N : Natural; X : Base.Real) return Base.Value_Result
   is (Scalar (N, X, Coef_T'Access));

   function Chebyshev_T_With_Derivative
     (N : Natural; X : Base.Real) return Base.Derivative_Result
   is (Pair (N, X, Coef_T'Access));

   procedure Chebyshev_T_All
     (X : Base.Real; Values : in out Base.Real_Array; Result : out Base.Error)
   is
   begin
      Fill_All (X, Values, Coef_T'Access, Result);
   end Chebyshev_T_All;

   function Chebyshev_U
     (N : Natural; X : Base.Real) return Base.Value_Result
   is (Scalar (N, X, Coef_U'Access));

   function Chebyshev_U_With_Derivative
     (N : Natural; X : Base.Real) return Base.Derivative_Result
   is (Pair (N, X, Coef_U'Access));

   procedure Chebyshev_U_All
     (X : Base.Real; Values : in out Base.Real_Array; Result : out Base.Error)
   is
   begin
      Fill_All (X, Values, Coef_U'Access, Result);
   end Chebyshev_U_All;
end Ricemath_Orthopoly_Chebyshev;
