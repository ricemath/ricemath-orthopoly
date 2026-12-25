with Ricemath_Orthopoly_Checks;
with Ricemath_Orthopoly_Errors;
with Ricemath_Orthopoly_Floats;
with Ricemath_Orthopoly_Jacobi;

package body Ricemath_Orthopoly_Zernike is
   package Checks is new Ricemath_Orthopoly_Checks (Base);
   package F is new Ricemath_Orthopoly_Floats (Base.Real);
   package J is new Ricemath_Orthopoly_Jacobi (Base);
   subtype Real is Base.Real;
   use type Real;
   use type Ricemath_Orthopoly_Errors.Status_Kind;

   type Triple is record
      Z, Zx, Zy : Real;
   end record;

   function Bad (Item : Base.Error) return Base.Value_Result
   is (Success => False, Failure => Item);

   function Sign_Pow (K : Natural) return Real
   is (if K mod 2 = 0 then 1.0 else -1.0);

   function Powu (B : Real; E : Natural) return Real;
   function Powu (B : Real; E : Natural) return Real is
      Base_Value : Real := B;
      Result     : Real := 1.0;
      Rest       : Natural := E;
   begin
      while Rest > 0 loop
         if Rest mod 2 = 1 then
            Result := Result * Base_Value;
         end if;
         Base_Value := Base_Value * Base_Value;
         Rest := Rest / 2;
      end loop;
      return Result;
   end Powu;

   --  Checks n and m; A is |m| when the result is Okay.
   procedure Check_Nm
     (N : Natural; M : Integer; A : out Natural; Result : out Base.Error);
   procedure Check_Nm
     (N : Natural; M : Integer; A : out Natural; Result : out Base.Error) is
   begin
      A := abs M;
      Result := Checks.Check_Order ("n", Checks.Count (N));
      if not Checks.Is_Ok (Result) then
         return;
      end if;
      if A > N then
         Result := Checks.Invalid ("m", "|m| must be at most n");
      elsif (N - A) mod 2 /= 0 then
         Result := Checks.Invalid ("m", "n - |m| must be even");
      end if;
   end Check_Nm;

   function Check_Rho (Rho : Real) return Base.Error;
   function Check_Rho (Rho : Real) return Base.Error is
      Item : constant Base.Error := Checks.Check_Finite ("rho", Rho);
   begin
      if not Checks.Is_Ok (Item) then
         return Item;
      elsif Rho < 0.0 or else Rho > 1.0 then
         return Checks.Invalid ("rho", "must be in [0, 1]");
      end if;
      return Checks.No_Error;
   end Check_Rho;

   function Check_Disc (X, Y : Real) return Base.Error;
   function Check_Disc (X, Y : Real) return Base.Error is
      Item : Base.Error := Checks.Check_Finite ("x", X);
   begin
      if not Checks.Is_Ok (Item) then
         return Item;
      end if;
      Item := Checks.Check_Finite ("y", Y);
      if not Checks.Is_Ok (Item) then
         return Item;
      end if;
      if F.Hypot (X, Y) > 1.0 then
         return
           Checks.Invalid ("x", "the point (x, y) must be in the unit disc");
      end if;
      return Checks.No_Error;
   end Check_Disc;

   function Norm_Factor (N, A : Natural; Norm : Normalisation) return Real;
   function Norm_Factor (N, A : Natural; Norm : Normalisation) return Real is
   begin
      if Norm = Unit then
         return 1.0;
      end if;
      return F.Sqrt ((if A = 0 then 1.0 else 2.0) * (Real (N) + 1.0));
   end Norm_Factor;

   function Radial (N, A : Natural; Rho : Real) return Base.Value_Result;
   function Radial (N, A : Natural; Rho : Real) return Base.Value_Result is
      K : constant Natural := (N - A) / 2;
      P : constant Base.Value_Result :=
        J.Jacobi_P (K, Real (A), 0.0, 1.0 - 2.0 * Rho * Rho);
   begin
      if not P.Success then
         return P;
      end if;
      return (True, Sign_Pow (K) * Powu (Rho, A) * P.Value);
   end Radial;

   function Zernike_Radial
     (N : Natural; M : Integer; Rho : Real) return Base.Value_Result
   is
      A      : Natural;
      Failed : Base.Error;
   begin
      Check_Nm (N, M, A, Failed);
      if not Checks.Is_Ok (Failed) then
         return Bad (Failed);
      end if;
      Failed := Check_Rho (Rho);
      if not Checks.Is_Ok (Failed) then
         return Bad (Failed);
      end if;
      return Radial (N, A, Rho);
   end Zernike_Radial;

   function Zernike_Radial_With_Derivative
     (N : Natural; M : Integer; Rho : Real) return Base.Derivative_Result
   is
      A      : Natural;
      Failed : Base.Error;
   begin
      Check_Nm (N, M, A, Failed);
      if not Checks.Is_Ok (Failed) then
         return (Success => False, Failure => Failed);
      end if;
      Failed := Check_Rho (Rho);
      if not Checks.Is_Ok (Failed) then
         return (Success => False, Failure => Failed);
      end if;
      declare
         K  : constant Natural := (N - A) / 2;
         PD : constant Base.Derivative_Result :=
           J.Jacobi_P_With_Derivative
             (K, Real (A), 0.0, 1.0 - 2.0 * Rho * Rho);
      begin
         if not PD.Success then
            return PD;
         end if;
         declare
            Sg   : constant Real := Sign_Pow (K);
            Lead : constant Real :=
              (if A /= 0
               then Real (A) * Powu (Rho, A - 1) * PD.Value
               else 0.0);
            D    : constant Real :=
              Sg * (Lead - 4.0 * Powu (Rho, A + 1) * PD.Derivative);
         begin
            return (True, Sg * Powu (Rho, A) * PD.Value, D);
         end;
      end;
   end Zernike_Radial_With_Derivative;

   function Zernike
     (N : Natural; M : Integer; Rho : Real; Theta : Real; Norm : Normalisation)
      return Base.Value_Result
   is
      A      : Natural;
      Failed : Base.Error;
   begin
      Check_Nm (N, M, A, Failed);
      if not Checks.Is_Ok (Failed) then
         return Bad (Failed);
      end if;
      Failed := Check_Rho (Rho);
      if not Checks.Is_Ok (Failed) then
         return Bad (Failed);
      end if;
      Failed := Checks.Check_Finite ("theta", Theta);
      if not Checks.Is_Ok (Failed) then
         return Bad (Failed);
      end if;
      declare
         Rad : constant Base.Value_Result := Radial (N, A, Rho);
      begin
         if not Rad.Success then
            return Rad;
         end if;
         declare
            R   : constant Real := Rad.Value * Norm_Factor (N, A, Norm);
            Arg : constant Real := Real (A) * Theta;
         begin
            if M = 0 then
               return (True, R);
            elsif M > 0 then
               return (True, R * F.Cos (Arg));
            end if;
            return (True, R * F.Sin (Arg));
         end;
      end;
   end Zernike;

   function Term_Xy
     (N, A : Natural; M : Integer; X, Y : Real; Norm : Normalisation)
      return Triple;
   function Term_Xy
     (N, A : Natural; M : Integer; X, Y : Real; Norm : Normalisation)
      return Triple
   is
      K         : constant Natural := (N - A) / 2;
      PD        : constant Base.Derivative_Result :=
        J.Jacobi_P_With_Derivative
          (K, Real (A), 0.0, 1.0 - 2.0 * (X * X + Y * Y));
      Sg        : constant Real := Sign_Pow (K);
      Big       : constant Real := Sg * PD.Value;
      Ds        : constant Real := -2.0 * Sg * PD.Derivative;
      Cr        : Real := 1.0;
      Ci        : Real := 0.0;
      T         : Real;
      Dr        : Real := 1.0;
      Di        : Real := 0.0;
      Fa        : constant Real := Real (A);
      C, Cx, Cy : Real := 0.0;
      Nf        : constant Real := Norm_Factor (N, A, Norm);
   begin
      for I in 2 .. A loop
         T := Cr * X - Ci * Y;
         Ci := Cr * Y + Ci * X;
         Cr := T;
      end loop;
      if A /= 0 then
         Dr := Cr * X - Ci * Y;
         Di := Cr * Y + Ci * X;
      end if;
      if A = 0 then
         C := 1.0;
      elsif M > 0 then
         C := Dr;
         Cx := Fa * Cr;
         Cy := -Fa * Ci;
      else
         C := Di;
         Cx := Fa * Ci;
         Cy := Fa * Cr;
      end if;
      return
        (Nf * Big * C,
         Nf * (Ds * 2.0 * X * C + Big * Cx),
         Nf * (Ds * 2.0 * Y * C + Big * Cy));
   end Term_Xy;

   function Zernike_With_Gradient
     (N : Natural; M : Integer; X : Real; Y : Real; Norm : Normalisation)
      return Gradient_Result
   is
      A      : Natural;
      Failed : Base.Error;
   begin
      Check_Nm (N, M, A, Failed);
      if Checks.Is_Ok (Failed) then
         Failed := Checks.Check_Finite ("y", Y);
      end if;
      if Checks.Is_Ok (Failed) then
         Failed := Check_Disc (X, Y);
      end if;
      if not Checks.Is_Ok (Failed) then
         return (Success => False, Failure => Failed);
      end if;
      declare
         T : constant Triple := Term_Xy (N, A, M, X, Y, Norm);
      begin
         return (True, T.Z, T.Zx, T.Zy);
      end;
   end Zernike_With_Gradient;

   --  Integer square root, rounded down.
   function Isqrt (V : Long_Long_Integer) return Long_Long_Integer;
   function Isqrt (V : Long_Long_Integer) return Long_Long_Integer is
      R : Long_Long_Integer :=
        Long_Long_Integer (Real'Floor (F.Sqrt (Real (V))));
   begin
      while R * R > V loop
         R := R - 1;
      end loop;
      while (R + 1) * (R + 1) <= V loop
         R := R + 1;
      end loop;
      return R;
   end Isqrt;

   function Block_Of (Idx : Natural) return Natural
   is (Natural ((Isqrt (8 * Long_Long_Integer (Idx) + 1) - 1) / 2));

   function Limit_N (N : Natural) return Base.Error
   is (if N > Base.Max_Order
       then
         (Ricemath_Orthopoly_Errors.Order_Too_Large,
          1,
          0,
          "j",
          "",
          Checks.Count (N),
          Checks.Count (Base.Max_Order))
       else Checks.No_Error);

   function Osa_To_Nm (J : Natural) return Order_Result is
      N      : constant Natural := Block_Of (J);
      Failed : constant Base.Error := Limit_N (N);
   begin
      if not Checks.Is_Ok (Failed) then
         return (Success => False, Failure => Failed);
      end if;
      return (True, N, 2 * J - N * (N + 2));
   end Osa_To_Nm;

   function Nm_To_Osa (N : Natural; M : Integer) return Index_Result is
      A      : Natural;
      Failed : Base.Error;
   begin
      Check_Nm (N, M, A, Failed);
      if not Checks.Is_Ok (Failed) then
         return (Success => False, Failure => Failed);
      end if;
      return (True, (N * (N + 2) + M) / 2);
   end Nm_To_Osa;

   function Noll_To_Nm (J : Natural) return Order_Result is
   begin
      if J < 1 then
         return
           (Success => False,
            Failure => Checks.Invalid ("j", "the Noll index starts at 1"));
      end if;
      declare
         P0     : constant Natural := J - 1;
         N      : constant Natural := Block_Of (P0);
         Failed : constant Base.Error := Limit_N (N);
      begin
         if not Checks.Is_Ok (Failed) then
            return (Success => False, Failure => Failed);
         end if;
         declare
            P : constant Natural := P0 - N * (N + 1) / 2;
            A : constant Natural :=
              (if N mod 2 = 0 then 2 * ((P + 1) / 2) else 2 * (P / 2) + 1);
         begin
            return (True, N, (if A /= 0 and then J mod 2 /= 0 then -A else A));
         end;
      end;
   end Noll_To_Nm;

   function Nm_To_Noll (N : Natural; M : Integer) return Index_Result is
      A      : Natural;
      Failed : Base.Error;
   begin
      Check_Nm (N, M, A, Failed);
      if not Checks.Is_Ok (Failed) then
         return (Success => False, Failure => Failed);
      end if;
      declare
         Base_Index : constant Natural := N * (N + 1) / 2;
         First      : constant Natural := Base_Index + A;
      begin
         if A = 0 then
            return (True, Base_Index + 1);
         elsif (First mod 2 = 0) = (M > 0) then
            return (True, First);
         end if;
         return (True, First + 1);
      end;
   end Nm_To_Noll;

   function Term_Nm (Order : Index_Order; I : Natural) return Order_Result;
   function Term_Nm (Order : Index_Order; I : Natural) return Order_Result is
   begin
      return (if Order = Osa then Osa_To_Nm (I) else Noll_To_Nm (I + 1));
   end Term_Nm;

   function Check_Coeffs (Coeffs : Base.Real_Array) return Base.Error;
   function Check_Coeffs (Coeffs : Base.Real_Array) return Base.Error is
      Item : constant Base.Error :=
        Checks.Check_Slice ("coeffs", Coeffs'Length, 0);
   begin
      if not Checks.Is_Ok (Item) then
         return Item;
      end if;
      for C of Coeffs loop
         if not Checks.Is_Ok (Checks.Check_Finite ("coeffs", C)) then
            return Checks.Invalid ("coeffs", "must be finite");
         end if;
      end loop;
      return Checks.No_Error;
   end Check_Coeffs;

   function Zernike_Wavefront
     (Coeffs : Base.Real_Array;
      Order  : Index_Order;
      Norm   : Normalisation;
      Rho    : Real;
      Theta  : Real) return Base.Value_Result
   is
      Failed : Base.Error := Check_Coeffs (Coeffs);
      Sum    : Real := 0.0;
   begin
      if Checks.Is_Ok (Failed) then
         Failed := Check_Rho (Rho);
      end if;
      if Checks.Is_Ok (Failed) then
         Failed := Checks.Check_Finite ("theta", Theta);
      end if;
      if not Checks.Is_Ok (Failed) then
         return Bad (Failed);
      end if;
      for I in 0 .. Coeffs'Length - 1 loop
         declare
            T : constant Order_Result := Term_Nm (Order, I);
         begin
            if not T.Success then
               return Bad (T.Failure);
            end if;
            declare
               Z : constant Base.Value_Result :=
                 Zernike (T.N, T.M, Rho, Theta, Norm);
            begin
               if not Z.Success then
                  return Z;
               end if;
               Sum := Sum + Coeffs (Coeffs'First + I) * Z.Value;
            end;
         end;
      end loop;
      return (True, Sum);
   end Zernike_Wavefront;

   function Zernike_Wavefront_With_Gradient
     (Coeffs : Base.Real_Array;
      Order  : Index_Order;
      Norm   : Normalisation;
      X      : Real;
      Y      : Real) return Gradient_Result
   is
      Failed    : Base.Error := Check_Coeffs (Coeffs);
      W, Wx, Wy : Real := 0.0;
   begin
      if Checks.Is_Ok (Failed) then
         Failed := Checks.Check_Finite ("y", Y);
      end if;
      if Checks.Is_Ok (Failed) then
         Failed := Check_Disc (X, Y);
      end if;
      if not Checks.Is_Ok (Failed) then
         return (Success => False, Failure => Failed);
      end if;
      for I in 0 .. Coeffs'Length - 1 loop
         declare
            T : constant Order_Result := Term_Nm (Order, I);
         begin
            if not T.Success then
               return (Success => False, Failure => T.Failure);
            end if;
            declare
               C : constant Real := Coeffs (Coeffs'First + I);
               Z : constant Triple := Term_Xy (T.N, abs T.M, T.M, X, Y, Norm);
            begin
               W := W + C * Z.Z;
               Wx := Wx + C * Z.Zx;
               Wy := Wy + C * Z.Zy;
            end;
         end;
      end loop;
      return (True, W, Wx, Wy);
   end Zernike_Wavefront_With_Gradient;

   --  Zernike_Fit_Check validates the inputs of Zernike_Fit.
   procedure Fit_Check
     (Order       : Index_Order;
      Xs          : Base.Real_Array;
      Ys          : Base.Real_Array;
      Values      : Base.Real_Array;
      Nc          : Natural;
      Work_Length : Natural;
      Result      : out Base.Error);
   procedure Fit_Check
     (Order       : Index_Order;
      Xs          : Base.Real_Array;
      Ys          : Base.Real_Array;
      Values      : Base.Real_Array;
      Nc          : Natural;
      Work_Length : Natural;
      Result      : out Base.Error)
   is
      Np : constant Natural := Xs'Length;
   begin
      Result := Checks.Check_Slice ("coeffs", Nc, 0);
      if Checks.Is_Ok (Result) then
         Result := Checks.Check_Slice ("xs", Np, 0);
      end if;
      if Checks.Is_Ok (Result) then
         Result := Checks.Check_Len ("ys", Ys'Length, Np);
      end if;
      if Checks.Is_Ok (Result) then
         Result := Checks.Check_Len ("values", Values'Length, Np);
      end if;
      if Checks.Is_Ok (Result) and then Work_Length < Zernike_Fit_Work_Len (Nc)
      then
         Result :=
           (Ricemath_Orthopoly_Errors.Length_Mismatch,
            4,
            0,
            "work",
            "",
            Checks.Count (Zernike_Fit_Work_Len (Nc)),
            Checks.Count (Work_Length));
      end if;
      if Checks.Is_Ok (Result) and then Np < Nc then
         Result := Checks.Invalid ("points", "fewer points than coefficients");
      end if;
      if not Checks.Is_Ok (Result) then
         return;
      end if;
      for K in 0 .. Np - 1 loop
         Result := Check_Disc (Xs (Xs'First + K), Ys (Ys'First + K));
         if not Checks.Is_Ok (Result) then
            return;
         end if;
         if not Checks.Is_Ok
                  (Checks.Check_Finite ("values", Values (Values'First + K)))
         then
            Result := Checks.Invalid ("values", "must be finite");
            return;
         end if;
      end loop;
      --  The order check of every term comes before any write to Coeffs.
      for I in 0 .. Nc - 1 loop
         declare
            T : constant Order_Result := Term_Nm (Order, I);
         begin
            if not T.Success then
               Result := T.Failure;
               return;
            end if;
         end;
      end loop;
   end Fit_Check;

   procedure Zernike_Fit
     (Order  : Index_Order;
      Norm   : Normalisation;
      Xs     : Base.Real_Array;
      Ys     : Base.Real_Array;
      Values : Base.Real_Array;
      Coeffs : in out Base.Real_Array;
      Work   : in out Base.Real_Array;
      Result : out Base.Error)
   is
      Nc : constant Natural := Coeffs'Length;
      Np : constant Natural := Xs'Length;
      W0 : constant Natural := Work'First;
      D0 : constant Natural := W0 + Nc * Nc;
      R0 : constant Natural := D0 + Nc;

      function Rm (I, K : Natural) return Natural
      is (W0 + I * Nc + K);
   begin
      Fit_Check (Order, Xs, Ys, Values, Coeffs'Length, Work'Length, Result);
      if not Checks.Is_Ok (Result) then
         return;
      end if;
      Work (W0 .. W0 + Zernike_Fit_Work_Len (Nc) - 1) := [others => 0.0];
      for K in 0 .. Np - 1 loop
         for I in 0 .. Nc - 1 loop
            declare
               T : constant Order_Result := Term_Nm (Order, I);
            begin
               Work (R0 + I) :=
                 Term_Xy
                   (T.N,
                    abs T.M,
                    T.M,
                    Xs (Xs'First + K),
                    Ys (Ys'First + K),
                    Norm)
                   .Z;
            end;
         end loop;
         declare
            B : Real := Values (Values'First + K);
         begin
            for I in 0 .. Nc - 1 loop
               declare
                  Ai : constant Real := Work (R0 + I);
               begin
                  if Ai /= 0.0 then
                     declare
                        H   : constant Real := F.Hypot (Work (Rm (I, I)), Ai);
                        C   : constant Real := Work (Rm (I, I)) / H;
                        S   : constant Real := Ai / H;
                        Old : constant Real := Work (D0 + I);
                     begin
                        Work (Rm (I, I)) := H;
                        for Col in I + 1 .. Nc - 1 loop
                           declare
                              P : constant Real := Work (Rm (I, Col));
                              Q : constant Real := Work (R0 + Col);
                           begin
                              Work (Rm (I, Col)) := C * P + S * Q;
                              Work (R0 + Col) := C * Q - S * P;
                           end;
                        end loop;
                        Work (D0 + I) := C * Old + S * B;
                        B := C * B - S * Old;
                     end;
                  end if;
               end;
            end loop;
         end;
      end loop;
      declare
         Scale : Real := 0.0;
         Tol   : Real;
         Out_C : Base.Real_Array (0 .. Nc - 1) := [others => 0.0];
      begin
         for I in 0 .. Nc - 1 loop
            Scale := F.Maximum (Scale, abs Work (Rm (I, I)));
         end loop;
         Tol := Scale * Base.Epsilon * Real (Nc);
         for I in reverse 0 .. Nc - 1 loop
            declare
               Sum : Real := Work (D0 + I);
               Rii : constant Real := Work (Rm (I, I));
            begin
               for Col in I + 1 .. Nc - 1 loop
                  Sum := Sum - Work (Rm (I, Col)) * Out_C (Col);
               end loop;
               if abs Rii <= Tol then
                  Result :=
                    Checks.Invalid
                      ("points", "the points do not fix the coefficients");
                  return;
               end if;
               Out_C (I) := Sum / Rii;
            end;
         end loop;
         for I in 0 .. Nc - 1 loop
            Coeffs (Coeffs'First + I) := Out_C (I);
         end loop;
      end;
   end Zernike_Fit;

   function Mean_Square
     (Coeffs : Base.Real_Array;
      Order  : Index_Order;
      Norm   : Normalisation;
      Skip   : Boolean) return Base.Value_Result;
   function Mean_Square
     (Coeffs : Base.Real_Array;
      Order  : Index_Order;
      Norm   : Normalisation;
      Skip   : Boolean) return Base.Value_Result
   is
      Failed : constant Base.Error := Check_Coeffs (Coeffs);
      Sum    : Real := 0.0;
   begin
      if not Checks.Is_Ok (Failed) then
         return Bad (Failed);
      end if;
      for I in 0 .. Coeffs'Length - 1 loop
         declare
            T : constant Order_Result := Term_Nm (Order, I);
         begin
            if not T.Success then
               return Bad (T.Failure);
            end if;
            if not (Skip and then T.N = 0) then
               declare
                  C : constant Real := Coeffs (Coeffs'First + I);
                  W : constant Real :=
                    (if Norm = Unit
                     then
                       1.0
                       / ((if T.M = 0 then 1.0 else 2.0) * (Real (T.N) + 1.0))
                     else 1.0);
               begin
                  Sum := Sum + C * C * W;
               end;
            end if;
         end;
      end loop;
      return (True, F.Sqrt (Sum));
   end Mean_Square;

   function Zernike_Rms
     (Coeffs : Base.Real_Array; Order : Index_Order; Norm : Normalisation)
      return Base.Value_Result
   is (Mean_Square (Coeffs, Order, Norm, True));

   function Zernike_Rms_Total
     (Coeffs : Base.Real_Array; Order : Index_Order; Norm : Normalisation)
      return Base.Value_Result
   is (Mean_Square (Coeffs, Order, Norm, False));
end Ricemath_Orthopoly_Zernike;
