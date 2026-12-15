with Ricemath_Orthopoly_Checks;
with Ricemath_Orthopoly_Floats;

package body Ricemath_Orthopoly_Recurrence is
   package Checks is new Ricemath_Orthopoly_Checks (Base);
   package F is new Ricemath_Orthopoly_Floats (Base.Real);
   subtype Real is Base.Real;
   use type Real;
   pragma Style_Checks ("-s");  --  Private helpers have no separate spec.

   Above_One : constant String := "must be finite and greater than -1";
   Lam_Rule  : constant String :=
     "must be finite, greater than -1/2 and not 0";
   Four      : constant Real := Base.Two * Base.Two;

   --  Rust check_above: finite and above Bound.
   function Above
     (Name : String; Value, Bound : Real; Why : String) return Base.Error
   is (if Checks.Is_Ok (Checks.Check_Finite (Name, Value))
         and then Value > Bound
       then Checks.No_Error
       else Checks.Invalid (Name, Why));

   --  Rust Family::check.
   function Check_Family (Item : Base.Family) return Base.Error is
      A : Base.Error;
   begin
      case Item.Kind is
         when Base.Laguerre   =>
            return Above ("alpha", Item.Alpha, -Base.One, Above_One);

         when Base.Gegenbauer =>
            return
              (if Item.Lambda = Base.Zero
               then Checks.Invalid ("lambda", Lam_Rule)
               else Above ("lambda", Item.Lambda, -Base.Half, Lam_Rule));

         when Base.Jacobi     =>
            A := Above ("alpha", Item.Alpha, -Base.One, Above_One);
            return
              (if Checks.Is_Ok (A)
               then Above ("beta", Item.Beta, -Base.One, Above_One)
               else A);

         when others          =>
            return Checks.No_Error;
      end case;
   end Check_Family;

   --  Jacobi beta(k), same operation order as Rust.
   function Jacobi_Beta (A, B : Real; K : Natural) return Real is
      N : constant Real := Real (K);
      S : constant Real := A + B;
      T : constant Real := Base.Two * N + S;
   begin
      if K = 0 then
         return
           F.Exp
             ((S + Base.One)
              * F.Ln (Base.Two)
              + F.Ln_Gamma (A + Base.One)
              + F.Ln_Gamma (B + Base.One)
              - F.Ln_Gamma (S + Base.Two));
      elsif K = 1 then
         return
           Four
           * (Base.One + A)
           * (Base.One + B)
           / ((Base.Two + S) * (Base.Two + S) * (Real (3) + S));
      end if;
      return
        Four
        * N
        * (N + A)
        * (N + B)
        * (N + S)
        / (T * T * (T + Base.One) * (T - Base.One));
   end Jacobi_Beta;

   --  Gegenbauer beta(k), same operation order as Rust.
   function Gegenbauer_Beta (L : Real; K : Natural) return Real is
      N : constant Real := Real (K);
   begin
      if K = 0 then
         return
           F.Exp
             (Base.Half
              * F.Ln (Base.Pi)
              + F.Ln_Gamma (L + Base.Half)
              - F.Ln_Gamma (L + Base.One));
      elsif K = 1 then
         return Base.One / (Base.Two * (L + Base.One));
      end if;
      return
        N
        * (N + Base.Two * L - Base.One)
        / (Four * (N + L) * (N + L - Base.One));
   end Gegenbauer_Beta;

   --  Rust coefficients: all inputs are checked before this call.
   function Coefficients (Item : Base.Family; K : Natural) return Pair_Result
   is
      N : constant Real := Real (K);
      Z : constant Real := Base.Zero;
      Q : constant Real := Base.One / Four;
      function P (Beta : Real; Alpha : Real := Z) return Pair_Result
      is (True, Alpha, Beta);
   begin
      case Item.Kind is
         when Base.Legendre    =>
            return
              P
                (if K = 0
                 then Base.Two
                 else N * N / (Four * N * N - Base.One));

         when Base.Chebyshev_T =>
            return P (if K = 0 then Base.Pi elsif K = 1 then Base.Half else Q);

         when Base.Chebyshev_U =>
            return P (if K = 0 then Base.Pi * Base.Half else Q);

         when Base.Hermite_H   =>
            return P (if K = 0 then F.Sqrt (Base.Pi) else N * Base.Half);

         when Base.Hermite_He  =>
            return P (if K = 0 then F.Sqrt (Base.Two * Base.Pi) else N);

         when Base.Laguerre    =>
            return
              P
                ((if K = 0
                  then F.Exp (F.Ln_Gamma (Item.Alpha + Base.One))
                  else N * (N + Item.Alpha)),
                 Base.Two * N + Item.Alpha + Base.One);

         when Base.Gegenbauer  =>
            return P (Gegenbauer_Beta (Item.Lambda, K));

         when Base.Jacobi      =>
            declare
               A : constant Real := Item.Alpha;
               B : constant Real := Item.Beta;
               S : constant Real := A + B;
               T : constant Real := Base.Two * N + S;
            begin
               return
                 P
                   (Jacobi_Beta (A, B, K),
                    (if A = B
                     then Z
                     elsif K = 0
                     then (B - A) / (S + Base.Two)
                     else (B - A) * S / (T * (T + Base.Two))));
            end;
      end case;
   end Coefficients;

   function Recurrence_Coefficients
     (Item : Base.Family; K : Natural) return Pair_Result
   is
      Order  : constant Base.Error :=
        Checks.Check_Order ("k", Checks.Count (K));
      Family : constant Base.Error := Check_Family (Item);
   begin
      if not Checks.Is_Ok (Order) then
         return (Success => False, Failure => Order);
      elsif not Checks.Is_Ok (Family) then
         return (Success => False, Failure => Family);
      end if;
      return Coefficients (Item, K);
   end Recurrence_Coefficients;

   procedure Recurrence_Table
     (Item        : Base.Family;
      Alpha, Beta : in out Base.Real_Array;
      Result      : out Base.Error)
   is
      Slice  : constant Base.Error :=
        Checks.Check_Slice ("alpha", Alpha'Length, 1);
      Length : constant Base.Error :=
        Checks.Check_Len ("beta", Beta'Length, Alpha'Length);
   begin
      Result :=
        (if not Checks.Is_Ok (Slice)
         then Slice
         elsif not Checks.Is_Ok (Length)
         then Length
         else Check_Family (Item));
      if Checks.Is_Ok (Result) then
         for K in 0 .. Alpha'Length - 1 loop
            declare
               Pair : constant Pair_Result := Coefficients (Item, K);
            begin
               Alpha (Alpha'First + K) := Pair.Alpha;
               Beta (Beta'First + K) := Pair.Beta;
            end;
         end loop;
      end if;
   end Recurrence_Table;
end Ricemath_Orthopoly_Recurrence;
