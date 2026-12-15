package body Ricemath_Orthopoly_Recur is
   use type Base.Real;

   function Finite (X : Real) return Boolean;
   function Negative (X : Real) return Boolean;
   function Infinity
     (Last : Real;
      K, N : Natural;
      X    : Real;
      Coef : not null access function (K : Natural) return Coefficients)
      return Real;
   function Finite (X : Real) return Boolean
   is (abs X <= Real'Last);

   function Negative (X : Real) return Boolean
   is (Real'Copy_Sign (1.0, X) < 0.0);

   --  The infinity that the steps K .. N - 1 reach; its sign follows the
   --  sign of the last finite term and of each factor A x + B.
   function Infinity
     (Last : Real;
      K, N : Natural;
      X    : Real;
      Coef : not null access function (K : Natural) return Coefficients)
      return Real
   is
      Sign : Boolean := Negative (Last);
      Item : Coefficients;
   begin
      for J in K .. N - 1 loop
         Item := Coef (J);
         if Negative (Item.A * X + Item.B) then
            Sign := not Sign;
         end if;
      end loop;
      return (if Sign then -Base.Infinity else Base.Infinity);
   end Infinity;

   function Value
     (N    : Natural;
      X    : Real;
      Coef : not null access function (K : Natural) return Coefficients)
      return Real
   is
      P0   : Real := 0.0;
      P1   : Real := 1.0;
      P2   : Real;
      Item : Coefficients;
   begin
      for K in 0 .. N - 1 loop
         Item := Coef (K);
         P2 := (Item.A * X + Item.B) * P1 - Item.C * P0;
         if not Finite (P2) then
            return Infinity (P1, K, N, X, Coef);
         end if;
         P0 := P1;
         P1 := P2;
      end loop;
      return P1;
   end Value;

   procedure Value_And_Derivative
     (N           : Natural;
      X           : Real;
      Coef        : not null access function (K : Natural) return Coefficients;
      Item, Slope : out Real)
   is
      P0     : Real := 0.0;
      P1     : Real := 1.0;
      D0     : Real := 0.0;
      D1     : Real := 0.0;
      P2, D2 : Real;
      G      : Real;
      Step   : Coefficients;
   begin
      for K in 0 .. N - 1 loop
         Step := Coef (K);
         G := Step.A * X + Step.B;
         P2 := G * P1 - Step.C * P0;
         D2 := Step.A * P1 + G * D1 - Step.C * D0;
         if not (Finite (P2) and then Finite (D2)) then
            --  The slope overflows; the value may still be finite.
            Slope := Infinity ((if D1 = 0.0 then P1 else D1), K, N, X, Coef);
            if Finite (P2) then
               Item := P2;
               P0 := P1;
               P1 := P2;
               for J in K + 1 .. N - 1 loop
                  Step := Coef (J);
                  P2 := (Step.A * X + Step.B) * P1 - Step.C * P0;
                  if not Finite (P2) then
                     Item := Infinity (P1, J, N, X, Coef);
                     exit;
                  end if;
                  P0 := P1;
                  P1 := P2;
                  Item := P1;
               end loop;
            else
               Item := Infinity (P1, K, N, X, Coef);
            end if;
            return;
         end if;
         P0 := P1;
         P1 := P2;
         D0 := D1;
         D1 := D2;
      end loop;
      Item := P1;
      Slope := D1;
   end Value_And_Derivative;

   procedure Fill
     (X      : Real;
      Values : in out Base.Real_Array;
      Coef   : not null access function (K : Natural) return Coefficients)
   is
      P0    : Real := 0.0;
      P1    : Real := 1.0;
      P2    : Real;
      Step  : Coefficients;
      First : constant Natural := Values'First;
   begin
      if Values'Length = 0 then
         return;
      end if;
      Values (First) := 1.0;
      for K in 0 .. Values'Length - 2 loop
         Step := Coef (K);
         P2 := (Step.A * X + Step.B) * P1 - Step.C * P0;
         if not Finite (P2) then
            for J in K .. Values'Length - 2 loop
               Values (First + J + 1) := Infinity (P1, K, J + 1, X, Coef);
            end loop;
            return;
         end if;
         Values (First + K + 1) := P2;
         P0 := P1;
         P1 := P2;
      end loop;
   end Fill;
end Ricemath_Orthopoly_Recur;
