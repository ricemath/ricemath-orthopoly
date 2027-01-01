with Ricemath_Orthopoly_Checks;
with Ricemath_Orthopoly_Floats;
with Ricemath_Orthopoly_Jacobi;

package body Ricemath_Orthopoly_Zernike is
   package C is new Ricemath_Orthopoly_Checks (Base);
   package F is new Ricemath_Orthopoly_Floats (Base.Real);
   package Jp is new Ricemath_Orthopoly_Jacobi (Base);
   subtype Real is Base.Real;
   use type Real;

   function Check_Nm (N : Natural; M : Integer) return Base.Error;
   function Check_Nm (N : Natural; M : Integer) return Base.Error is
      E : constant Base.Error := C.Check_Order ("n", C.Count (N));
   begin
      if not C.Is_Ok (E) then
         return E;
      elsif Long_Long_Integer (M)
            not in -Long_Long_Integer (N) .. Long_Long_Integer (N)
      then
         return C.Invalid ("m", "|m| must be at most n");
      elsif (N - abs M) mod 2 /= 0 then
         return C.Invalid ("m", "n - |m| must be even");
      end if;
      return C.No_Error;
   end Check_Nm;

   function Check_Rho (Rho : Real) return Base.Error;
   function Check_Rho (Rho : Real) return Base.Error is
   begin
      if not F.Is_Finite (Rho) then
         return C.Invalid ("rho", "must be finite");
      elsif Rho not in 0.0 .. 1.0 then
         return C.Invalid ("rho", "must be in [0, 1]");
      end if;
      return C.No_Error;
   end Check_Rho;

   function Check_Disc (X, Y : Real) return Base.Error;
   function Check_Disc (X, Y : Real) return Base.Error is
      E : Base.Error := C.Check_Finite ("x", X);
   begin
      if C.Is_Ok (E) then
         E := C.Check_Finite ("y", Y);
      end if;
      if C.Is_Ok (E) and then F.Hypot (X, Y) > 1.0 then
         E := C.Invalid ("x", "the point (x, y) must be in the unit disc");
      end if;
      return E;
   end Check_Disc;

   function Factor (N, A : Natural; Norm : Normalisation) return Real;
   function Factor (N, A : Natural; Norm : Normalisation) return Real is
   begin
      return
        (if Norm = Unit
         then 1.0
         else F.Sqrt ((if A = 0 then 1.0 else 2.0) * Real (N + 1)));
   end Factor;

   function Zernike_Radial_With_Derivative
     (N : Natural; M : Integer; Rho : Real) return Base.Derivative_Result
   is
      E        : Base.Error := Check_Nm (N, M);
      P        : Base.Derivative_Result;
      A, K     : Natural;
      Sg, Lead : Real;
   begin
      if C.Is_Ok (E) then
         E := Check_Rho (Rho);
      end if;
      if not C.Is_Ok (E) then
         return (Success => False, Failure => E);
      end if;
      A := abs M;
      K := (N - A) / 2;
      Sg := (if K mod 2 = 0 then 1.0 else -1.0);
      P :=
        Jp.Jacobi_P_With_Derivative (K, Real (A), 0.0, 1.0 - 2.0 * Rho * Rho);
      Lead := (if A = 0 then 0.0 else Real (A) * Rho**(A - 1) * P.Value);
      return
        (True,
         Sg * Rho**A * P.Value,
         Sg * (Lead - 4.0 * Rho**(A + 1) * P.Derivative));
   end Zernike_Radial_With_Derivative;

   function Zernike_Radial
     (N : Natural; M : Integer; Rho : Real) return Base.Value_Result
   is
      P : constant Base.Derivative_Result :=
        Zernike_Radial_With_Derivative (N, M, Rho);
   begin
      return (if P.Success then (True, P.Value) else (False, P.Failure));
   end Zernike_Radial;

   function Zernike
     (N : Natural; M : Integer; Rho, Theta : Real; Norm : Normalisation)
      return Base.Value_Result
   is
      P      : constant Base.Value_Result := Zernike_Radial (N, M, Rho);
      E      : constant Base.Error := C.Check_Finite ("theta", Theta);
      R, Arg : Real;
   begin
      if not P.Success then
         return P;
      elsif not C.Is_Ok (E) then
         return (False, E);
      end if;
      R := P.Value * Factor (N, abs M, Norm);
      Arg := Real (abs M) * Theta;
      return
        (True,
         (if M = 0
          then R
          elsif M > 0
          then R * F.Cos (Arg)
          else R * F.Sin (Arg)));
   end Zernike;

   function Zernike_With_Gradient
     (N : Natural; M : Integer; X, Y : Real; Norm : Normalisation)
      return Gradient_Result
   is
      E                                           : Base.Error :=
        Check_Nm (N, M);
      A, K                                        : Natural;
      P                                           : Base.Derivative_Result;
      Sg, S, Ds, Cr, Ci, Dr, Di, T, V, Vx, Vy, Nf : Real;
   begin
      if C.Is_Ok (E) then
         E := C.Check_Finite ("y", Y);
      end if;
      if C.Is_Ok (E) then
         E := Check_Disc (X, Y);
      end if;
      if not C.Is_Ok (E) then
         return (False, E);
      end if;
      A := abs M;
      K := (N - A) / 2;
      P :=
        Jp.Jacobi_P_With_Derivative
          (K, Real (A), 0.0, 1.0 - 2.0 * (X * X + Y * Y));
      Sg := (if K mod 2 = 0 then 1.0 else -1.0);
      S := Sg * P.Value;
      Ds := -2.0 * Sg * P.Derivative;
      Cr := 1.0;
      Ci := 0.0;
      for I in 1 .. Integer (A) - 1 loop
         T := Cr * X - Ci * Y;
         Ci := Cr * Y + Ci * X;
         Cr := T;
      end loop;
      Dr := Cr * X - Ci * Y;
      Di := Cr * Y + Ci * X;
      if A = 0 then
         V := 1.0;
         Vx := 0.0;
         Vy := 0.0;
      elsif M > 0 then
         V := Dr;
         Vx := Real (A) * Cr;
         Vy := -Real (A) * Ci;
      else
         V := Di;
         Vx := Real (A) * Ci;
         Vy := Real (A) * Cr;
      end if;
      Nf := Factor (N, A, Norm);
      return
        (True,
         Nf * S * V,
         Nf * (Ds * 2.0 * X * V + S * Vx),
         Nf * (Ds * 2.0 * Y * V + S * Vy));
   end Zernike_With_Gradient;

   function Decode (J : Index; Order : Index_Order) return Mode_Result;
   function Decode (J : Index; Order : Index_Order) return Mode_Result is
      Pos       : Index := J;
      Lo        : Index := 0;
      Hi        : Index := Index (Base.Max_Order) + 1;
      Mid, P, A : Index;
      N, M      : Integer;
   begin
      if Order = Noll then
         if J = 0 then
            return (False, C.Invalid ("j", "the Noll index starts at 1"));
         end if;
         Pos := J - 1;
      end if;
      --  Exact binary search; the triangular products fit in Index.
      while Lo < Hi loop
         Mid := (Lo + Hi + 1) / 2;
         if Mid * (Mid + 1) / 2 <= Pos then
            Lo := Mid;
         else
            Hi := Mid - 1;
         end if;
      end loop;
      if Lo > Index (Base.Max_Order) then
         return (False, C.Check_Order ("j", C.Count (Lo)));
      end if;
      N := Integer (Lo);
      P := Pos - Lo * (Lo + 1) / 2;
      if Order = Osa then
         M := Integer (2 * P) - N;
      else
         A := (if N mod 2 = 0 then 2 * ((P + 1) / 2) else 2 * (P / 2) + 1);
         M := Integer (A);
         if J mod 2 = 1 then
            M := -M;
         end if;
      end if;
      return (True, N, M);
   end Decode;

   function Zernike_Osa_To_Nm (J : Index) return Mode_Result is
   begin
      return Decode (J, Osa);
   end Zernike_Osa_To_Nm;

   function Zernike_Noll_To_Nm (J : Index) return Mode_Result is
   begin
      return Decode (J, Noll);
   end Zernike_Noll_To_Nm;

   function Zernike_Nm_To_Osa (N : Natural; M : Integer) return Index_Result is
      E  : constant Base.Error := Check_Nm (N, M);
      Nn : constant Index := Index (N);
   begin
      if not C.Is_Ok (E) then
         return (False, E);
      end if;
      return (True, (Nn * (Nn + 2) + Long_Long_Integer (M)) / 2);
   end Zernike_Nm_To_Osa;

   function Zernike_Nm_To_Noll (N : Natural; M : Integer) return Index_Result
   is
      E     : constant Base.Error := Check_Nm (N, M);
      First : Index;
   begin
      if not C.Is_Ok (E) then
         return (False, E);
      end if;
      First := Index (N) * (Index (N) + 1) / 2;
      if M = 0 then
         return (True, First + 1);
      end if;
      First := First + Index (abs M);
      return
        (True, (if (First mod 2 = 0) = (M > 0) then First else First + 1));
   end Zernike_Nm_To_Noll;

   function Check_Coeffs (Coeffs : Base.Real_Array) return Base.Error;
   function Check_Coeffs (Coeffs : Base.Real_Array) return Base.Error is
      E : constant Base.Error := C.Check_Slice ("coeffs", Coeffs'Length, 0);
   begin
      if not C.Is_Ok (E) then
         return E;
      end if;
      for V of Coeffs loop
         if not F.Is_Finite (V) then
            return C.Invalid ("coeffs", "must be finite");
         end if;
      end loop;
      return C.No_Error;
   end Check_Coeffs;

   function Zernike_Wavefront
     (Coeffs     : Base.Real_Array;
      Order      : Index_Order;
      Norm       : Normalisation;
      Rho, Theta : Real) return Base.Value_Result
   is
      E  : Base.Error := Check_Coeffs (Coeffs);
      W  : Real := 0.0;
      Nm : Mode_Result;
   begin
      if C.Is_Ok (E) then
         E := Check_Rho (Rho);
      end if;
      if C.Is_Ok (E) then
         E := C.Check_Finite ("theta", Theta);
      end if;
      if not C.Is_Ok (E) then
         return (False, E);
      end if;
      for I in Coeffs'Range loop
         Nm :=
           Decode
             (Index (I - Coeffs'First) + (if Order = Noll then 1 else 0),
              Order);
         W := W + Coeffs (I) * Zernike (Nm.N, Nm.M, Rho, Theta, Norm).Value;
      end loop;
      return (True, W);
   end Zernike_Wavefront;

   function Zernike_Wavefront_With_Gradient
     (Coeffs : Base.Real_Array;
      Order  : Index_Order;
      Norm   : Normalisation;
      X, Y   : Real) return Gradient_Result
   is
      E  : Base.Error := Check_Coeffs (Coeffs);
      W  : Gradient_Result := (True, 0.0, 0.0, 0.0);
      V  : Gradient_Result;
      Nm : Mode_Result;
   begin
      if C.Is_Ok (E) then
         E := C.Check_Finite ("y", Y);
      end if;
      if C.Is_Ok (E) then
         E := Check_Disc (X, Y);
      end if;
      if not C.Is_Ok (E) then
         return (False, E);
      end if;
      for I in Coeffs'Range loop
         Nm :=
           Decode
             (Index (I - Coeffs'First) + (if Order = Noll then 1 else 0),
              Order);
         V := Zernike_With_Gradient (Nm.N, Nm.M, X, Y, Norm);
         W.Value := W.Value + Coeffs (I) * V.Value;
         W.Dx := W.Dx + Coeffs (I) * V.Dx;
         W.Dy := W.Dy + Coeffs (I) * V.Dy;
      end loop;
      return W;
   end Zernike_Wavefront_With_Gradient;

   function Zernike_Fit_Work_Len (Ncoeffs : Natural) return Natural is
   begin
      if Ncoeffs = Natural'Last
        or else Ncoeffs + 1 > Natural'Last / (Ncoeffs + 1)
      then
         return Natural'Last;
      end if;
      return (Ncoeffs + 1) * (Ncoeffs + 1);
   end Zernike_Fit_Work_Len;

   function Rms
     (Coeffs      : Base.Real_Array;
      Order       : Index_Order;
      Norm        : Normalisation;
      Skip_Piston : Boolean) return Base.Value_Result;
   function Rms
     (Coeffs      : Base.Real_Array;
      Order       : Index_Order;
      Norm        : Normalisation;
      Skip_Piston : Boolean) return Base.Value_Result
   is
      E   : constant Base.Error := Check_Coeffs (Coeffs);
      Sum : Real := 0.0;
      W   : Real;
      Nm  : Mode_Result;
   begin
      if not C.Is_Ok (E) then
         return (False, E);
      end if;
      for I in Coeffs'Range loop
         Nm :=
           Decode
             (Index (I - Coeffs'First) + (if Order = Noll then 1 else 0),
              Order);
         if not Skip_Piston or else Nm.N /= 0 then
            W :=
              (if Norm = Orthonormal
               then 1.0
               else 1.0 / ((if Nm.M = 0 then 1.0 else 2.0) * Real (Nm.N + 1)));
            Sum := Sum + Coeffs (I) * Coeffs (I) * W;
         end if;
      end loop;
      return (True, F.Sqrt (Sum));
   end Rms;

   function Zernike_Rms
     (Coeffs : Base.Real_Array; Order : Index_Order; Norm : Normalisation)
      return Base.Value_Result is
   begin
      return Rms (Coeffs, Order, Norm, True);
   end Zernike_Rms;

   function Zernike_Rms_Total
     (Coeffs : Base.Real_Array; Order : Index_Order; Norm : Normalisation)
      return Base.Value_Result is
   begin
      return Rms (Coeffs, Order, Norm, False);
   end Zernike_Rms_Total;
   procedure Rotate
     (Nc, I : Natural; Work : in out Base.Real_Array; B : in out Real);
   procedure Rotate
     (Nc, I : Natural; Work : in out Base.Real_Array; B : in out Real)
   is
      Offset                     : constant Natural := Work'First;
      Di                         : constant Natural := Offset + Nc * Nc + I;
      Row                        : constant Natural := Offset + Nc * Nc + Nc;
      Rii                        : constant Natural := Offset + I * Nc + I;
      Ai                         : constant Real := Work (Row + I);
      H, Cosine, Sine, P, Q, Old : Real;
   begin
      if Ai = 0.0 then
         return;
      end if;
      H := F.Hypot (Work (Rii), Ai);
      Cosine := Work (Rii) / H;
      Sine := Ai / H;
      Work (Rii) := H;
      for J in I + 1 .. Nc - 1 loop
         P := Work (Offset + I * Nc + J);
         Q := Work (Row + J);
         Work (Offset + I * Nc + J) := Cosine * P + Sine * Q;
         Work (Row + J) := Cosine * Q - Sine * P;
      end loop;
      Old := Work (Di);
      Work (Di) := Cosine * Old + Sine * B;
      B := Cosine * B - Sine * Old;
   end Rotate;

   procedure Solve
     (Coeffs : in out Base.Real_Array;
      Work   : Base.Real_Array;
      Result : out Base.Error);
   procedure Solve
     (Coeffs : in out Base.Real_Array;
      Work   : Base.Real_Array;
      Result : out Base.Error)
   is
      Nc             : constant Natural := Coeffs'Length;
      Offset         : constant Natural := Work'First;
      Scale          : Real := 0.0;
      Tol, Sum, Diag : Real;
   begin
      Result := C.No_Error;
      for I in 0 .. Nc - 1 loop
         Scale := Real'Max (Scale, abs Work (Offset + I * Nc + I));
      end loop;
      Tol := Scale * Real'Model_Epsilon * Real (Nc);
      for I in reverse 0 .. Nc - 1 loop
         Sum := Work (Offset + Nc * Nc + I);
         for J in I + 1 .. Nc - 1 loop
            Sum :=
              Sum - Work (Offset + I * Nc + J) * Coeffs (Coeffs'First + J);
         end loop;
         Diag := Work (Offset + I * Nc + I);
         if abs Diag <= Tol then
            Result :=
              C.Invalid ("points", "the points do not fix the coefficients");
            return;
         end if;
         Coeffs (Coeffs'First + I) := Sum / Diag;
      end loop;
   end Solve;

   procedure Zernike_Fit
     (Order          : Index_Order;
      Norm           : Normalisation;
      Xs, Ys, Values : Base.Real_Array;
      Coeffs, Work   : in out Base.Real_Array;
      Result         : out Base.Error)
   is
      Nc  : constant Natural := Coeffs'Length;
      Len : constant Natural := Zernike_Fit_Work_Len (Nc);
      Nm  : Mode_Result;
      V   : Gradient_Result;
      B   : Real;
   begin
      Result := C.Check_Slice ("coeffs", Nc, 0);
      if C.Is_Ok (Result) then
         Result := C.Check_Slice ("xs", Xs'Length, 0);
      end if;
      if C.Is_Ok (Result) then
         Result := C.Check_Len ("ys", Ys'Length, Xs'Length);
      end if;
      if C.Is_Ok (Result) then
         Result := C.Check_Len ("values", Values'Length, Xs'Length);
      end if;
      if C.Is_Ok (Result) and then Work'Length < Len then
         Result := C.Check_Len ("work", Work'Length, Len);
      end if;
      if C.Is_Ok (Result) and then Xs'Length < Nc then
         Result := C.Invalid ("points", "fewer points than coefficients");
      end if;
      if not C.Is_Ok (Result) then
         return;
      end if;
      for K in 0 .. Xs'Length - 1 loop
         Result := Check_Disc (Xs (Xs'First + K), Ys (Ys'First + K));
         if C.Is_Ok (Result) then
            Result := C.Check_Finite ("values", Values (Values'First + K));
         end if;
         if not C.Is_Ok (Result) then
            return;
         end if;
      end loop;
      Work (Work'First .. Work'First + Len - 1) := [others => 0.0];
      for K in 0 .. Xs'Length - 1 loop
         for I in 0 .. Nc - 1 loop
            Nm := Decode (Index (I) + (if Order = Noll then 1 else 0), Order);
            V :=
              Zernike_With_Gradient
                (Nm.N, Nm.M, Xs (Xs'First + K), Ys (Ys'First + K), Norm);
            Work (Work'First + Nc * Nc + Nc + I) := V.Value;
         end loop;
         B := Values (Values'First + K);
         for I in 0 .. Nc - 1 loop
            Rotate (Nc, I, Work, B);
         end loop;
      end loop;
      Solve (Coeffs, Work, Result);
   end Zernike_Fit;
end Ricemath_Orthopoly_Zernike;
